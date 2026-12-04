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
