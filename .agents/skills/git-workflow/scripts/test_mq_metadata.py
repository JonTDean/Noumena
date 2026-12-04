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
