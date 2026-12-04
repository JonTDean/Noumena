from pathlib import Path
import subprocess
import tempfile
import unittest

import mq_git
import mq_store


class QueueGitTests(unittest.TestCase):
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

    def test_rebase_works_even_when_branch_checked_out_in_agent_worktree(self):
        agent_wt = self.root / "agent-wt"
        self.git("worktree", "add", "-q", "-b", "feat/agent", str(agent_wt), "main")
        (agent_wt / "agent.txt").write_text("agent\n", encoding="utf-8")
        self.git("add", "agent.txt", cwd=agent_wt)
        self.git("commit", "-s", "-qm", "feat: agent slice", cwd=agent_wt)
        self.git("push", "-q", "origin", "HEAD:refs/heads/feat/agent", cwd=agent_wt)
        prior_remote = self.git("rev-parse", "HEAD", cwd=agent_wt)

        (self.repo / "main2.txt").write_text("main advance\n", encoding="utf-8")
        self.git("add", "main2.txt")
        self.git("commit", "-s", "-qm", "feat: advance main")
        self.git("push", "-q", "origin", "main")
        base_sha = mq_git.fetch_base(self.qwt, "origin", "main")

        cfg = mq_store.load_config(self.repo, overrides={"require_signoff": True})
        item = {"id": "mq-0001", "branch": "feat/agent", "sync_mode": "rebase",
                "mechanical_paths": [], "accepted_binaries": {}, "size_exception": None}
        head, blocker = mq_git.sync_in_worktree(self.qwt, item, base_sha, cfg)
        self.assertIsNone(blocker)
        self.assertTrue(mq_git.is_ancestor(self.qwt, base_sha, head))

        sizing, gate_blocker = mq_git.verify_local_gates(self.qwt, item, base_sha, head, cfg)
        self.assertIsNone(gate_blocker)
        self.assertEqual(sizing["review"]["files"], 1)

        push_blocker = mq_git.push_synced_head(self.qwt, "origin", "feat/agent", head, prior_remote, True)
        self.assertIsNone(push_blocker)
        self.assertEqual(mq_git.remote_branch_head(self.qwt, "origin", "feat/agent"), head)

    def test_stacked_rebase_onto_and_bridge_after_squash_merge(self):
        self.git("switch", "-qc", "feat/slice-1", "main")
        (self.repo / "s1.txt").write_text("one\n", encoding="utf-8")
        self.git("add", "s1.txt")
        self.git("commit", "-s", "-qm", "feat: slice 1 part a")
        (self.repo / "s1.txt").write_text("one\ntwo\n", encoding="utf-8")
        self.git("add", "s1.txt")
        self.git("commit", "-s", "-qm", "feat: slice 1 part b")
        s1_tip = self.git("rev-parse", "HEAD")

        self.git("switch", "-qc", "feat/slice-2", "feat/slice-1")
        (self.repo / "s2.txt").write_text("slice2\n", encoding="utf-8")
        self.git("add", "s2.txt")
        self.git("commit", "-s", "-qm", "feat: slice 2")
        s2_tree = self.git("rev-parse", "HEAD^{tree}")

        # Simulate squash merge of slice 1 onto main (different SHA, identical tree).
        self.git("switch", "-q", "main")
        self.git("merge", "--squash", "-q", "feat/slice-1")
        self.git("commit", "-s", "-qm", "feat: slice 1 (#1)")
        self.git("push", "-q", "origin", "main")
        base_sha = mq_git.fetch_base(self.qwt, "origin", "main")
        cfg = mq_store.load_config(self.repo, overrides={"require_signoff": True})

        reb_item = {"id": "mq-0002", "branch": "feat/slice-2", "sync_mode": "rebase",
                    "predecessor_tip": s1_tip, "mechanical_paths": [], "accepted_binaries": {}}
        reb_head, reb_err = mq_git.sync_in_worktree(self.qwt, reb_item, base_sha, cfg)
        self.assertIsNone(reb_err)
        self.assertEqual(mq_git.resolve_tree(self.qwt, reb_head), s2_tree)

        br_item = {"id": "mq-0003", "branch": "feat/slice-2", "sync_mode": "bridge",
                   "predecessor_tip": s1_tip, "expected_tree": s2_tree,
                   "mechanical_paths": [], "accepted_binaries": {}}
        br_head, br_err = mq_git.sync_in_worktree(self.qwt, br_item, base_sha, cfg)
        self.assertIsNone(br_err)
        self.assertEqual(mq_git.resolve_tree(self.qwt, br_head), s2_tree)

    def test_conflict_aborts_cleanly_and_missing_dco_blocks(self):
        self.git("switch", "-qc", "feat/conflict", "main")
        (self.repo / "base.txt").write_text("feature side\n", encoding="utf-8")
        self.git("add", "base.txt")
        self.git("commit", "-qm", "feat: unsigned conflict")  # also missing -s

        self.git("switch", "-q", "main")
        (self.repo / "base.txt").write_text("main side\n", encoding="utf-8")
        self.git("add", "base.txt")
        self.git("commit", "-s", "-qm", "feat: main edit")
        self.git("push", "-q", "origin", "main")
        base_sha = mq_git.fetch_base(self.qwt, "origin", "main")
        cfg = mq_store.load_config(self.repo, overrides={"require_signoff": True})

        item = {"id": "mq-0004", "branch": "feat/conflict", "sync_mode": "rebase",
                "mechanical_paths": [], "accepted_binaries": {}}
        head, blocker = mq_git.sync_in_worktree(self.qwt, item, base_sha, cfg)
        self.assertIsNone(head)
        self.assertEqual(blocker["kind"], "conflict")
        self.assertIn("base.txt", blocker["files"])
        self.assertEqual(mq_git.in_progress_git_ops(self.qwt), [])
        self.assertEqual(self.git("status", "--porcelain", cwd=self.qwt), "")

        # Unsigned commit on clean branch is caught by DCO gate.
        self.git("switch", "-qc", "feat/unsigned", "main")
        (self.repo / "u.txt").write_text("unsigned\n", encoding="utf-8")
        self.git("add", "u.txt")
        self.git("commit", "-qm", "feat: missing signoff")
        u_head = self.git("rev-parse", "HEAD")
        _, dco_blocker = mq_git.verify_local_gates(self.qwt, item, base_sha, u_head, cfg)
        self.assertEqual(dco_blocker["kind"], "dco-missing")


if __name__ == "__main__":
    unittest.main()
