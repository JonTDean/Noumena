import copy
import unittest
from urllib.parse import parse_qs, urlsplit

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

    def fixture(self, review_history=(), server_limit=50, original_url="", review_totals=None):
        state = {"merged": False, "title": "WIP: feat: slice", "draft": True}

        def gitea_fn(method, path, data):
            if path == "":
                return {"mirror": False, "allow_squash_merge": True, "original_url": original_url}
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
            if path.partition("?")[0] == "/repos/6/pipelines":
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

        class GiteaHttp(FakeHttp):
            def request(self, method, path, data=None, expected=(200, 201), with_total=False):
                if urlsplit(path).path != '/pulls/19/reviews':
                    return super().request(method, path, data, expected)
                query = parse_qs(urlsplit(path).query)
                page = int(query.get('page', ['1'])[0])
                limit = min(int(query.get('limit', ['50'])[0]), server_limit)
                raw = review_history[(page - 1) * limit:page * limit]
                # Gitea counts all rows, then hides other users' pending reviews.
                visible = [review for review in raw if review is not None]
                total = len(review_history) if review_totals is None else review_totals[page - 1]
                return (visible, total) if with_total else visible

        g_http, w_http = GiteaHttp(gitea_fn), FakeHttp(wp_fn)
        prov = mq_gitea.GiteaProvider(self.base_cfg(), g_http, w_http)
        return prov, w_http

    def gate(self, reviews, server_limit=50, **kwargs):
        prov, _ = self.fixture(reviews, server_limit, **kwargs)
        return prov.inspect_ci_and_gates({'branch': 'feat/x'}, 19, HEAD, BASE)

    def test_pending_review_submitted_as_approval_resolves_older_disposition(self):
        approval = {'id': 8, 'state': 'APPROVED', 'user': {'id': 2}, 'team': None,
                    'official': True, 'dismissed': False, 'commit_id': HEAD}
        for state in ('REQUEST_CHANGES', 'REQUEST_REVIEW'):
            previous = dict(approval, id=4, state=state, official=False,
                            commit_id=HEAD if state == 'REQUEST_CHANGES' else '')
            for history in ([previous, None, approval], [approval, None, previous]):
                with self.subTest(state=state, first_id=history[0]['id']):
                    self.assertEqual(self.gate(history, server_limit=1)['outcome'], 'ready')

    def test_outstanding_objections_and_team_requests_survive_another_users_approval(self):
        approval = {'id': 9, 'state': 'APPROVED', 'user': {'id': 2}, 'team': None, 'dismissed': False}
        for blocker in (dict(approval, id=2, state='REQUEST_CHANGES', user={'id': 3}),
                        dict(approval, id=3, state='REQUEST_REVIEW', user=None, team={'id': 2})):
            with self.subTest(blocker=blocker):
                result = self.gate([blocker, approval], server_limit=1)
                self.assertEqual(result['blocker']['kind'], 'review-blocked')

    def test_only_a_nondismissed_disposition_can_replace_an_objection(self):
        objection = {'id': 6, 'user': {'id': 2}, 'state': 'REQUEST_CHANGES', 'dismissed': False}
        for later in (dict(objection, id=7, state='COMMENT'), dict(objection, id=8, state='PENDING'),
                      dict(objection, id=9, state='APPROVED', dismissed=True),
                      dict(objection, id=10, state='APPROVED', dismissed=None),
                      dict(objection, id=4, state='APPROVED')):
            with self.subTest(later=later):
                result = self.gate([objection, later])
                self.assertEqual(result['blocker']['kind'], 'review-blocked')

    def test_unattributable_or_unordered_dispositions_cannot_clear_a_blocker(self):
        objection = {'id': 3, 'state': 'REQUEST_CHANGES', 'user': {'id': 2}, 'team': None, 'dismissed': False}
        approval = dict(objection, id=9, state='APPROVED')
        for fields in ({'user': None}, {'user': {'id': -1}}, {'user': {'login': 'same-name'}},
                       {'team': {}}, {'id': None}):
            with self.subTest(fields=fields):
                result = self.gate([dict(objection, **fields), dict(approval, **fields)])
                self.assertEqual(result['blocker']['kind'], 'review-blocked')

    def test_migrated_reviews_can_share_the_importers_user_id(self):
        rejection = {'id': 7, 'state': 'REQUEST_CHANGES', 'user': {'id': 2}, 'team': None,
                     'dismissed': False, 'commit_id': ''}
        approval = dict(rejection, id=8, state='APPROVED')
        original_url = 'https://example.invalid/source/repo'
        for old_commit, new_commit in (('', ''), ('', HEAD), (HEAD, '')):
            with self.subTest(old_commit=old_commit, new_commit=new_commit):
                result = self.gate([dict(rejection, commit_id=old_commit), dict(approval, commit_id=new_commit)],
                                   original_url=original_url)
                self.assertEqual(result['blocker']['kind'], 'review-blocked')
        request = dict(rejection, state='REQUEST_REVIEW')
        result = self.gate([request, dict(approval, commit_id=HEAD)], original_url=original_url)
        self.assertEqual(result['blocker']['kind'], 'review-blocked')
        self.assertEqual(self.gate([dict(rejection, commit_id=BASE), dict(approval, commit_id=HEAD)],
                                   original_url=original_url)['outcome'], 'ready')

    def test_incomplete_count_blocks_even_when_visible_reviews_look_resolved(self):
        rejection = {'id': 1, 'state': 'REQUEST_CHANGES', 'user': {'id': 2}, 'dismissed': False}
        approval = dict(rejection, id=2, state='APPROVED')
        for totals in ((None,), (2, 3)):
            with self.subTest(totals=totals):
                result = self.gate([rejection, approval], server_limit=1, review_totals=totals)
                self.assertEqual(result['blocker']['kind'], 'incomplete-history')

    def test_dismissed_rejection_followed_by_approval_is_ready(self):
        reviews = [{'state': 'REQUEST_CHANGES', 'dismissed': True, 'user': {'id': 2}},
                   {'state': 'APPROVED', 'dismissed': False, 'user': {'id': 2}}]
        self.assertEqual(self.gate(reviews)['outcome'], 'ready')

    def test_active_requests_on_later_review_pages_block(self):
        for state in ('REQUEST_CHANGES', 'REQUEST_REVIEW'):
            with self.subTest(state=state):
                result = self.gate([None, None, {'state': state, 'dismissed': False}], server_limit=2)
                self.assertEqual(result['outcome'], 'blocked')
                self.assertEqual(result['blocker']['kind'], 'review-blocked')

    def test_review_history_beyond_bound_cannot_pass(self):
        result = self.gate([{'state': 'APPROVED'}] * 1001)
        self.assertEqual(result['outcome'], 'blocked')
        self.assertEqual(result['blocker']['kind'], 'incomplete-history')

    def test_ready_gate_cancels_owned_push_verifies_provenance_and_merges(self):
        prov, w_http = self.fixture()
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
