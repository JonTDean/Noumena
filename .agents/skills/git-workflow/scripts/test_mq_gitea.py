import copy
import unittest

import mq_gitea
import mq_store
from test_mq_woodpecker import FakeHttp

HEAD = "a" * 40
BASE = "b" * 40
MERGED_MAIN = "c" * 40


class GiteaProviderTests(unittest.TestCase):
    def base_cfg(self):
        cfg = copy.deepcopy(mq_store.DEFAULT_CONFIG)
        cfg.update({"provider": "gitea", "remote": "gitea", "base_branch": "main", "merge_method": "squash"})
        cfg["gitea"] = {
            "host": "git.obaven.org", "repo": "jdean/Noumena",
            "required_contexts": ["ci/woodpecker/pr/ci", "ci/woodpecker/pr/dco"],
            "stage_as_wip": True,
        }
        cfg["woodpecker"] = {
            "url": "https://ci.obaven.org", "repo_id": 6,
            "cancel_duplicate_push_workflows": {
                "ci": ["fetch-main", "clone", "ci"],
                "branch-dco": ["fetch-main", "clone", "dco"],
            },
            "restart_expired_clone_once": True,
            "post_merge_base_steps": ["ci", "main-image"],
        }
        return cfg

    def test_ready_gate_cancels_owned_push_verifies_provenance_and_merges(self):
        state = {"merged": False, "title": "WIP: feat: slice", "draft": True}

        def gitea_fn(method, path, data):
            if path == "":
                return {"mirror": False, "allow_squash_merge": True}
            if path == "/branch_protections":
                return [{"rule_name": "main", "enable_status_check": True, "block_on_outdated_branch": True,
                         "status_check_contexts": ["ci/woodpecker/pr/ci", "ci/woodpecker/pr/dco"]}]
            if path == "/branches/main":
                return {"commit": {"id": MERGED_MAIN if state["merged"] else BASE}}
            if path == "/pulls/19" and method == "GET":
                return {"number": 19, "state": "open", "merged": state["merged"],
                        "merge_commit_sha": MERGED_MAIN if state["merged"] else None,
                        "head": {"sha": HEAD, "ref": "feat/x", "repo": {"full_name": "jdean/Noumena"}}, "base": {"ref": "main", "sha": BASE},
                        "draft": state["draft"], "title": state["title"], "mergeable": not state["draft"]}
            if path == "/pulls/19" and method == "PATCH":
                state.update(title=data["title"], draft=data["draft"])
                return gitea_fn("GET", "/pulls/19", None)
            if path == "/pulls/19/reviews":
                return []
            if path == f"/commits/{HEAD}/status":
                return {"statuses": [
                    {"context": "ci/woodpecker/pr/ci", "status": "success",
                     "target_url": "https://ci.obaven.org/repos/6/pipeline/88/1"},
                    {"context": "ci/woodpecker/pr/dco", "status": "success",
                     "target_url": "https://ci.obaven.org/repos/6/pipeline/88/2"},
                ]}
            if path == "/pulls/19/merge" and method == "POST":
                self.assertEqual(data["head_commit_id"], HEAD)
                self.assertFalse(data["force_merge"])
                state["merged"] = True
                return {}
            raise AssertionError(f"unexpected gitea {method} {path}")

        def wp_fn(method, path, data):
            if path == "/repos/6/pipelines":
                return [
                    {"number": 87, "event": "push", "commit": HEAD, "ref": "refs/heads/feat/x", "status": "running"},
                    {"number": 88, "event": "pull_request", "commit": HEAD, "ref": "refs/pull/19/head",
                     "branch": "main", "status": "success"},
                    {"number": 89, "event": "push", "commit": HEAD, "ref": "refs/heads/main", "status": "running"},
                ]
            if path == "/repos/6/pipelines/87":
                return {"number": 87, "event": "push", "commit": HEAD, "ref": "refs/heads/feat/x", "status": "running",
                        "workflows": [{"name": "ci", "children": [{"name": "fetch-main"}, {"name": "clone"}, {"name": "ci"}]}]}
            if path == "/repos/6/pipelines/89":
                return {"number": 89, "event": "push", "commit": HEAD, "ref": "refs/heads/main", "status": "running",
                        "workflows": [{"name": "ci", "children": [{"name": "fetch-main"}, {"name": "clone"}, {"name": "ci"}, {"name": "main-image"}]}]}
            if path == "/repos/6/pipelines/87/cancel" and method == "POST":
                return {}
            if path == "/repos/6/pipelines/88":
                return {"number": 88, "event": "pull_request", "commit": HEAD,
                        "ref": "refs/pull/19/head", "branch": "main", "status": "success"}
            raise AssertionError(f"unexpected wp {method} {path}")

        g_http, w_http = FakeHttp(gitea_fn), FakeHttp(wp_fn)
        prov = mq_gitea.GiteaProvider(self.base_cfg(), g_http, w_http)
        item = {"branch": "feat/x"}
        gate = prov.inspect_ci_and_gates(item, 19, HEAD, BASE)
        self.assertEqual(gate["outcome"], "ready")
        canceled = [p for m, p, _ in w_http.calls if p.endswith("/cancel")]
        self.assertEqual(canceled, [])
        self.assertEqual(prov.wp.duplicate_push_candidates("feat/x", HEAD), [87])
        prov.wp.cancel_duplicate(87, "feat/x", HEAD)

        res = prov.merge_pr(item, 19, HEAD, BASE, "WIP: feat: slice", "Signed-off-by: Test <t@example.invalid>")
        self.assertTrue(res["merged"])
        self.assertEqual(res["merge_commit_sha"], MERGED_MAIN)


if __name__ == "__main__":
    unittest.main()


class GiteaEmptyGateTests(unittest.TestCase):
    def test_invalid_profile_cannot_publish_or_merge(self):
        cfg = copy.deepcopy(mq_store.DEFAULT_CONFIG)
        cfg['provider'] = 'gitea'
        cfg['gitea'].update(host='git.invalid', repo='owner/repo')
        http = FakeHttp(lambda *args: self.fail('invalid profile must not call API'))
        provider = mq_gitea.GiteaProvider(cfg, http)
        item = {'branch': 'feat/x'}
        self.assertEqual(provider.inspect_ci_and_gates(item, 1, HEAD, BASE)['outcome'], 'blocked')
        with self.assertRaises(mq_store.QueueError):
            provider.ensure_pr(item, HEAD, BASE, 'feat: x', '')
        with self.assertRaises(mq_store.QueueError):
            provider.merge_pr(item, 1, HEAD, BASE, 'feat: x')
        self.assertEqual(http.calls, [])
