"""Existing authored PR fields survive omitted input and ambiguous edits."""
from unittest import mock
import unittest

from mq_config import QueueError
from mq_test_support import EngineFixture


class MetadataTests(EngineFixture, unittest.TestCase):
    def existing(self, **spec):
        self.feature()
        ctx = self.context()
        row = ctx.enqueue({'branch': 'feat/one', **spec})
        self.forge.prs['feat/one'] = dict(number=9, state='open', merged=False, head_sha=row['source_sha'],
            head_ref='feat/one', base_ref='main', head_repo='local', merge_commit_sha=None,
            title='feat: authored review title', body='Review instructions\nCloses #7')
        return ctx

    def resume_failed_discovery(self, ctx):
        with mock.patch.object(self.forge, 'find_pr', side_effect=QueueError('GET failed')):
            self.assertEqual(self.engine().step()['outcome'], 'blocked')
        row = ctx.status()['items'][0]
        self.assertNotIn('pending', row)
        ctx.manage(row['id'], 'unblock')
        self.advance('merged')
        self.assertEqual(self.forge.prs['feat/one']['body'], 'requested body')

    def test_numbered_pr_resumes_publication_after_discovery_failure(self):
        ctx = self.existing(pr_number=9, body='requested body')
        self.engine().step()
        self.engine().step()
        self.resume_failed_discovery(ctx)
        self.assertEqual(self.forge.creates, 1)

    def test_newly_synchronized_head_resumes_its_own_publication(self):
        ctx = self.existing(pr_number=9, body='requested body')
        old_head = self.advance('waiting-ci')['head_sha']
        self.git('switch', '-q', 'main')
        (self.repo / 'base2').write_text('new base')
        self.git('add', 'base2')
        self.git('commit', '-s', '-qm', 'feat: concurrent base')
        self.git('push', '-q', 'origin', 'main')
        self.engine().step()  # Invalidate the old base.
        self.engine().step()
        self.engine().step()
        new_head = self.git('rev-parse', 'feat/one', cwd=self.remote)
        self.assertNotEqual(old_head, new_head)
        self.forge.prs['feat/one'].update(head_sha=new_head, body='changed during sync')
        self.resume_failed_discovery(ctx)
        self.assertEqual(self.forge.creates, 2)

    def test_omitted_existing_metadata_is_preserved(self):
        ctx = self.existing()
        self.advance('waiting-ci')
        pr = self.forge.prs['feat/one']
        self.assertEqual(pr.get('title'), 'feat: authored review title')
        self.assertEqual(pr.get('body'), 'Review instructions\nCloses #7')
        self.assertEqual(ctx.status()['items'][0]['title'], pr['title'])

    def test_dropped_unapplied_metadata_edit_is_not_reconciled_as_success(self):
        ctx = self.existing(title='feat: requested title', body='requested body')
        self.engine().step()
        self.engine().step()
        with mock.patch.object(self.forge, 'ensure_pr', side_effect=QueueError('lost edit response')):
            self.engine().step()
        self.engine().step()
        row = ctx.status()['items'][0]
        self.assertEqual(row['state'], 'blocked')
        self.assertEqual(row['pending']['action'], 'publish')
        ctx.manage(row['id'], 'unblock')
        self.assertEqual(self.engine().step()['outcome'], 'blocked')
        self.assertEqual(self.forge.creates, 0)
        self.assertEqual(self.forge.prs['feat/one']['body'], 'Review instructions\nCloses #7')

    def test_applied_metadata_edit_lost_response_reconciles_exact_fields(self):
        ctx = self.existing(title='feat: requested title', body='')
        self.forge.fail_after = 'publish'
        row = self.advance('waiting-ci')
        self.assertEqual(self.forge.prs['feat/one'].get('title'), 'feat: requested title')
        self.assertEqual(self.forge.prs['feat/one'].get('body'), '')
        self.assertNotIn('pending', row)


