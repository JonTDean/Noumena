"""Deterministic forge with real Git pushes and squash merges."""
import copy

from mq_config import QueueError
from mq_context import QueueContext
import mq_engine
from test_mq_context import ContextTests


class FakeForge:
    def __init__(self, test):
        self.test = test
        self.prs = {}
        self.creates = self.merges = 0
        self.fail_after = None
        self.base_outcome = 'ready'

    def live_base_sha(self):
        return self.test.git('rev-parse', 'main', cwd=self.test.remote)

    def find_pr(self, branch, number=None):
        return copy.deepcopy(self.prs.get(branch))

    def ensure_pr(self, item, head, base, title, body):
        self.creates += 1
        self.prs[item['branch']] = dict(number=len(self.prs)+1, state='open', merged=False,
            head_sha=head, head_ref=item['branch'], base_ref='main', head_repo='local',
            merge_commit_sha=None)
        if self.fail_after == 'publish':
            raise QueueError('lost create response')
        return self.find_pr(item['branch'])

    def inspect_ci_and_gates(self, item, number, head, base):
        return {'outcome': 'ready'}

    def merge_pr(self, item, number, head, base, title, signoff):
        self.merges += 1
        test = self.test
        test.git('switch', '-q', 'main')
        test.git('merge', '--squash', '-q', head)
        test.git('commit', '-s', '-qm', title)
        test.git('push', '-q', 'origin', 'main')
        sha = self.live_base_sha()
        self.prs[item['branch']].update(merged=True, merge_commit_sha=sha)
        if self.fail_after == 'merge':
            raise QueueError('lost merge response')
        return {'merged': True, 'merge_commit_sha': sha}

    def inspect_post_merge_base(self, sha):
        return {'outcome': self.base_outcome, 'blocker': {'kind': 'ci-failure', 'message': 'base failed'}}


class EngineTests(ContextTests):
    def engine(self, ctx=None):
        return mq_engine.QueueEngine(ctx or self.context(), self.forge)

    def setUp(self):
        super().setUp()
        self.forge = FakeForge(self)

    def enqueue(self):
        self.feature()
        ctx = self.context()
        ctx.enqueue({'branch': 'feat/one', 'title': 'feat: one'})
        return ctx

    def advance(self, target, limit=12):
        for _ in range(limit):
            result = self.engine().step()
            row = self.context().status()['items'][0]
            if row['state'] == target:
                return row
        self.fail(f'did not reach {target}: {result}')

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
