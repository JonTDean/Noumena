"""Deterministic forge with real Git pushes and squash merges."""
import copy

from mq_config import QueueError
from mq_context import QueueContext
import mq_engine
import unittest
from mq_test_support import EngineFixture


class EngineTests(EngineFixture, unittest.TestCase):
    def test_complete_squash_and_base_gate(self):
        self.enqueue()
        self.advance('merged')
        self.assertEqual((self.forge.creates, self.forge.merges), (1, 1))

    def test_lost_create_response_reconciles_without_duplicate(self):
        self.enqueue()
        self.forge.fail_after = 'publish'
        self.advance('waiting-ci')
        self.assertEqual(self.forge.creates, 1)

    def test_lost_merge_response_reconciles_once_after_restart(self):
        self.enqueue()
        self.forge.fail_after = 'merge'
        self.advance('merged')
        self.assertEqual(self.forge.merges, 1)

    def test_base_move_after_ready_does_not_merge(self):
        self.enqueue()
        self.advance('ready-to-merge')
        self.git('switch', '-q', 'main')
        (self.repo / 'base2').write_text('new')
        self.git('add', 'base2')
        self.git('commit', '-s', '-qm', 'feat: concurrent base')
        self.git('push', '-q', 'origin', 'main')
        self.engine().step()
        self.assertEqual(self.forge.merges, 0)
        self.assertEqual(self.context().status()['items'][0]['state'], 'queued')

    def test_post_merge_failure_blocks_quarantine(self):
        self.enqueue()
        self.forge.base_outcome = 'blocked'
        row = self.advance('blocked')
        self.assertIsNotNone(row['merge_commit_sha'])
        self.assertEqual(self.engine().step()['outcome'], 'blocked')
