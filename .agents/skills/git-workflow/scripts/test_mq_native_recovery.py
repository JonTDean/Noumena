"""Native queue ownership outlives transient errors and source-ref deletion."""
from unittest import mock
import unittest

from mq_config import QueueError
from mq_store import next_actionable_item
from mq_test_support import EngineFixture


class NativeRecoveryTests(EngineFixture, unittest.TestCase):
    def enrolled(self):
        ctx = self.enqueue()
        self.advance('waiting-ci')
        with mock.patch.object(self.forge, 'inspect_ci_and_gates', return_value={'outcome': 'queued-native'}):
            self.engine().step()
        return ctx

    def test_transport_error_retains_global_ownership_and_unblock_path(self):
        ctx = self.enrolled()
        with mock.patch.object(self.forge, 'find_pr', side_effect=QueueError('temporary read failure')):
            with mock.patch.object(self.forge, 'inspect_ci_and_gates', side_effect=QueueError('temporary read failure')):
                self.engine().step()
        row = ctx.status()['items'][0]
        self.assertTrue(row.get('native_owned'))
        self.assertEqual(row['state'], 'blocked')
        with self.assertRaises(QueueError):
            ctx.manage(row['id'], 'cancel')
        ledger = ctx.status()
        ledger['items'].append({'id': 'mq-2', 'state': 'queued'})
        self.assertIsNone(next_actionable_item(ledger, 'quarantine-independent')[0])
        self.assertEqual(ctx.manage(row['id'], 'unblock')['state'], 'queued-native')

    def test_native_merge_with_deleted_source_waits_for_exact_base_ci(self):
        ctx = self.enrolled()
        row = ctx.status()['items'][0]
        self.forge.merge_pr(row, row['pr_number'], row['head_sha'], row['base_sha'], row['title'], '')
        self.git('update-ref', '-d', 'refs/heads/feat/one', cwd=self.remote)
        self.engine().step()
        row = ctx.status()['items'][0]
        self.assertEqual(row['state'], 'waiting-base-ci')
        self.assertTrue(row['native_owned'])
        self.forge.base_outcome = 'blocked'
        self.engine().step()
        self.assertTrue(ctx.status()['items'][0]['native_owned'])
        ctx.manage(row['id'], 'unblock')
        self.forge.base_outcome = 'ready'
        self.engine().step()
        self.assertFalse(ctx.status()['items'][0]['native_owned'])
        self.assertEqual(ctx.status()['items'][0]['state'], 'merged')

    def test_verified_eviction_releases_gate_but_does_not_reenroll(self):
        ctx = self.enrolled()
        with mock.patch.object(self.forge, 'inspect_ci_and_gates', return_value={
                'outcome': 'blocked', 'blocker': {'kind': 'native-evicted', 'message': 'removed'}}):
            self.engine().step()
        row = ctx.status()['items'][0]
        self.assertEqual(row['state'], 'blocked')
        self.assertIs(row.get('native_owned'), False)
        self.assertEqual(ctx.manage(row['id'], 'cancel')['state'], 'canceled')

    def test_global_owner_precedes_an_earlier_unblocked_published_item(self):
        for owner in [
                {'state': 'queued-native', 'native_owned': True},
                {'state': 'merging', 'pending': {'action': 'merge'}},
                {'state': 'waiting-base-ci', 'merge_commit_sha': 'a' * 40}]:
            with self.subTest(owner=owner):
                earlier = {'id': 'mq-1', 'state': 'waiting-ci'}
                owned = {'id': 'mq-2', **owner}
                ledger = {'items': [earlier, owned]}
                for through in (None, 'mq-2'):
                    item, blocked = next_actionable_item(ledger, 'quarantine-independent', through)
                    self.assertIs(item, owned)
                    self.assertIsNone(blocked)
                item, blocked = next_actionable_item(ledger, 'quarantine-independent', 'mq-1')
                self.assertIsNone(item)
                self.assertIs(blocked, owned)

    def test_unblocking_earlier_row_cannot_displace_actual_enrollment(self):
        self.feature()
        ctx = self.context({'queue_policy': 'quarantine-independent'})
        ctx.enqueue({'branch': 'feat/one'})
        self.git('branch', 'feat/two')
        ctx.enqueue({'branch': 'feat/two'})
        engine = self.engine(ctx)
        for _ in range(3):
            engine.step()
        with mock.patch.object(self.forge, 'inspect_ci_and_gates', return_value={
                'outcome': 'blocked', 'blocker': {'kind': 'ci-failure', 'message': 'failed'}}):
            engine.step()
        for _ in range(3):
            engine.step()
        with mock.patch.object(self.forge, 'inspect_ci_and_gates', return_value={'outcome': 'queued-native'}):
            engine.step()
            ctx.manage('mq-0001', 'unblock')
            result = engine.step(through='mq-0002')
        self.assertEqual(result['item']['id'], 'mq-0002')
        self.assertEqual(ctx.status()['items'][0]['state'], 'waiting-ci')
