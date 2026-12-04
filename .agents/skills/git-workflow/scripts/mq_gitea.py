#!/usr/bin/env python3
"""Gitea/Forgejo provider adapter for merge_queue."""

import re
import sys
from urllib.parse import quote

sys.dont_write_bytecode = True

from mq_config import validate_delivery_profile, publication_fields, validate_publication_target
from mq_store import QueueError, make_blocker, read_secret  # noqa: E402
from mq_woodpecker import JsonHttpsClient, WoodpeckerMonitor  # noqa: E402


def _record_review_disposition(latest, review, possible_imports):
    state = review["state"]
    dismissed = review.get("dismissed")
    if dismissed is True or state not in ("APPROVED", "REQUEST_CHANGES", "REQUEST_REVIEW"):
        return
    blocking = state != "APPROVED"
    if not blocking and dismissed is not False:
        return

    kind = "team" if review.get("team") is not None else "user"
    owner = review.get(kind)
    owner_id = owner.get("id") if isinstance(owner, dict) else None
    review_id = review.get("id")
    # Gitea's importer leaves commit_id empty and can assign multiple external
    # authors to one uploader. The API omits their original author IDs.
    ambiguous_import = possible_imports and kind == "user" and not review.get("commit_id")
    if (type(owner_id) is not int or owner_id <= 0 or type(review_id) is not int
            or review_id <= 0 or ambiguous_import):
        if blocking:
            latest[None] = (0, True)  # No later attributed decision can clear this.
        return
    key = (kind, owner_id)
    # Highest disposition ID wins. Contradictory copies of that ID still block.
    latest[key] = max(latest.get(key, (0, False)), (review_id, blocking))