class AdapterMetadataTests(unittest.TestCase):
    def test_gitea_omitted_fields_are_not_patched(self):
        import copy
        from mq_config import DEFAULT_CONFIG
        from mq_gitea import GiteaProvider
        from test_mq_woodpecker import FakeHttp
        cfg = copy.deepcopy(DEFAULT_CONFIG)
        cfg['provider'] = 'gitea'
        cfg['gitea'].update(host='git.invalid', repo='owner/repo', required_contexts=['ci', 'dco'], stage_as_wip=True)
        cfg['woodpecker'].update(url='https://ci.invalid', repo_id=1, post_merge_base_steps=['ci'])
        raw = dict(number=1, state='open', title='feat: authored', body='author body',
                   head={'ref': 'feat/x', 'sha': 'a'*40, 'repo': {'full_name': 'owner/repo'}},
                   base={'ref': 'main', 'sha': 'b'*40})
        edits = []
        def handler(method, path, data):
            if method == 'PATCH':
                edits.append(data)
                raw.update(data)
            return raw
        provider = GiteaProvider(cfg, FakeHttp(handler), FakeHttp(lambda *a: {}))
        item = {'branch': 'feat/x', 'pr_number': 1}
        pr = provider.ensure_pr(item, 'a'*40, 'b'*40, None, None)
        self.assertEqual(edits, [])
        self.assertEqual((pr['title'], pr['body']), ('feat: authored', 'author body'))
        provider.ensure_pr(item, 'a'*40, 'b'*40, None, '')
        self.assertEqual(edits, [{'body': ''}])
        self.assertEqual(raw['title'], 'feat: authored')

    def test_github_omitted_fields_are_not_edited(self):
        import copy
        import json
        from pathlib import Path
        from mq_config import DEFAULT_CONFIG
        from mq_github import GitHubProvider
        cfg = copy.deepcopy(DEFAULT_CONFIG)
        cfg['github'] = {'repo': 'owner/repo'}
        raw = dict(number=1, state='OPEN', title='feat: authored', body='author body',
                   headRefOid='a'*40, headRefName='feat/x', baseRefName='main', isCrossRepository=False)
        edits = []
        def runner(args):
            if args[:2] == ['pr', 'edit']:
                edits.append(args)
                if '--body-file' in args:
                    raw['body'] = Path(args[args.index('--body-file')+1]).read_text()
                return ''
            return json.dumps(raw)
        provider = GitHubProvider(cfg, runner)
        item = {'branch': 'feat/x', 'pr_number': 1}
        pr = provider.ensure_pr(item, 'a'*40, 'b'*40, None, None)
        self.assertEqual(edits, [])
        self.assertEqual((pr['title'], pr['body']), ('feat: authored', 'author body'))
        provider.ensure_pr(item, 'a'*40, 'b'*40, None, '')
        self.assertNotIn('--title', edits[0])
        self.assertEqual(raw['title'], 'feat: authored')


class PublicationRaceTests(EngineFixture, unittest.TestCase):
    def test_planned_create_never_edits_a_pr_created_between_lookups(self):
        ctx = self.enqueue()
        self.engine().step()
        self.engine().step()
        original = self.forge.ensure_pr
        def appeared(item, head, base, title, body):
            self.forge.prs[item['branch']] = dict(number=17, state='open', merged=False,
                head_sha=head, head_ref=item['branch'], base_ref='main', head_repo='local',
                merge_commit_sha=None, title='feat: authored racing PR', body='Keep author instructions')
            return original(item, head, base, title, body)
        with mock.patch.object(self.forge, 'ensure_pr', side_effect=appeared):
            result = self.engine().step()
        self.assertEqual(result['outcome'], 'blocked')
        self.assertEqual(self.forge.prs['feat/one']['body'], 'Keep author instructions')
        self.assertEqual(self.forge.creates, 0)
        self.assertEqual(ctx.status()['items'][0]['publication_target']['kind'], 'create')

    def test_edit_recovery_cannot_accept_a_different_pr_number(self):
        ctx = self.enqueue()
        self.engine().step()
        self.engine().step()
        head = ctx.status()['items'][0]['head_sha']
        self.forge.prs['feat/one'] = dict(number=7, state='open', merged=False,
            head_sha=head, head_ref='feat/one', base_ref='main', head_repo='local',
            merge_commit_sha=None, title='feat: one', body='authored')
        with mock.patch.object(self.forge, 'ensure_pr', side_effect=QueueError('lost edit response')):
            self.engine().step()
        self.forge.prs['feat/one']['number'] = 8
        result = self.engine().step()
        self.assertEqual(result['outcome'], 'blocked')
        self.assertEqual(ctx.status()['items'][0]['pending']['target']['number'], 7)


class AdapterPublicationTargetTests(unittest.TestCase):
    def test_both_adapters_refuse_create_to_edit_and_edit_retargeting(self):
        import copy
        from mq_config import DEFAULT_CONFIG, PublicationConflict
        from mq_gitea import GiteaProvider
        from mq_github import GitHubProvider
        cfg = copy.deepcopy(DEFAULT_CONFIG)
        cfg['provider'] = 'gitea'
        cfg['gitea'].update(host='git.invalid', repo='owner/repo', required_contexts=['ci', 'dco'])
        cfg['woodpecker'].update(url='https://ci.invalid', repo_id=1, post_merge_base_steps=['ci'])
        cfg['github'] = {'repo': 'owner/repo'}
        http, runner = mock.Mock(), mock.Mock()
        providers = [GiteaProvider(cfg, http, mock.Mock()), GitHubProvider(cfg, runner)]
        for provider in providers:
            for kind, number, observed_number, observed_head in [
                    ('create', None, 11, 'a'*40), ('edit', 10, 11, 'a'*40), ('edit', 10, 10, 'b'*40)]:
                with self.subTest(provider=type(provider).__name__, kind=kind, head=observed_head):
                    target = {'kind': kind, 'number': number, 'head': 'a'*40}
                    item = {'branch': 'feat/x', 'publication_target': target,
                            'publication': {'title': 'feat: generated', 'body': ''}}
                    existing = dict(number=observed_number, state='open', merged=False,
                                    head_sha=observed_head, head_ref='feat/x', base_ref='main',
                                    head_repo='owner/repo', title='feat: authored', body='keep')
                    with mock.patch.object(provider, 'find_pr', return_value=existing) as lookup:
                        with self.assertRaises(PublicationConflict):
                            provider.ensure_pr(item, 'a'*40, 'b'*40, None, None)
                    lookup.assert_called_once_with('feat/x', number)
                    self.assertEqual(existing['body'], 'keep')
        http.request.assert_not_called()
        runner.assert_not_called()
