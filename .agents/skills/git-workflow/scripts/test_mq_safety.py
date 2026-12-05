"""Regression coverage for preservation and exact remote leases."""
from unittest import mock
import sys

import mq_git
import unittest
from mq_test_support import GitFixture


class GitSafetyTests(GitFixture, unittest.TestCase):
    def test_local_check_preserves_dirty_evidence(self):
        head = self.git('rev-parse', 'HEAD')
        config = {'local_checks': [[sys.executable, '-c', "open('base.txt','w').write('evidence')"]]}
        _, blocker = mq_git.verify_local_gates(self.qwt, {}, head, head, config)
        self.assertEqual(blocker['kind'], 'local-check')
        self.assertEqual((self.qwt / 'base.txt').read_text(), 'evidence')

    def test_failed_local_check_does_not_leak_output(self):
        head = self.git('rev-parse', 'HEAD')
        config = {'local_checks': [[sys.executable, '-c', "print('private-credential');exit(1)"]]}
        _, blocker = mq_git.verify_local_gates(self.qwt, {}, head, head, config)
        self.assertNotIn('private-credential', str(blocker))

    def test_deleted_remote_branch_is_not_recreated(self):
        head = self.git('rev-parse', 'HEAD')
        blocker = mq_git.push_synced_head(self.qwt, 'origin', 'feat/removed', head, head, True)
        self.assertEqual(blocker['kind'], 'concurrent-modification')
        self.assertIsNone(mq_git.remote_branch_head(self.qwt, 'origin', 'feat/removed'))

    def test_timeout_does_not_expose_command_arguments(self):
        import subprocess
        from mq_config import QueueError
        with mock.patch('mq_git.subprocess.run', side_effect=subprocess.TimeoutExpired(['git', 'private-credential'], 1)):
            with self.assertRaises(QueueError) as caught:
                mq_git.run_git(self.repo, 'fetch')
        self.assertNotIn('private-credential', str(caught.exception))

    def test_rebase_update_refs_cannot_change_unchecked_out_owner_branches(self):
        self.git('switch', '-qc', 'feat/owner')
        (self.repo / 'feature').write_text('feature')
        self.git('add', 'feature')
        self.git('commit', '-s', '-qm', 'feat: owner')
        before = self.git('rev-parse', 'HEAD')
        self.git('branch', 'feat/unrelated')
        self.git('switch', '-q', 'main')
        (self.repo / 'advance').write_text('advance')
        self.git('add', 'advance')
        self.git('commit', '-s', '-qm', 'feat: advance')
        self.git('config', 'rebase.updateRefs', 'true')
        head, blocker = mq_git.sync_in_worktree(self.qwt,
            {'id': 'mq-owner', 'branch': 'feat/owner', 'source_sha': before, 'sync_mode': 'rebase'},
            self.git('rev-parse', 'HEAD'), {'remote': 'origin'})
        self.assertIsNone(blocker)
        for branch in ('feat/owner', 'feat/unrelated'):
            self.assertEqual(self.git('rev-parse', branch), before)

    def rewrite_chain(self):
        other = self.root / 'redirect.git'
        self.git('clone', '--bare', '-q', str(self.remote), str(other))
        self.git('config', f'url.{self.remote}.insteadOf', 'queue-short')
        self.git('config', f'url.{other}.insteadOf', str(self.remote))
        self.git('remote', 'set-url', 'origin', 'queue-short')
        self.assertEqual(self.git('remote', 'get-url', 'origin'), str(self.remote))
        self.assertEqual(self.git('remote', 'get-url', '--push', 'origin'), str(self.remote))
        return other

    def test_read_rejects_a_second_literal_url_rewrite(self):
        from mq_config import QueueError
        other = self.rewrite_chain()
        self.git('update-ref', 'refs/heads/only-redirect', self.git('rev-parse', 'HEAD'), cwd=other)
        with self.assertRaises(QueueError):
            mq_git.remote_branch_head(self.repo, str(self.remote), 'only-redirect')

    def test_push_rejects_a_second_literal_url_rewrite(self):
        from mq_config import QueueError
        other = self.rewrite_chain()
        with self.assertRaises(QueueError):
            mq_git.push_synced_head(self.repo, str(self.remote), 'feat/redirect',
                                    self.git('rev-parse', 'HEAD'), None)
        for target in (self.remote, other):
            self.assertEqual(self.git('for-each-ref', '--format=%(refname)', 'refs/heads/feat/', cwd=target), '')

    def test_branch_push_never_follows_local_annotated_tags(self):
        import os
        isolated = {'GIT_CONFIG_NOSYSTEM': '1', 'GIT_CONFIG_GLOBAL': os.devnull,
                    'GIT_ALLOW_PROTOCOL': 'file'}
        with mock.patch.dict(os.environ, isolated):
            base = self.git('rev-parse', 'HEAD')
            self.git('tag', '-a', 'v0.0.2-alpha.fixture', '-m', 'local-only tag', base)
            self.git('config', 'push.followTags', 'true')
            self.git('switch', '-qc', 'feat/fixture')
            (self.repo / 'feature.txt').write_text('feature\n')
            self.git('add', 'feature.txt')
            self.git('commit', '-s', '-qm', 'feat: fixture')
            head = self.git('rev-parse', 'HEAD')
            rewritten = self.git('commit-tree', self.git('rev-parse', 'HEAD^{tree}'),
                                 '-p', base, '-m', 'feat: rewritten fixture')
            for mode, prior, candidate, rewrite in [('new', None, head, False),
                    ('fast-forward', base, head, False), ('rewrite', head, rewritten, True)]:
                with self.subTest(mode=mode):
                    target = self.root / f'{mode}.git'
                    self.git('init', '--bare', '-q', str(target))
                    if prior:
                        self.git('push', '-q', '--no-follow-tags', str(target),
                                 f'{prior}:refs/heads/feat/fixture')
                    if rewrite:
                        self.assertFalse(mq_git.is_ancestor(self.repo, prior, candidate))
                    blocker = mq_git.push_synced_head(self.repo, str(target), 'feat/fixture',
                                                      candidate, prior, rewrite)
                    self.assertIsNone(blocker)
                    self.assertEqual(self.git('for-each-ref', '--format=%(refname) %(objectname)', cwd=target),
                                     f'refs/heads/feat/fixture {candidate}')
            self.assertEqual(self.git('cat-file', '-t', 'refs/tags/v0.0.2-alpha.fixture'), 'tag')