class GiteaProvider:
    def __init__(self, config, gitea_http=None, wp_http=None):
        self.config = config
        gcfg = config["gitea"]
        self.host = gcfg["host"]
        self.repo = gcfg["repo"]
        self.base_branch = config["base_branch"]
        self.gitea = gitea_http or JsonHttpsClient(
            f"https://{self.host}/api/v1/repos/{self.repo}",
            f"token {read_secret(gcfg.get('token_env', 'GITEA_TOKEN'))}",
        )
        self.wp = WoodpeckerMonitor(config.get("woodpecker"), self.base_branch, self.host, wp_http)

    def _norm_pr(self, pr):
        return {
            "number": pr["number"], "state": pr["state"], "merged": bool(pr.get("merged")),
            "merge_commit_sha": pr.get("merge_commit_sha"),
            "head_repo": (pr["head"].get("repo") or {}).get("full_name"),
            "head_sha": pr["head"]["sha"], "head_ref": pr["head"]["ref"],
            "base_ref": pr["base"]["ref"], "base_sha": pr["base"].get("sha"),
            "body": pr.get("body") or "",
            "draft": bool(pr.get("draft")), "title": pr["title"], "mergeable": pr.get("mergeable"),
        }

    def live_base_sha(self):
        return self.gitea.request("GET", f"/branches/{quote(self.base_branch, safe='')}")["commit"]["id"]

    def find_pr(self, branch, pr_number=None):
        if pr_number is not None:
            return self._norm_pr(self.gitea.request("GET", f"/pulls/{pr_number}"))
        matches = []
        for page in range(1, 20):
            batch = self.gitea.request("GET", f"/pulls?state=all&limit=50&page={page}")
            for pr in batch:
                head_repo = ((pr.get("head") or {}).get("repo") or {}).get("full_name", "")
                if pr["head"]["ref"] == branch and head_repo.casefold() == self.repo.casefold():
                    matches.append(pr)
            if len(batch) < 50:
                break
        else:
            raise QueueError("PR discovery exceeded page bound; cannot prove absence")
        open_matches = [p for p in matches if p["state"] == "open"]
        if len(open_matches) > 1:
            raise QueueError(f"multiple open PRs found for {branch}")
        chosen = open_matches[0] if open_matches else (matches[0] if len(matches) == 1 else None)
        return self._norm_pr(chosen) if chosen else None

    def ensure_pr(self, item, head_sha, base_sha, title, body):
        validate_delivery_profile(self.config)
        target = item.get("publication_target")
        number = target["number"] if target else item.get("pr_number")
        existing = self.find_pr(item["branch"], number)
        validate_publication_target(target, existing, head_sha)
        payload = item.get("publication")
        if payload is None:
            payload = publication_fields(dict(item, requested_title=title, body=body), existing, self.config)
        if existing and (existing["state"] != "open" or existing["head_sha"] != head_sha or existing["head_ref"] != item["branch"]
                         or existing["base_ref"] != self.base_branch
                         or existing["head_repo"] != self.repo):
            raise QueueError("existing PR identity/state differs; inspect before publication")
        if existing and existing["state"] == "open":
            pr = (self._norm_pr(self.gitea.request("PATCH", f"/pulls/{existing['number']}", payload))
                  if payload else existing)
        else:
            pr = self._norm_pr(self.gitea.request("POST", "/pulls", {**payload, "base": self.base_branch, "head": item["branch"]}))
        if pr["head_sha"] != head_sha or pr["base_ref"] != self.base_branch:
            raise QueueError("Gitea PR head/base does not match pushed revision")
        return pr

    def _review_blocker(self, pr_number, possible_imports):
        # Gitea counts before hiding private pending reviews. Even an empty page
        # can precede a visible blocker. The server may also clamp limit below 50.
        minimum_page_size = 1
        previous_total = None
        latest = {}
        for page in range(1, 21):
            reviews, total = self.gitea.request(
                "GET", f"/pulls/{pr_number}/reviews?limit=50&page={page}", with_total=True)
            if total is None or (previous_total is not None and total != previous_total):
                return make_blocker("incomplete-history", "Gitea review count missing or changed during inspection")
            previous_total = total
            for review in reviews:
                _record_review_disposition(latest, review, possible_imports)
            minimum_page_size = max(minimum_page_size, len(reviews))
            if page * minimum_page_size >= total:
                if any(blocking for _, blocking in latest.values()):
                    return make_blocker("review-blocked", "blocking review on PR")
                return None
        return make_blocker("incomplete-history", "Gitea review history exceeds search bound")

    def inspect_ci_and_gates(self, item, pr_number, head_sha, base_sha):
        try:
            validate_delivery_profile(self.config)
        except QueueError:
            return {"outcome": "blocked", "blocker": make_blocker("configuration", "delivery profile cannot prove required gates")}
        repo_meta = self.gitea.request("GET", "")
        method_flag = {"squash": "allow_squash_merge", "merge": "allow_merge_commits",
                       "rebase": "allow_rebase"}[self.config["merge_method"]]
        if repo_meta.get("mirror") or not repo_meta.get(method_flag):
            return {"outcome": "blocked", "blocker": make_blocker("protection-mismatch", "unexpected Gitea repo policy")}

        req_ctx = list(self.config["gitea"].get("required_contexts") or [])
        rules = [r for r in self.gitea.request("GET", "/branch_protections") if r.get("rule_name") == self.base_branch]
        if req_ctx:
            if (len(rules) != 1 or not rules[0].get("enable_status_check")
                    or not rules[0].get("block_on_outdated_branch")):
                return {"outcome": "blocked", "blocker": make_blocker("protection-mismatch", "missing status-check protection")}
            if sorted(rules[0].get("status_check_contexts") or []) != sorted(req_ctx):
                return {"outcome": "blocked", "blocker": make_blocker("protection-mismatch", "required status contexts changed")}

        pr = self._norm_pr(self.gitea.request("GET", f"/pulls/{pr_number}"))
        if (pr["base_ref"] != self.base_branch or pr["head_ref"] != item["branch"]
                or pr["head_repo"] != self.repo):
            return {"outcome": "blocked", "blocker": make_blocker("provenance", "PR repository or refs changed")}
        if pr["merged"]:
            return {"outcome": "merged", "blocker": None, "detail": pr}
        if pr["state"] != "open":
            return {"outcome": "blocked", "blocker": make_blocker("ambiguous-state", "PR is closed without merge")}
        if pr["head_sha"] != head_sha:
            return {"outcome": "blocked", "blocker": make_blocker("concurrent-modification", "PR head SHA changed")}
        live_base = self.live_base_sha()
        if live_base != base_sha or pr["base_sha"] != base_sha:
            return {"outcome": "outdated", "blocker": None, "detail": {"live_base": live_base}}

        blocker = self._review_blocker(pr_number, possible_imports=repo_meta.get("original_url") != "")
        if blocker:
            return {"outcome": "blocked", "blocker": blocker}

        wp_run_num = None
        if self.wp.enabled:
            wp_res = self.wp.inspect_pr_pipeline(item["branch"], pr_number, head_sha)
            if wp_res["outcome"] == "restart":
                return wp_res
            if wp_res["outcome"] == "blocked":
                return {"outcome": "blocked", "blocker": wp_res["blocker"]}
            if wp_res["outcome"] != "success":
                return {"outcome": "waiting", "blocker": None, "detail": wp_res}
            wp_run_num = wp_res["pipeline"]

        combined = self.gitea.request("GET", f"/commits/{head_sha}/status")
        statuses = {}
        for status in sorted(combined.get("statuses") or [], key=lambda s: s.get("id", 0), reverse=True):
            statuses.setdefault(status["context"], status)
        for ctx in req_ctx:
            st = statuses.get(ctx, {}).get("status")
            if st in ("failure", "error"):
                return {"outcome": "blocked", "blocker": make_blocker("ci-failure", f"status {ctx} {st}")}
            if st != "success":
                return {"outcome": "waiting", "blocker": None, "detail": {"missing_or_pending": ctx}}
            if wp_run_num is not None and self.wp.url:
                pat = rf"^{re.escape(self.wp.url)}/repos/{self.wp.repo_id}/pipeline/(\d+)(?:/\d+)?$"
                m = re.match(pat, statuses[ctx].get("target_url") or "")
                if not m or int(m.group(1)) != wp_run_num:
                    return {"outcome": "blocked", "blocker": make_blocker("protection-mismatch", f"status {ctx} provenance mismatch")}

        ready_draft = pr["draft"] and pr["title"].startswith("WIP: ")
        if pr["mergeable"] is not True and not ready_draft:
            return {"outcome": "blocked", "blocker": make_blocker("conflict", "PR is not mergeable")}
        return {"outcome": "ready", "blocker": None, "detail": {"pipeline": wp_run_num}}

    def merge_pr(self, item, pr_number, head_sha, base_sha, title, signoff_line=None):
        validate_delivery_profile(self.config)
        pr = self._norm_pr(self.gitea.request("GET", f"/pulls/{pr_number}"))
        clean_title = (pr["title"] if item.get("requested_title") is None else title).removeprefix("WIP: ")
        if pr["title"] != clean_title or pr["draft"]:
            self.gitea.request("PATCH", f"/pulls/{pr_number}", {"title": clean_title, "draft": False})
        recheck = self.inspect_ci_and_gates(item, pr_number, head_sha, base_sha)
        if recheck["outcome"] != "ready":
            raise QueueError(f"readiness changed immediately before merge: {recheck['outcome']}")
        fresh = self._norm_pr(self.gitea.request("GET", f"/pulls/{pr_number}"))
        if fresh["mergeable"] is not True or fresh["draft"]:
            raise QueueError("PR not mergeable after removing draft prefix")
        self.gitea.request("POST", f"/pulls/{pr_number}/merge", {
            "Do": self.config["merge_method"], "head_commit_id": head_sha,
            "force_merge": False, "merge_when_checks_succeed": False,
            "delete_branch_after_merge": False, "MergeTitleField": clean_title,
            "MergeMessageField": signoff_line or "",
        }, expected=(200, 204))
        merged = self._norm_pr(self.gitea.request("GET", f"/pulls/{pr_number}"))
        if not merged["merged"]:
            raise QueueError("Gitea merge unconfirmed; inspect remote PR before retry")
        return {"merged": True, "merge_commit_sha": merged["merge_commit_sha"], "base_tip": self.live_base_sha()}

    def inspect_post_merge_base(self, merge_commit_sha):
        return self.wp.inspect_post_merge_base(merge_commit_sha)
