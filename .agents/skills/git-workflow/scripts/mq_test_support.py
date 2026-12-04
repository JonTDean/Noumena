"""Shared real-Git fixtures; no inherited test methods or discovery duplicates."""
import copy
from pathlib import Path
import subprocess
import tempfile

import mq_config
import mq_git
from mq_config import QueueError, validate_publication_target

class GitFixture:
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.remote = self.root / "remote.git"
        subprocess.check_call(["git", "init", "--bare", "-q", "-b", "main", str(self.remote)])

        self.repo = self.root / "repo"
        self.repo.mkdir()
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.email", "test@example.invalid")
        self.git("config", "user.name", "Skill Test")
        self.git("remote", "add", "origin", str(self.remote))
        (self.repo / "base.txt").write_text("base\n", encoding="utf-8")
        self.git("add", "base.txt")
        self.git("commit", "-s", "-qm", "chore: initial")
        self.git("push", "-q", "origin", "main")
        self.qwt = self.root / "qwt"
        mq_git.ensure_queue_worktree(self.repo, self.qwt, "main")

    def git(self, *args, cwd=None):
        return subprocess.check_output(["git", "-C", str(cwd or self.repo), *args], text=True).strip()


class ContextFixture(GitFixture):
    def context(self, config=None, repo=None):
        import mq_context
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
        validate_publication_target(item.get('publication_target'), self.find_pr(item['branch']), head)
        self.creates += 1
        pr = self.prs.setdefault(item['branch'], dict(number=len(self.prs)+1, state='open', merged=False,
            head_sha=head, head_ref=item['branch'], base_ref='main', head_repo='local',
            merge_commit_sha=None))
        pr.update(item['publication'])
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



class EngineFixture(ContextFixture):
    def engine(self, ctx=None):
        from mq_engine import QueueEngine
        return QueueEngine(ctx or self.context(), self.forge)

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
