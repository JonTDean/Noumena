"""CLI subprocess tests exercise actual parsing, pins and bounded runner exits."""
import json
from contextlib import nullcontext
from pathlib import Path
import subprocess
import sys
from unittest import mock

import merge_queue
import unittest
from mq_test_support import ContextFixture, EngineFixture


class CliTests(ContextFixture, unittest.TestCase):
    def cli(self, *args):
        return subprocess.run([sys.executable, '-B', str(Path(merge_queue.__file__)),
                               *args, '--repo', str(self.repo)], capture_output=True, text=True)

    def setUp(self):
        super().setUp()
        (self.repo / '.agents').mkdir()
        (self.repo / '.agents/git-workflow-queue.json').write_text(json.dumps({'provider': 'local'}))

    def test_intake_status_and_cancel(self):
        self.feature()
        result = self.cli('enqueue', '--branch', 'feat/one', '--title', 'feat: one')
        self.assertEqual(result.returncode, 0, result.stdout)
        item = json.loads(result.stdout)
        result = self.cli('status')
        self.assertEqual(json.loads(result.stdout)['items'][0]['id'], item['id'])
        result = self.cli('cancel', '--id', item['id'])
        self.assertEqual(json.loads(result.stdout)['state'], 'canceled')

    def test_readonly_config_does_not_create_queue(self):
        result = self.cli('config')
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertFalse((self.repo / '.git/merge-queue').exists())

    def assert_run_bound(self, seconds_per_step, expected_steps):
        engine = mock.Mock()
        engine.store.runner_lock.return_value = nullcontext()
        engine.step.return_value = {'outcome': 'progress', 'item': {'state': 'waiting-ci', 'id': 'mq-1'}}
        engine.ctx.status.return_value = {'items': [{'state': 'waiting-ci', 'id': 'mq-1'}]}
        clock = mock.Mock(monotonic=lambda: engine.step.call_count * seconds_per_step)
        with mock.patch.object(merge_queue, 'time', clock), mock.patch.object(merge_queue, 'emit') as emit:
            code = merge_queue.run_bounded(engine, max_steps=2, poll_seconds=0, max_seconds=1)
        self.assertEqual(code, 4)
        self.assertEqual(engine.step.call_count, expected_steps)
        self.assertEqual(emit.call_args, mock.call({'outcome': 'bounded-incomplete'}))

    def test_run_step_bound_returns_incomplete(self):
        self.assert_run_bound(seconds_per_step=0, expected_steps=2)

    def test_run_deadline_returns_incomplete_before_step_bound(self):
        self.assert_run_bound(seconds_per_step=1, expected_steps=1)

    def test_readonly_status_does_not_create_queue(self):
        result = self.cli('status')
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertFalse((self.repo / '.git/merge-queue').exists())



class QuarantineRunTests(EngineFixture, unittest.TestCase):
    def run_pair(self, policy, through='mq-0002', fail_base=False):
        self.feature()
        self.git('branch', 'feat/two')
        ctx = self.context({'queue_policy': policy})
        ctx.enqueue({'branch': 'feat/one'})
        ctx.enqueue({'branch': 'feat/two'})
        if fail_base:
            self.forge.base_outcome = 'blocked'

        def inspect(item, number, head, base):
            if item['branch'] == 'feat/one' and not fail_base:
                return {'outcome': 'blocked', 'blocker': {'kind': 'ci-failure', 'message': 'PR failed'}}
            return {'outcome': 'ready'}

        # These cases exercise queue transitions while real Git operations may take variable time.
        clock = mock.Mock(monotonic=lambda: 0)
        with (mock.patch.object(self.forge, 'inspect_ci_and_gates', side_effect=inspect),
              mock.patch.object(merge_queue, 'time', clock), mock.patch.object(merge_queue, 'emit')):
            code = merge_queue.run_bounded(self.engine(ctx), 20, 0, 20, through)
        return code, [item['state'] for item in ctx.status()['items']]

    def test_quarantine_runs_independent_successor_in_one_invocation(self):
        self.assertEqual(self.run_pair('quarantine-independent'), (0, ['blocked', 'merged']))

    def test_quarantine_does_not_escape_prefix(self):
        self.assertEqual(self.run_pair('quarantine-independent', through='mq-0001'), (2, ['blocked', 'queued']))

    def test_quarantine_halts_for_global_base_owner(self):
        self.assertEqual(self.run_pair('quarantine-independent', fail_base=True), (2, ['blocked', 'queued']))
        self.assertEqual(self.forge.merges, 1)

    def test_strict_serial_halts_for_first_ci_failure(self):
        self.assertEqual(self.run_pair('strict-serial'), (2, ['blocked', 'queued']))
