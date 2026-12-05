#!/usr/bin/env python3
"""Woodpecker CI pipeline monitor, duplicate push cleanup, and base qualification."""

import base64
from http.client import HTTPException, HTTPSConnection
import json
import os
import ssl
import sys
from urllib.parse import urlencode, urlsplit

sys.dont_write_bytecode = True

from mq_store import QueueError, make_blocker, read_secret, sanitize_url  # noqa: E402

MAX_JSON = 2 * 1024 * 1024
PIPELINE_PAGE_SIZE = 50
MAX_PIPELINE_PAGES = 20
TERMINAL_BAD = ("failure", "error", "killed", "canceled", "declined")


class JsonHttpsClient:
    def __init__(self, base_url, auth_header):
        parsed = urlsplit(base_url.rstrip("/"))
        if parsed.scheme != "https" or not parsed.netloc or parsed.username or parsed.password or parsed.query or parsed.fragment:
            raise QueueError(f"expected https:// URL, got {sanitize_url(base_url)!r}")
        self.host = parsed.netloc
        self.prefix = parsed.path.rstrip("/")
        self._auth = auth_header
        cafile = os.environ.get("SSL_CERT_FILE") or os.environ.get("REQUESTS_CA_BUNDLE")
        self._ssl = ssl.create_default_context(cafile=cafile if cafile else None)

    def request(self, method, path, data=None, expected=(200, 201), with_total=False):
        headers = {"Accept": "application/json", "Authorization": self._auth}
        body = None
        if data is not None:
            headers["Content-Type"] = "application/json"
            body = json.dumps(data).encode("utf-8")
        conn = HTTPSConnection(self.host, timeout=60, context=self._ssl)
        try:
            conn.request(method, self.prefix + path, body=body, headers=headers)
            resp = conn.getresponse()
            raw = resp.read(MAX_JSON + 1)
        except (HTTPException, OSError) as exc:
            raise QueueError(f"{self.host} {method} {path} transport error: {type(exc).__name__}") from None
        finally:
            conn.close()
        if len(raw) > MAX_JSON:
            raise QueueError(f"{self.host} JSON response exceeded {MAX_JSON} bytes")
        if resp.status not in expected:
            raise QueueError(f"{self.host} {method} {path} returned HTTP {resp.status}")
        payload = json.loads(raw.decode("utf-8")) if raw else {}
        if with_total:
            total = resp.getheader("X-Total-Count", "")
            return payload, int(total) if total.isdecimal() else None
        return payload


def cancellation_allowed(detail, branch, head_sha, allowlist):
    """Cancel ONLY an active check-only push run on the exact owned feature branch and SHA."""
    safe_steps = {"fetch-main", "clone", "ci", "dco"}
    if (branch == "main" or branch.startswith("release")
            or any(name not in {"ci", "branch-dco"} or not set(steps) <= safe_steps
                   for name, steps in allowlist.items())):
        return False
    if not allowlist or detail.get("event") != "push":
        return False
    if detail.get("status") not in ("pending", "running", "blocked", "created"):
        return False
    if detail.get("commit") != head_sha or detail.get("ref") != f"refs/heads/{branch}":
        return False
    flows = detail.get("workflows") or []
    if not flows or len({w.get("name") for w in flows}) != len(flows):
        return False
    return all(
        flow.get("name") in allowlist
        and [s.get("name") for s in (flow.get("children") or [])] == list(allowlist[flow["name"]])
        for flow in flows
    )


def is_first_clone_token_expiry(wp_client, repo_id, detail, forge_host):
    if detail.get("status") != "failure" or detail.get("rerun_count", 0) != 0:
        return False
    failed_clone_ids = []
    for flow in detail.get("workflows") or []:
        steps = flow.get("children") or []
        for step in steps:
            if step.get("state") in ("failure", "error", "killed", "canceled"):
                if step.get("type") != "clone" or step.get("exit_code") != 128:
                    return False
                if not any(s.get("type") == "commands" and s.get("state") == "skipped" for s in steps):
                    return False
                failed_clone_ids.append(step["id"])
    if not failed_clone_ids:
        return False
    prompt = f"could not read Username for 'https://{forge_host}'"
    for step_id in failed_clone_ids:
        entries = wp_client.request("GET", f"/repos/{repo_id}/logs/{detail['number']}/{step_id}")
        text = "\n".join(base64.b64decode(i.get("data", "")).decode("utf-8", "replace") for i in (entries or []))
        if prompt not in text:
            return False
    return True


