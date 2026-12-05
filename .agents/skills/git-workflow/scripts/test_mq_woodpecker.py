import base64
import copy
import unittest

import mq_woodpecker

HEAD = "a" * 40
MERGED_MAIN = "c" * 40


class FakeHttp:
    def __init__(self, handler):
        self.handler = handler
        self.calls = []

    def request(self, method, path, data=None, expected=(200, 201)):
        self.calls.append((method, path, data))
        return self.handler(method, path, data)


class WoodpeckerMonitorTests(unittest.TestCase):
    def wcfg(self):
        return {
            "url": "https://ci.obaven.org", "repo_id": 6,
            "cancel_duplicate_push_workflows": {
                "ci": ["fetch-main", "clone", "ci"],
                "branch-dco": ["fetch-main", "clone", "dco"],
            },
            "restart_expired_clone_once": True,
            "post_merge_base_steps": ["ci", "main-image"],
        }

    def test_main_and_publisher_pipelines_are_never_canceled(self):
        allow = self.wcfg()["cancel_duplicate_push_workflows"]
        owned = {
            "event": "push", "status": "running", "commit": HEAD, "ref": "refs/heads/feat/x",
            "workflows": [{"name": "ci", "children": [{"name": "fetch-main"}, {"name": "clone"}, {"name": "ci"}]}],
        }
        self.assertTrue(mq_woodpecker.cancellation_allowed(owned, "feat/x", HEAD, allow))

        main_run = copy.deepcopy(owned)
        main_run["ref"] = "refs/heads/main"
        self.assertFalse(mq_woodpecker.cancellation_allowed(main_run, "feat/x", HEAD, allow))

        pub_run = copy.deepcopy(owned)
        pub_run["workflows"][0]["children"].append({"name": "main-image"})
        self.assertFalse(mq_woodpecker.cancellation_allowed(pub_run, "feat/x", HEAD, allow))

    def test_clone_token_expiry_and_post_merge_main_image_gate(self):
        msg = base64.b64encode(b"fatal: could not read Username for 'https://git.obaven.org'").decode()
        wp_http = FakeHttp(lambda m, p, d: (
            [{"data": msg}] if "/logs/" in p else
            [{"number": 98, "event": "push", "ref": "refs/heads/main", "branch": "main", "commit": MERGED_MAIN}] if p.startswith("/repos/6/pipelines?") else
            {"number": 98, "event": "push", "ref": "refs/heads/main", "branch": "main", "commit": MERGED_MAIN, "status": "success", "workflows": [{"children": [{"name": "ci", "state": "success"}]}]}
        ))
        expired = {"number": 95, "status": "failure", "rerun_count": 0, "workflows": [{"children": [
            {"id": 10, "type": "clone", "state": "failure", "exit_code": 128},
            {"id": 11, "type": "commands", "state": "skipped"},
        ]}]}
        self.assertTrue(mq_woodpecker.is_first_clone_token_expiry(wp_http, 6, expired, "git.obaven.org"))
        expired["rerun_count"] = 1
        self.assertFalse(mq_woodpecker.is_first_clone_token_expiry(wp_http, 6, expired, "git.obaven.org"))

        mon = mq_woodpecker.WoodpeckerMonitor(self.wcfg(), "main", "git.obaven.org", wp_http)
        post = mon.inspect_post_merge_base(MERGED_MAIN)
        self.assertEqual(post["outcome"], "blocked")
        self.assertIn("main-image", post["blocker"]["message"])


if __name__ == "__main__":
    unittest.main()


class MissingBaseGateTests(unittest.TestCase):
    def test_absent_base_steps_never_qualify_a_merge(self):
        monitor = mq_woodpecker.WoodpeckerMonitor({}, 'main', 'git.invalid')
        self.assertEqual(monitor.inspect_post_merge_base(MERGED_MAIN)['outcome'], 'blocked')


class PipelineHistoryTests(unittest.TestCase):
    def inspect(self, event, history, details=None):
        from urllib.parse import parse_qs, urlsplit

        branch = 'integration/canary'
        queries = []

        def serve(method, path, data):
            self.assertEqual(method, 'GET')
            url = urlsplit(path)
            if url.path != '/repos/6/pipelines':
                number = int(url.path.rsplit('/', 1)[1])
                return details[number]
            query = parse_qs(url.query)
            queries.append(query)
            page = int(query.get('page', ['1'])[0])
            return history[(page - 1) * 50:page * 50]

        http = FakeHttp(serve)
        monitor = mq_woodpecker.WoodpeckerMonitor(
            {'repo_id': 6, 'post_merge_base_steps': ['ci']}, branch, 'git.invalid', http)
        if event == 'pull_request':
            result = monitor.inspect_pr_pipeline('feat/x', 7, HEAD)
        else:
            result = monitor.inspect_post_merge_base(HEAD)
        return result, queries

    def identity(self, event):
        ref = 'refs/pull/7/head' if event == 'pull_request' else 'refs/heads/integration/canary'
        return dict(event=event, commit=HEAD, ref=ref, branch='integration/canary')

    def test_recovers_latest_exact_run_after_first_page_for_pr_and_base(self):
        for event, expected in [('pull_request', 'success'), ('push', 'ready')]:
            with self.subTest(event=event):
                identity = self.identity(event)
                history = [dict(identity, number=n, commit=MERGED_MAIN) for n in range(100, 50, -1)]
                history += [dict(identity, number=50, ref=identity['ref'] + '/suffix'),
                            dict(identity, number=49, branch='wrong'),
                            dict(identity, number=48), dict(identity, number=47)]
                details = {48: dict(identity, number=48, status='success',
                                    workflows=[{'children': [{'name': 'ci', 'state': 'success'}]}])}
                result, queries = self.inspect(event, history, details)
                self.assertEqual(result['outcome'], expected)
                self.assertEqual(queries, [
                    {'event': [event], 'branch': ['integration/canary'], 'ref': [identity['ref']],
                     'perPage': ['50'], 'page': [page]} for page in ['1', '2']])
                details[48]['status'] = 'failure'
                self.assertEqual(self.inspect(event, history, details)[0]['blocker']['kind'], 'ci-failure')
                details[48].update(number=47, status='success')
                self.assertEqual(self.inspect(event, history, details)[0]['blocker']['kind'], 'provenance')

    def test_complete_absence_waits_and_truncated_history_blocks(self):
        for event in ('pull_request', 'push'):
            with self.subTest(event=event):
                history = [dict(self.identity(event), commit=MERGED_MAIN, number=n)
                           for n in range(1001, 0, -1)]
                self.assertEqual(self.inspect(event, history[:1000])[0]['outcome'], 'waiting')
                result, queries = self.inspect(event, history)
                self.assertEqual(result['outcome'], 'blocked')
                self.assertEqual(result['blocker']['kind'], 'incomplete-history')
                self.assertLessEqual(len(queries), 21)
