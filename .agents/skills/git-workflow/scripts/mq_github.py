#!/usr/bin/env python3
"""GitHub provider adapter for merge_queue (native queue handoff + serialized fallback)."""

import json
import os
import re
import subprocess
import sys
import tempfile
from urllib.parse import urlencode

sys.dont_write_bytecode = True

from mq_config import publication_fields, validate_publication_target
from mq_store import QueueError, make_blocker, sanitize_url  # noqa: E402

GH_PR_FIELDS = "body,headRepositoryOwner,isCrossRepository,number,state,mergedAt,mergeCommit,headRefOid,headRefName,baseRefName,isDraft,title,mergeable"
BAD_CHECK_CONCLUSIONS = frozenset({"FAILURE", "ERROR", "TIMED_OUT", "CANCELLED", "ACTION_REQUIRED", "STARTUP_FAILURE"})
METHOD_FLAGS = {"squash": "--squash", "merge": "--merge", "rebase": "--rebase"}

GRAPHQL_GATE_QUERY = """
query($owner: String!, $name: String!, $number: Int!, $base: String!) {
  repository(owner: $owner, name: $name) {
    mergeQueue(branch: $base) { id }
    pullRequest(number: $number) {
      number state isDraft mergeable mergeStateStatus reviewDecision headRefOid baseRefName
      baseRef { branchProtectionRule { requiresStatusChecks requiresStrictStatusChecks requiredStatusCheckContexts } }
      reviewThreads(first: 100) { pageInfo { hasNextPage } nodes { isResolved } }
      mergeCommit { oid }
      mergeQueueEntry { id state }
      commits(last: 1) {
        nodes {
          commit {
            oid
            statusCheckRollup {
              contexts(first: 100) {
                pageInfo { hasNextPage }
                nodes {
                  __typename
                  ... on CheckRun { name status conclusion }
                  ... on StatusContext { context state }
                }
              }
            }
          }
        }
      }
    }
  }
}
""".strip()


