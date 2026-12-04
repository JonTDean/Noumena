"""Queue identity, intake, and worktree sharing on real Git repositories."""
import copy
import json
from unittest import mock

import mq_config
import mq_context
from test_mq_git import QueueGitTests


class ContextTests(QueueGitTests):
    def context(self, config=None, repo=None):
        cfg = copy.deepcopy(mq_config.DEFAULT_CONFIG)
        cfg.update(provider='local', require_signoff=True)
        cfg.update(config or {})
        return mq_context.QueueContext(repo or self.repo, cfg)

    def feature(self, branch='feat/one'):
        self.git('switch', '-qc', branch)
        (self.repo / 'one.txt').write_text('one\n')
        self.git('add', 'one.txt')
        self.git('commit', '-s', '-qm', 'feat: one')
        return self.git('rev-parse', 'HEAD')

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
