"""Process locks, durable retry budgets, native cancellation and exact refs."""
import multiprocessing
from unittest import mock
import unittest

from mq_config import QueueError, RunnerActiveError
from mq_store import QueueStore
from mq_test_support import EngineFixture


def hold_runner(path, connection):
    with QueueStore(path).runner_lock():
        connection.send(True)
        connection.recv()


class BoundaryTests(EngineFixture, unittest.TestCase):
    def test_runner_lock_excludes_another_process(self):
        ctx = self.enqueue()
        parent, child = multiprocessing.Pipe()
        process = multiprocessing.Process(target=hold_runner, args=(ctx.store.state_dir, child))
        process.start()
        try:
            self.assertTrue(parent.poll(5))
            parent.recv()
            with self.assertRaises(RunnerActiveError):
                self.engine().step()
        finally:
            parent.send(True)
            process.join(5)
            if process.is_alive():
                process.kill()
                process.join()
        self.assertEqual(process.exitcode, 0)

    def test_retry_budget_survives_lost_restart_response(self):
        ctx = self.enqueue()
        self.advance('waiting-ci')
        self.forge.wp = mock.Mock()
        self.forge.wp.restart_pipeline.side_effect = QueueError('lost restart response')
        with mock.patch.object(self.forge, 'inspect_ci_and_gates', return_value={'outcome': 'restart', 'pipeline': 4}):
            self.engine().step()
            self.engine().step()
            self.engine().step()
        self.assertEqual(self.forge.wp.restart_pipeline.call_count, 1)
        self.assertEqual(ctx.status()['items'][0]['restarted'], [4])
        self.assertEqual(ctx.status()['items'][0]['state'], 'blocked')

    def test_native_item_cannot_be_canceled(self):
        ctx = self.enqueue()
        with ctx.store.ledger_lock():
            ledger = ctx.store.load_ledger()
            ledger['items'][0]['state'] = 'queued-native'
            ctx.store.save_ledger(ledger)
        with self.assertRaises(QueueError):
            ctx.manage('mq-0001', 'cancel')

    def test_remote_head_change_after_ready_blocks_merge(self):
        ctx = self.enqueue()
        self.advance('ready-to-merge')
        old = self.git('rev-parse', 'main')
        self.git('update-ref', 'refs/heads/feat/one', old, cwd=self.remote)
        result = self.engine().step()
        self.assertEqual(result['outcome'], 'blocked')
        self.assertEqual(self.forge.merges, 0)

    def test_base_move_during_local_checks_preserves_original_lease(self):
        ctx = self.enqueue()
        self.engine().step()
        import mq_engine
        original = mq_engine.verify_local_gates
        def gates(*args):
            result = original(*args)
            self.git('switch', '-q', 'main')
            (self.repo / 'base-change').write_text('concurrent')
            self.git('add', 'base-change')
            self.git('commit', '-s', '-qm', 'feat: concurrent base')
            self.git('push', '-q', 'origin', 'main')
            return result
        with mock.patch('mq_engine.verify_local_gates', side_effect=gates):
            self.engine().step()
        row = ctx.status()['items'][0]
        self.assertEqual(row['state'], 'blocked')
        self.assertIsNone(row['remote_tip'])
        self.assertEqual(ctx.manage(row['id'], 'unblock')['state'], 'queued')
        self.advance('merged')

    def test_canceled_dependency_does_not_report_completed_queue(self):
        ctx = self.enqueue()
        self.git('branch', 'feat/two')
        ctx.enqueue({'branch': 'feat/two', 'depends_on': 'mq-0001'})
        ctx.manage('mq-0001', 'cancel')
        self.assertEqual(self.engine().step()['outcome'], 'waiting')
