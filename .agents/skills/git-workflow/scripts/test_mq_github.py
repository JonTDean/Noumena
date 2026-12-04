import copy
import json
import unittest

import mq_github
import mq_store

HEAD = "a" * 40
BASE = "b" * 40
MERGED = "d" * 40


class GitHubProviderTests(unittest.TestCase):
    def cfg(self, native_queue="auto"):
        cfg = copy.deepcopy(mq_store.DEFAULT_CONFIG)
        cfg["provider"] = "github"
        cfg["github"] = {"repo": "JonTDean/Noumena", "native_queue": native_queue}
        return cfg

    def test_native_merge_queue_enrolls_without_claiming_merged(self):
        calls = []

        def runner(args):
            calls.append(args)
            if args[:2] == ["api", "graphql"]:
                return json.dumps({"data": {"repository": {
                    "mergeQueue": {"id": "MQ_1"},
                    "pullRequest": {
                        "number": 7, "state": "OPEN", "isDraft": False, "mergeable": "MERGEABLE",
                        "mergeStateStatus": "CLEAN", "reviewDecision": "APPROVED",
                        "headRefOid": HEAD, "baseRefName": "main", "mergeCommit": None,
                        "mergeQueueEntry": None,
                        "baseRef": {"branchProtectionRule": {"requiresStatusChecks": True, "requiresStrictStatusChecks": False, "requiredStatusCheckContexts": ["ci"]}},
                        "reviewThreads": {"pageInfo": {"hasNextPage": False}, "nodes": []},
                        "commits": {"nodes": [{"commit": {"oid": HEAD, "statusCheckRollup": {
                            "contexts": {"pageInfo": {"hasNextPage": False}, "nodes": [{"__typename": "CheckRun", "name": "ci",
                                                    "status": "COMPLETED", "conclusion": "SUCCESS"}]}
                        }}}]},
                    },
                }}})
            if args[:3] == ["pr", "merge", "7"]:
                self.assertIn("--auto", args)
                self.assertIn(HEAD, args)
                return ""
            raise AssertionError(f"unexpected gh args: {args}")

        prov = mq_github.GitHubProvider(self.cfg("auto"), runner)
        res = prov.inspect_ci_and_gates({"branch": "feat/x"}, 7, HEAD, BASE)
        self.assertEqual(res["outcome"], "native-ready")
        self.assertFalse(any(a[:2] == ["pr", "merge"] for a in calls))
        prov.enroll_native({"pr_number": 7, "head_sha": HEAD})
        evicted = prov.inspect_ci_and_gates({"branch": "feat/x", "state": "queued-native"}, 7, HEAD, BASE)
        self.assertEqual(evicted["blocker"]["kind"], "native-evicted")

    def test_fallback_serialized_merge_checks_rollup_and_expected_head(self):
        state = {"merged": False}

        def runner(args):
            if args[:2] == ["api", "graphql"]:
                return json.dumps({"data": {"repository": {
                    "mergeQueue": None,
                    "pullRequest": {
                        "number": 8, "state": "OPEN", "isDraft": False, "mergeable": "MERGEABLE",
                        "mergeStateStatus": "CLEAN", "reviewDecision": "APPROVED",
                        "headRefOid": HEAD, "baseRefName": "main", "mergeCommit": None,
                        "mergeQueueEntry": None,
                        "baseRef": {"branchProtectionRule": {"requiresStatusChecks": True, "requiresStrictStatusChecks": True, "requiredStatusCheckContexts": ["ci"]}},
                        "reviewThreads": {"pageInfo": {"hasNextPage": False}, "nodes": []},
                        "commits": {"nodes": [{"commit": {"oid": HEAD, "statusCheckRollup": {
                            "contexts": {"pageInfo": {"hasNextPage": False}, "nodes": [{"__typename": "CheckRun", "name": "ci",
                                                    "status": "COMPLETED", "conclusion": "SUCCESS"}]}
                        }}}]},
                    },
                }}})
            if args[:3] == ["pr", "view", "8"]:
                return json.dumps({
                    "number": 8, "state": "MERGED" if state["merged"] else "OPEN",
                    "mergedAt": "2026-12-04T00:00:00Z" if state["merged"] else None,
                    "mergeCommit": {"oid": MERGED} if state["merged"] else None,
                    "headRefOid": HEAD, "headRefName": "feat/y", "baseRefName": "main",
                    "isDraft": False, "title": "feat: y", "mergeable": "MERGEABLE",
                })
            if args[:3] == ["pr", "merge", "8"]:
                self.assertIn("--match-head-commit", args)
                self.assertIn(HEAD, args)
                state["merged"] = True
                return ""
            if args == ["api", "repos/JonTDean/Noumena/git/ref/heads/main"]:
                return json.dumps({"object": {"sha": MERGED}})
            raise AssertionError(f"unexpected gh args: {args}")

        prov = mq_github.GitHubProvider(self.cfg("auto"), runner)
        gate = prov.inspect_ci_and_gates({"branch": "feat/y"}, 8, HEAD, BASE)
        self.assertEqual(gate["outcome"], "ready")
        out = prov.merge_pr({"branch": "feat/y"}, 8, HEAD, BASE, "feat: y", "Signed-off-by: T <t@e.invalid>")
        self.assertTrue(out["merged"])
        self.assertEqual(out["merge_commit_sha"], MERGED)


if __name__ == "__main__":
    unittest.main()


class GitHubBaseQualificationTests(unittest.TestCase):
    def inspect(self, listed, detail=None, required=(12,)):
        cfg = copy.deepcopy(mq_store.DEFAULT_CONFIG)
        cfg['github'] = {'repo': 'owner/repo', 'post_merge_workflow_ids': list(required)}
        calls = []
        def runner(args):
            calls.append(args)
            self.assertEqual(args[0], 'api')
            if '?' in args[1]:
                self.assertIn('event=push', args[1])
                self.assertIn('branch=main', args[1])
                self.assertIn(f'head_sha={MERGED}', args[1])
                return json.dumps({'total_count': len(listed), 'workflow_runs': listed})
            return json.dumps(detail or listed[-1])
        result = mq_github.GitHubProvider(cfg, runner).inspect_post_merge_base(MERGED)
        return result, calls

    def test_no_config_or_missing_exact_push_evidence_cannot_pass(self):
        self.assertEqual(self.inspect([], required=())[0]['outcome'], 'blocked')
        self.assertEqual(self.inspect([])[0]['outcome'], 'waiting')
        for change in ({'head_sha': HEAD}, {'head_branch': 'feature'}, {'event': 'pull_request'}):
            run = dict(id=1, workflow_id=12, head_sha=MERGED, head_branch='main', event='push',
                       status='completed', conclusion='success')
            run.update(change)
            self.assertNotEqual(self.inspect([run])[0]['outcome'], 'ready')

    def test_exact_push_requires_every_configured_workflow_success(self):
        run = dict(id=2, workflow_id=12, head_sha=MERGED, head_branch='main', event='push',
                   status='completed', conclusion='success')
        self.assertEqual(self.inspect([run])[0]['outcome'], 'ready')
        self.assertEqual(self.inspect([run], required=(12, 13))[0]['outcome'], 'waiting')
        for status, conclusion, expected in [('in_progress', None, 'waiting'),
                                              ('completed', 'failure', 'blocked'),
                                              ('completed', 'cancelled', 'blocked')]:
            self.assertEqual(self.inspect([run], dict(run, status=status, conclusion=conclusion))[0]['outcome'], expected)
        self.assertEqual(self.inspect([run], dict(run, head_sha=HEAD))[0]['outcome'], 'blocked')