class GitHubProvider:
    def __init__(self, config, runner=None):
        self.config = config
        gh_cfg = config.get("github") or {}
        if gh_cfg.get("host", "github.com") != "github.com":
            raise QueueError("GitHub Enterprise host is not supported by this adapter")
        repo = gh_cfg.get("repo") or ""
        if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", repo):
            raise QueueError(f"github.repo must be OWNER/REPO, got {repo!r}")
        self.repo = repo
        self.owner, self.name = repo.split("/", 1)
        self.base_branch = config["base_branch"]
        self.native_queue = gh_cfg.get("native_queue", "auto")
        if self.native_queue not in ("auto", "require", "off"):
            raise QueueError(f"invalid github.native_queue: {self.native_queue!r}")
        self._runner = runner or self._default_runner

    @staticmethod
    def _default_runner(args):
        env = dict(os.environ, GH_PROMPT_DISABLED="1", GH_HOST="github.com")
        try:
            proc = subprocess.run(["gh", *args], capture_output=True, text=True, env=env, timeout=120)
        except subprocess.TimeoutExpired:
            raise QueueError("GitHub command timed out; inspect checkpoint before retry") from None
        if proc.returncode != 0:
            raise QueueError(f"gh command failed (exit {proc.returncode}); inspect authenticated CLI locally")
        return proc.stdout

    def _norm_pr(self, pr):
        state = (pr.get("state") or "").lower()
        merged = state == "merged" or bool(pr.get("mergedAt"))
        mc = pr.get("mergeCommit") or {}
        return {
            "head_repo": self.repo if not pr.get("isCrossRepository", True) else None,
            "number": pr["number"], "state": "open" if state == "open" else "closed",
            "merged": merged, "merge_commit_sha": mc.get("oid"),
            "head_sha": pr["headRefOid"], "head_ref": pr["headRefName"],
            "base_ref": pr["baseRefName"], "base_sha": None,
            "draft": bool(pr.get("isDraft")), "title": pr["title"], "body": pr.get("body") or "",
            "mergeable": True if pr.get("mergeable") == "MERGEABLE" else (False if pr.get("mergeable") == "CONFLICTING" else None),
        }

    def live_base_sha(self):
        raw = self._runner(["api", f"repos/{self.repo}/git/ref/heads/{self.base_branch}"])
        return json.loads(raw)["object"]["sha"]

    def find_pr(self, branch, pr_number=None):
        if pr_number is not None:
            raw = self._runner(["pr", "view", str(pr_number), "--repo", self.repo, "--json", GH_PR_FIELDS])
            return self._norm_pr(json.loads(raw))
        raw = self._runner(["pr", "list", "--repo", self.repo, "--state", "all", "--head", branch, "--limit", "1000", "--json", GH_PR_FIELDS])
        items = json.loads(raw)
        if len(items) >= 1000:
            raise QueueError("PR discovery limit reached")
        open_prs = [p for p in items if (p.get("state") or "").upper() == "OPEN"]
        if len(open_prs) > 1:
            raise QueueError(f"multiple open GitHub PRs found for {branch}")
        chosen = open_prs[0] if open_prs else (items[0] if len(items) == 1 else None)
        return self._norm_pr(chosen) if chosen else None

    def ensure_pr(self, item, head_sha, base_sha, title, body):
        target = item.get("publication_target")
        number = target["number"] if target else item.get("pr_number")
        existing = self.find_pr(item["branch"], number)
        validate_publication_target(target, existing, head_sha)
        if existing and (existing["state"] != "open" or existing["head_sha"] != head_sha or existing["head_ref"] != item["branch"]
                         or existing["base_ref"] != self.base_branch or existing["head_repo"] != self.repo):
            raise QueueError("existing PR identity/state differs")
        fields = item.get("publication")
        if fields is None:
            fields = publication_fields(dict(item, requested_title=title, body=body), existing, self.config)
        if existing and not fields:
            return existing
        with tempfile.NamedTemporaryFile("w", encoding="utf-8", suffix=".md", delete=False) as tf:
            tf.write(fields.get("body", ""))
            body_path = tf.name
        try:
            if existing and existing["state"] == "open":
                args = ["pr", "edit", str(existing["number"]), "--repo", self.repo]
                if "title" in fields:
                    args.extend(["--title", fields["title"]])
                if "body" in fields:
                    args.extend(["--body-file", body_path])
                self._runner(args)
                pr = self.find_pr(item["branch"], existing["number"])
            else:
                self._runner(["pr", "create", "--repo", self.repo, "--base", self.base_branch,
                              "--head", item["branch"], "--title", fields["title"], "--body-file", body_path])
                pr = self.find_pr(item["branch"])
        finally:
            os.unlink(body_path)
        if not pr or pr["head_sha"] != head_sha or pr["base_ref"] != self.base_branch:
            raise QueueError("GitHub PR head/base does not match pushed revision")
        return pr

    def inspect_ci_and_gates(self, item, pr_number, head_sha, base_sha):
        raw = self._runner([
            "api", "graphql", "-f", f"query={GRAPHQL_GATE_QUERY}",
            "-f", f"owner={self.owner}", "-f", f"name={self.name}",
            "-F", f"number={pr_number}", "-f", f"base={self.base_branch}",
        ])
        repo_data = json.loads(raw)["data"]["repository"]
        pr = repo_data["pullRequest"]
        use_native = bool(repo_data.get("mergeQueue")) and self.native_queue in ("auto", "require")
        if pr["state"] == "MERGED":
            return {"outcome": "merged", "blocker": None,
                    "detail": {"merge_commit_sha": (pr.get("mergeCommit") or {}).get("oid")}}
        if pr["state"] != "OPEN":
            return {"outcome": "blocked", "blocker": make_blocker("ambiguous-state", "GitHub PR is closed")}
        if pr["headRefOid"] != head_sha or pr["baseRefName"] != self.base_branch:
            return {"outcome": "blocked", "blocker": make_blocker("concurrent-modification", "PR head SHA changed")}
        if pr.get("mergeQueueEntry"):
            return {"outcome": "queued-native", "blocker": None, "detail": pr["mergeQueueEntry"]}
        if item.get("state") == "queued-native":
            return {"outcome": "blocked", "blocker": make_blocker("native-evicted", "PR no longer enrolled in native queue")}
        if pr.get("mergeStateStatus") == "BEHIND" and not use_native:
            return {"outcome": "outdated", "blocker": None, "detail": {}}
        if pr.get("mergeable") == "CONFLICTING" or pr.get("mergeStateStatus") == "DIRTY":
            return {"outcome": "blocked", "blocker": make_blocker("conflict", "GitHub PR has merge conflicts")}
        if pr.get("reviewDecision") == "CHANGES_REQUESTED":
            return {"outcome": "blocked", "blocker": make_blocker("review-blocked", "changes requested on PR")}

        protection = ((pr.get("baseRef") or {}).get("branchProtectionRule") or {})
        if not protection.get("requiresStatusChecks") or (not use_native and not protection.get("requiresStrictStatusChecks")):
            return {"outcome": "blocked", "blocker": make_blocker("protection-mismatch", "strict status protection required")}
        threads = pr.get("reviewThreads") or {}
        if threads.get("pageInfo", {}).get("hasNextPage", True) or any(not t.get("isResolved") for t in threads.get("nodes", [])):
            return {"outcome": "blocked", "blocker": make_blocker("review-blocked", "unresolved or uninspected review threads")}
        commit_nodes = ((pr.get("commits") or {}).get("nodes") or [])
        last_commit = commit_nodes[-1]["commit"] if commit_nodes else {}
        if last_commit.get("oid") != head_sha:
            return {"outcome": "waiting", "blocker": None, "detail": {"reason": "commit-rollup-lag"}}
        rollup = (((last_commit.get("statusCheckRollup") or {}).get("contexts") or {}).get("nodes") or [])
        contexts = ((last_commit.get("statusCheckRollup") or {}).get("contexts") or {})
        required = set(protection.get("requiredStatusCheckContexts") or [])
        if contexts.get("pageInfo", {}).get("hasNextPage", True) or not required:
            return {"outcome": "blocked", "blocker": make_blocker("protection-mismatch", "cannot prove complete required checks")}
        passed = {c.get("name", c.get("context")) for c in rollup
                  if c.get("conclusion", c.get("state")) == "SUCCESS"}
        for ctx in rollup:
            kind = ctx.get("__typename")
            if kind == "CheckRun":
                if ctx.get("status") != "COMPLETED":
                    return {"outcome": "waiting", "blocker": None, "detail": {"pending": ctx.get("name")}}
                if ctx.get("conclusion") in BAD_CHECK_CONCLUSIONS:
                    return {"outcome": "blocked", "blocker": make_blocker("ci-failure", f"check {ctx.get('name')} {ctx.get('conclusion')}")}
            elif kind == "StatusContext":
                state = ctx.get("state")
                if state in ("FAILURE", "ERROR"):
                    return {"outcome": "blocked", "blocker": make_blocker("ci-failure", f"status {ctx.get('context')} {state}")}
                if state != "SUCCESS":
                    return {"outcome": "waiting", "blocker": None, "detail": {"pending": ctx.get("context")}}

        if pr.get("reviewDecision") == "REVIEW_REQUIRED":
            return {"outcome": "waiting", "blocker": None, "detail": {"reason": "review-required"}}

        if not required <= passed or pr.get("isDraft") or pr.get("mergeable") != "MERGEABLE":
            return {"outcome": "waiting", "blocker": None}
        has_mq = bool(repo_data.get("mergeQueue"))
        if self.native_queue == "require" and not has_mq:
            return {"outcome": "blocked", "blocker": make_blocker("protection-mismatch", "GitHub merge queue not enabled")}
        if use_native:
            if pr.get("reviewDecision") != "APPROVED":
                return {"outcome": "waiting", "blocker": None}
            return {"outcome": "native-ready", "blocker": None}
        if pr.get("mergeStateStatus") != "CLEAN":
            return {"outcome": "waiting", "blocker": None}
        return {"outcome": "ready", "blocker": None, "detail": {}}

    def enroll_native(self, item):
        self._runner(["pr", "merge", str(item["pr_number"]), "--repo", self.repo, "--auto",
                      METHOD_FLAGS[self.config["merge_method"]], "--match-head-commit", item["head_sha"]])

    def merge_pr(self, item, pr_number, head_sha, base_sha, title, signoff_line=None):
        current = self.find_pr(item["branch"], pr_number)
        clean_title = (current["title"] if item.get("requested_title") is None else title).removeprefix("WIP: ")
        if current["draft"]:
            self._runner(["pr", "ready", str(pr_number), "--repo", self.repo])
        recheck = self.inspect_ci_and_gates(item, pr_number, head_sha, base_sha)
        if recheck["outcome"] != "ready":
            raise QueueError(f"readiness changed immediately before GitHub merge: {recheck['outcome']}")
        self._runner([
            "pr", "merge", str(pr_number), "--repo", self.repo,
            METHOD_FLAGS[self.config["merge_method"]], "--match-head-commit", head_sha,
            "--subject", clean_title, "--body", signoff_line or "",
        ])
        merged = self.find_pr(item["branch"], pr_number)
        if not merged["merged"]:
            raise QueueError("GitHub merge not confirmed; inspect PR state before retry")
        return {"merged": True, "merge_commit_sha": merged["merge_commit_sha"], "base_tip": self.live_base_sha()}

    def inspect_post_merge_base(self, merge_commit_sha):
        required = self.config.get("github", {}).get("post_merge_workflow_ids") or []
        if not required or any(type(n) is not int or n < 1 for n in required):
            return {"outcome": "blocked", "blocker": make_blocker("configuration", "configure required base workflow IDs")}
        query = urlencode({"event": "push", "branch": self.base_branch,
                           "head_sha": merge_commit_sha, "per_page": 100})
        listing = json.loads(self._runner(["api", f"repos/{self.repo}/actions/runs?{query}"]))
        runs = listing.get("workflow_runs") or []
        if listing.get("total_count", len(runs)) > len(runs):
            return {"outcome": "blocked", "blocker": make_blocker("provenance", "base workflow history exceeds inspected page")}
        def exact(run):
            return (run.get("event") == "push" and run.get("head_branch") == self.base_branch
                    and run.get("head_sha") == merge_commit_sha)
        for workflow in required:
            matches = [r for r in runs if r.get("workflow_id") == workflow and exact(r)]
            if not matches:
                return {"outcome": "waiting", "blocker": None}
            candidate = max(matches, key=lambda r: (r["id"], r.get("run_attempt", 1)))
            detail = json.loads(self._runner(["api", f"repos/{self.repo}/actions/runs/{candidate['id']}"]))
            if not exact(detail) or detail.get("workflow_id") != workflow or detail.get("id") != candidate["id"]:
                return {"outcome": "blocked", "blocker": make_blocker("provenance", "base workflow identity changed")}
            if detail.get("status") != "completed":
                return {"outcome": "waiting", "blocker": None}
            if detail.get("conclusion") != "success":
                return {"outcome": "blocked", "blocker": make_blocker("ci-failure", "exact merge push workflow did not succeed")}
        return {"outcome": "ready", "blocker": None, "detail": {"head": merge_commit_sha, "workflows": required}}
