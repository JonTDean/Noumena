"""CLI subprocess tests exercise actual parsing, pins and bounded runner exits."""
import json
from contextlib import nullcontext
from pathlib import Path
import subprocess
import sys
from unittest import mock

import merge_queue
import unittest
from mq_test_support import ContextFixture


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

    def test_run_bound_returns_incomplete(self):
        engine = mock.Mock()
        engine.store.runner_lock.return_value = nullcontext()
        engine.step.return_value = {'outcome': 'progress', 'item': {'state': 'waiting-ci', 'id': 'mq-1'}}
        engine.ctx.status.return_value = {'items': [{'state': 'waiting-ci', 'id': 'mq-1'}]}
        with mock.patch('merge_queue.time.sleep'):
            code = merge_queue.run_bounded(engine, max_steps=2, poll_seconds=0, max_seconds=1)
        self.assertEqual(code, 4)
        self.assertEqual(engine.step.call_count, 2)

    def test_readonly_status_does_not_create_queue(self):
        result = self.cli('status')
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertFalse((self.repo / '.git/merge-queue').exists())
