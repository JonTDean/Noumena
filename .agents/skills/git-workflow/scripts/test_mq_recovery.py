"""Recovery must never replay an uncertain write or bypass a global base gate."""
from unittest import mock

from mq_config import QueueError
from mq_store import next_actionable_item
import unittest
from mq_test_support import EngineFixture


class RecoveryTests(EngineFixture, unittest.TestCase):
    def test_ambiguous_merge_blocks_independent_quarantine(self):
        ledger = {'items': [
            {'id': 'mq-1', 'state': 'blocked', 'pending': {'action': 'merge'}},
            {'id': 'mq-2', 'state': 'queued'}]}
        item, blocker = next_actionable_item(ledger, 'quarantine-independent')
        self.assertIsNone(item)
        self.assertEqual(blocker['id'], 'mq-1')

    def test_base_failure_blocks_independent_quarantine(self):
        ledger = {'items': [
            {'id': 'mq-1', 'state': 'blocked', 'merge_commit_sha': 'a' * 40},
            {'id': 'mq-2', 'state': 'queued'}]}
        item, blocker = next_actionable_item(ledger, 'quarantine-independent')
        self.assertIsNone(item)

    def test_unblock_unpublished_local_failure_returns_to_prepare(self):
        ctx = self.enqueue()
        with ctx.store.ledger_lock():
            ledger = ctx.store.load_ledger()
            ledger['items'][0].update(state='blocked', head_sha=ledger['items'][0]['source_sha'])
            ctx.store.save_ledger(ledger)
        row = ctx.manage('mq-0001', 'unblock')
        self.assertEqual(row['state'], 'queued')

    def test_local_head_change_after_intake_blocks_push(self):
        self.enqueue()
        (self.repo / 'another').write_text('edit')
        self.git('add', 'another')
        self.git('commit', '-s', '-qm', 'feat: concurrent owner edit')
        row = self.advance('blocked')
        self.assertEqual(row['blocker']['kind'], 'concurrent-modification')
        self.assertEqual(self.forge.creates, 0)

    def test_checkpoint_before_unattempted_merge_blocks_without_replay(self):
        ctx = self.enqueue()
        self.advance('ready-to-merge')
        with mock.patch.object(self.forge, 'merge_pr', side_effect=KeyboardInterrupt):
            with self.assertRaises(KeyboardInterrupt):
                self.engine().step()
        self.engine().step()
        row = ctx.status()['items'][0]
        self.assertEqual(row['state'], 'blocked')
        self.assertEqual(self.forge.merges, 0)
        with self.assertRaises(QueueError):
            ctx.manage(row['id'], 'cancel')

    def test_lost_push_response_is_reconciled(self):
        self.enqueue()
        import mq_engine
        original = mq_engine.push_synced_head
        def lost(*args, **kwargs):
            original(*args, **kwargs)
            raise QueueError('lost push response')
        with mock.patch('mq_engine.push_synced_head', side_effect=lost):
            self.engine().step()
            self.engine().step()
        self.advance('merged')
        self.assertEqual(self.forge.creates, 1)

    def test_stacked_squash_delivery_keeps_only_second_slice(self):
        first = self.feature()
        self.git('switch', '-qc', 'feat/two')
        (self.repo / 'two').write_text('two')
        self.git('add', 'two')
        self.git('commit', '-s', '-qm', 'feat: two')
        ctx = self.context()
        rows = ctx.enqueue_manifest([{'branch': 'feat/one'}, {'branch': 'feat/two'}])
        self.assertEqual(rows[1]['predecessor_tip'], first)
        for _ in range(20):
            result = self.engine().step()
            if result['outcome'] == 'blocked':
                self.fail(str(result))
            if all(i['state'] == 'merged' for i in ctx.status()['items']):
                break
        rows = ctx.status()['items']
        self.assertTrue(all(i['state'] == 'merged' for i in rows))
        self.assertEqual(rows[1]['size']['review']['files'], 1)
        self.assertEqual(self.forge.merges, 2)