class WoodpeckerMonitor:
    def __init__(self, wcfg, base_branch, forge_host, http_client=None):
        self.wcfg = wcfg or {}
        self.repo_id = self.wcfg.get("repo_id")
        self.url = (self.wcfg.get("url") or "").rstrip("/")
        self.base_branch = base_branch
        self.forge_host = forge_host
        self.http = http_client
        if self.http is None and self.url and self.repo_id:
            self.http = JsonHttpsClient(
                f"{self.url}/api",
                f"Bearer {read_secret(self.wcfg.get('token_env', 'WOODPECKER_TOKEN'))}",
            )
    @property
    def enabled(self):
        return bool(self.http and self.repo_id)

    def restart_pipeline(self, number):
        self.http.request("POST", f"/repos/{self.repo_id}/pipelines/{number}")

    def _restart_candidate(self, detail):
        flows = detail.get("workflows") or []
        check_only = bool(flows) and all(
            flow.get("name") in {"ci", "dco", "branch-dco"}
            and bool(flow.get("children"))
            and all(step.get("name") in {"fetch-main", "clone", "ci", "dco"}
                    for step in flow["children"])
            for flow in flows)
        return (self.wcfg.get("restart_expired_clone_once") and check_only
                and detail.get("event") == "pull_request"
                and is_first_clone_token_expiry(self.http, self.repo_id, detail, self.forge_host))

    def duplicate_push_candidates(self, branch, head_sha):
        allow = self.wcfg.get("cancel_duplicate_push_workflows") or {}
        if not self.enabled or not allow or branch == self.base_branch:
            return []
        runs = [
            p for p in self.http.request("GET", f"/repos/{self.repo_id}/pipelines")
            if p.get("event") == "push" and p.get("commit") == head_sha
            and p.get("status") in ("pending", "running", "blocked", "created")
        ]
        runs.sort(key=lambda p: (p.get("status") == "running", p["number"]))
        stopped = []
        for cand in runs:
            detail = self.http.request("GET", f"/repos/{self.repo_id}/pipelines/{cand['number']}")
            if cancellation_allowed(detail, branch, head_sha, allow):
                stopped.append(detail["number"])
        return stopped

    def cancel_duplicate(self, number, branch, head_sha):
        if branch == self.base_branch or branch == "main" or branch.startswith("release"):
            raise QueueError("cannot cancel protected branch pipeline")
        detail = self.http.request("GET", f"/repos/{self.repo_id}/pipelines/{number}")
        if cancellation_allowed(detail, branch, head_sha,
                                self.wcfg.get("cancel_duplicate_push_workflows") or {}):
            self.http.request("POST", f"/repos/{self.repo_id}/pipelines/{number}/cancel", expected=(200, 204))

    def _latest_pipeline(self, event, ref, sha):
        identity = {"event": event, "branch": self.base_branch, "ref": ref, "commit": sha}
        path = f"/repos/{self.repo_id}/pipelines"
        # Woodpecker 3.15 orders by descending pipeline number and matches ref by substring.
        for page in range(1, MAX_PIPELINE_PAGES + 2):
            query = urlencode(dict(event=event, branch=self.base_branch, ref=ref,
                                   perPage=PIPELINE_PAGE_SIZE, page=page))
            runs = self.http.request("GET", f"{path}?{query}")
            if not runs:
                break
            if page > MAX_PIPELINE_PAGES:
                return None, make_blocker("incomplete-history", "Woodpecker pipeline history exceeds search bound")
            for run in runs:
                if all(run.get(key) == value for key, value in identity.items()):
                    number = run["number"]
                    detail = self.http.request("GET", f"{path}/{number}")
                    if detail.get("number") != number or any(detail.get(k) != v for k, v in identity.items()):
                        return None, make_blocker("provenance", "pipeline details differ from requested identity")
                    return detail, None
            if len(runs) < PIPELINE_PAGE_SIZE:
                break
        return None, None

    def inspect_pr_pipeline(self, branch, pr_number, head_sha):
        detail, blocker = self._latest_pipeline("pull_request", f"refs/pull/{pr_number}/head", head_sha)
        if blocker:
            return {"outcome": "blocked", "blocker": blocker}
        if detail is None:
            return {"outcome": "waiting", "pipeline": None}
        num = detail["number"]
        if self._restart_candidate(detail):
            return {"outcome": "restart", "pipeline": num}
        if detail.get("status") in TERMINAL_BAD:
            return {"outcome": "blocked", "pipeline": num, "blocker": make_blocker(
                "ci-failure", f"Woodpecker PR pipeline {num} {detail.get('status')}", pipeline=num)}
        if detail.get("status") != "success":
            return {"outcome": "waiting", "pipeline": num}
        return {"outcome": "success", "pipeline": num}

    def inspect_post_merge_base(self, merge_commit_sha):
        req_steps = list(self.wcfg.get("post_merge_base_steps") or [])
        if req_steps and not self.enabled:
            return {"outcome": "blocked", "blocker": make_blocker("configuration", "base qualification requires Woodpecker")}
        if not req_steps:
            return {"outcome": "blocked", "blocker": make_blocker("configuration", "base qualification steps are required")}
        detail, blocker = self._latest_pipeline("push", f"refs/heads/{self.base_branch}", merge_commit_sha)
        if blocker:
            return {"outcome": "blocked", "blocker": blocker}
        if detail is None:
            return {"outcome": "waiting", "blocker": None, "detail": {"reason": "waiting-for-base-push-pipeline"}}
        num = detail["number"]
        if detail.get("status") in TERMINAL_BAD:
            return {"outcome": "blocked", "blocker": make_blocker(
                "ci-failure", f"post-merge {self.base_branch} pipeline {num} failed", pipeline=num)}
        if detail.get("status") != "success":
            return {"outcome": "waiting", "blocker": None, "detail": {"pipeline": num, "status": detail.get("status")}}
        succeeded = {
            s.get("name") for w in (detail.get("workflows") or [])
            for s in (w.get("children") or []) if s.get("state") == "success"
        }
        missing = [s for s in req_steps if s not in succeeded]
        if missing:
            return {"outcome": "blocked", "blocker": make_blocker(
                "ci-failure", f"post-merge pipeline {num} missing successful steps: {missing}", pipeline=num)}
        return {"outcome": "ready", "blocker": None, "detail": {"pipeline": num}}
