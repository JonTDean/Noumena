"""Fail-closed provider checks; all transports are offline."""
import copy
import json
import unittest

from mq_config import DEFAULT_CONFIG
from mq_gitea import GiteaProvider
from mq_github import GitHubProvider
from mq_woodpecker import WoodpeckerMonitor, cancellation_allowed
from test_mq_woodpecker import FakeHttp

HEAD, BASE = 'a' * 40, 'b' * 40


class AdapterSafetyTests(unittest.TestCase):
    def test_pipeline_detail_must_match_list_provenance(self):
        listing = dict(number=2, event='pull_request', commit=HEAD, ref='refs/pull/3/head', branch='main')
        for field, bad in [('event', 'push'), ('commit', BASE), ('ref', 'refs/pull/4/head'), ('branch', 'other')]:
            with self.subTest(field=field):
                detail = dict(listing, status='success', **{field: bad})
                http = FakeHttp(lambda m, p, d: [listing] if p.partition('?')[0].endswith('/pipelines') else detail)
                monitor = WoodpeckerMonitor({'repo_id': 1}, 'main', 'git.invalid', http)
                self.assertEqual(monitor.inspect_pr_pipeline('feat/x', 3, HEAD)['outcome'], 'blocked')
                self.assertTrue(all(m == 'GET' for m, _, _ in http.calls))

    def test_custom_base_release_tags_and_unknown_publishers_are_preserved(self):
        allow = {'ci': ['clone', 'ci']}
        template = dict(number=1, event='push', status='running', commit=HEAD,
                        ref='refs/heads/feat/x', workflows=[{'name': 'ci', 'children': [{'name': 'clone'}, {'name': 'ci'}]}])
        for branch, event in [('main', 'push'), ('release/v1', 'push'), ('feat/x', 'tag'), ('feat/x', 'pull_request')]:
            detail = dict(template, ref=f'refs/heads/{branch}', event=event)
            self.assertFalse(cancellation_allowed(detail, branch, HEAD, allow))
        http = FakeHttp(lambda m, p, d: self.fail('custom base cleanup must not call transport'))
        monitor = WoodpeckerMonitor({'repo_id': 1, 'cancel_duplicate_push_workflows': allow}, 'stable', 'git.invalid', http)
        self.assertEqual(monitor.duplicate_push_candidates('stable', HEAD), [])
        self.assertFalse(cancellation_allowed(template, 'feat/x', HEAD, {'ci': ['clone', 'ci', 'publish']}))
        template['workflows'][0]['children'].append({'name': 'release'})
        self.assertFalse(cancellation_allowed(template, 'feat/x', HEAD, allow))

    def test_gitea_wrong_base_or_repository_blocks_before_status_lookup(self):
        cfg = copy.deepcopy(DEFAULT_CONFIG)
        cfg['gitea'].update(host='git.invalid', repo='owner/repo', required_contexts=['ci'])
        cfg['provider'] = 'gitea'
        cfg['woodpecker'].update(url='https://ci.invalid', repo_id=1, post_merge_base_steps=['ci'])
        good = dict(number=3, state='open', merged=False, title='feat: x',
                    head={'sha': HEAD, 'ref': 'feat/x', 'repo': {'full_name': 'owner/repo'}},
                    base={'ref': 'main', 'sha': BASE}, mergeable=True)
        for change in ('base', 'repository', 'head'):
            pr = copy.deepcopy(good)
            if change == 'base':
                pr['base']['ref'] = 'other'
            elif change == 'repository':
                pr['head']['repo']['full_name'] = 'fork/repo'
            else:
                pr['head']['sha'] = BASE
            def response(method, path, data):
                if path == '':
                    return {'allow_squash_merge': True}
                if path == '/branch_protections':
                    return [{'rule_name': 'main', 'enable_status_check': True,
                             'block_on_outdated_branch': True, 'status_check_contexts': ['ci']}]
                if path == '/pulls/3':
                    return pr
                self.fail(path)
            provider = GiteaProvider(cfg, FakeHttp(response), FakeHttp(lambda *a: self.fail('unexpected Woodpecker inspection')))
            result = provider.inspect_ci_and_gates({'branch': 'feat/x'}, 3, HEAD, BASE)
            self.assertEqual(result['outcome'], 'blocked', change)

    def test_github_checks_require_exact_head_complete_rollup_and_protection(self):
        cfg = copy.deepcopy(DEFAULT_CONFIG)
        cfg['github'] = {'repo': 'owner/repo', 'native_queue': 'off'}
        pr = dict(state='OPEN', headRefOid=HEAD, baseRefName='main', isDraft=False,
                  mergeable='MERGEABLE', mergeStateStatus='CLEAN', reviewDecision='APPROVED',
                  reviewThreads={'pageInfo': {'hasNextPage': False}, 'nodes': []},
                  baseRef={'branchProtectionRule': {'requiresStatusChecks': True,
                           'requiresStrictStatusChecks': True, 'requiredStatusCheckContexts': ['ci', 'dco']}},
                  commits={'nodes': [{'commit': {'oid': HEAD, 'statusCheckRollup': {'contexts': {
                      'pageInfo': {'hasNextPage': False}, 'nodes': [
                          {'__typename': 'StatusContext', 'context': 'ci', 'state': 'SUCCESS'},
                          {'__typename': 'StatusContext', 'context': 'dco', 'state': 'SUCCESS'}]}}}}]})
        variants = []
        for field, value in [('headRefOid', BASE), ('baseRefName', 'other'), ('reviewDecision', 'CHANGES_REQUESTED')]:
            variants.append((dict(pr, **{field: value}), 'blocked'))
        bad = copy.deepcopy(pr)
        bad['commits']['nodes'][0]['commit']['oid'] = BASE
        variants.append((bad, 'waiting'))
        bad = copy.deepcopy(pr)
        bad['commits']['nodes'][0]['commit']['statusCheckRollup']['contexts']['pageInfo']['hasNextPage'] = True
        variants.append((bad, 'blocked'))
        bad = copy.deepcopy(pr)
        bad['baseRef']['branchProtectionRule']['requiresStrictStatusChecks'] = False
        variants.append((bad, 'blocked'))
        for payload, expected in [(pr, 'ready'), *variants]:
            provider = GitHubProvider(cfg, lambda args: json.dumps({'data': {'repository': {'pullRequest': payload}}}))
            self.assertEqual(provider.inspect_ci_and_gates({'branch': 'feat/x'}, 3, HEAD, BASE)['outcome'], expected)

    def test_clone_restart_never_restarts_publisher_or_base_runs(self):
        from unittest import mock
        monitor = WoodpeckerMonitor({'repo_id': 1, 'restart_expired_clone_once': True},
                                    'main', 'git.invalid', FakeHttp(lambda *a: {}))
        detail = {'event': 'pull_request', 'workflows': [
            {'name': 'ci', 'children': [{'name': 'clone'}, {'name': 'ci'}]}]}
        with mock.patch('mq_woodpecker.is_first_clone_token_expiry', return_value=True):
            self.assertTrue(monitor._restart_candidate(detail))
            detail['event'] = 'push'
            self.assertFalse(monitor._restart_candidate(detail))
            detail['event'] = 'pull_request'
            detail['workflows'][0]['children'].append({'name': 'main-image'})
            self.assertFalse(monitor._restart_candidate(detail))
