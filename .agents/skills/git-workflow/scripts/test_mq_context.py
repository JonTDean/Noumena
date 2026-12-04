"""Queue identity, intake, and worktree sharing on real Git repositories."""
import copy
import json
from unittest import mock

import mq_config
import mq_context
import unittest
from mq_test_support import ContextFixture


class ContextTests(ContextFixture, unittest.TestCase):
    def test_pins_head_and_rejects_config_drift(self):
        head = self.feature()
        ctx = self.context()
        row = ctx.enqueue({'branch': 'feat/one', 'title': 'feat: one'})
        self.assertEqual(row['source_sha'], head)
        with self.assertRaisesRegex(mq_config.QueueError, 'identity'):
            self.context({'merge_method': 'merge'})
        self.assertEqual(self.context().status()['items'][0]['source_sha'], head)

    def test_manifest_validation_is_atomic(self):
        self.feature()
        ctx = self.context()
        with self.assertRaises(mq_config.QueueError):
            ctx.enqueue_manifest([{'branch': 'feat/one'}, {'branch': 'missing'}])
        self.assertEqual(ctx.status()['items'], [])

    def test_identity_shared_from_linked_worktree(self):
        self.feature()
        other = self.root / 'agent'
        self.git('worktree', 'add', '-q', '--detach', str(other))
        first, second = self.context(), self.context(repo=other)
        self.assertEqual(first.store.state_dir, second.store.state_dir)
        first.enqueue({'branch': 'feat/one'})
        self.assertEqual(len(second.status()['items']), 1)

    def test_binding_rejects_url_rewrites_before_transport(self):
        self.git('config', f'url.{self.remote}.insteadOf', 'queue-short')
        self.git('remote', 'set-url', 'origin', 'queue-short')
        with self.assertRaisesRegex(mq_config.QueueError, 'rewrite'):
            self.context()
