from pathlib import Path
import subprocess
import tempfile
import unittest

import mq_store


class QueueStoreTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.repo = self.root / "repo"
        self.repo.mkdir()
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.email", "test@example.invalid")
        self.git("config", "user.name", "Skill Test")
        (self.repo / "README.md").write_text("init\n", encoding="utf-8")
        self.git("add", "README.md")
        self.git("commit", "-qm", "chore: initial")

    def git(self, *args, cwd=None):
        return subprocess.check_output(["git", "-C", str(cwd or self.repo), *args], text=True).strip()

    def test_worktrees_share_common_state_dir(self):
        wt = self.root / "wt-agent"
        self.git("worktree", "add", "-q", "-b", "feat/agent-a", str(wt), "main")
        dir_main = mq_store.resolve_state_dir(self.repo, "main")
        dir_wt = mq_store.resolve_state_dir(wt, "main")
        self.assertEqual(dir_main, dir_wt)

        cfg = mq_store.load_config(self.repo)
        store_a, store_b = mq_store.QueueStore(dir_main), mq_store.QueueStore(dir_wt)
        rec1 = store_a.enqueue_one({"branch": "feat/agent-a", "title": "feat: add a"}, cfg)
        rec2 = store_b.enqueue_one({"branch": "feat/agent-b", "title": "feat: add b"}, cfg)
        self.assertEqual([rec1["id"], rec2["id"]], ["mq-0001", "mq-0002"])
        self.assertEqual(len(store_a.load_ledger()["items"]), 2)

    def test_runner_lock_blocks_second_runner(self):
        store = mq_store.QueueStore(mq_store.resolve_state_dir(self.repo, "main"))
        self.assertFalse(store.is_runner_active())
        with store.runner_lock():
            self.assertTrue(store.is_runner_active())
            with self.assertRaises(mq_store.RunnerActiveError):
                with store.runner_lock():
                    pass
        self.assertFalse(store.is_runner_active())

    def test_manifest_validates_all_rows_atomically(self):
        cfg = mq_store.load_config(self.repo)
        store = mq_store.QueueStore(mq_store.resolve_state_dir(self.repo, "main"))
        bad = [{"branch": "feat/s1"}, {"branch": "feat/s2", "sync_mode": "bridge"}]
        with self.assertRaisesRegex(mq_store.QueueError, "bridge"):
            store.enqueue_manifest(bad, cfg)
        self.assertEqual(store.load_ledger()["items"], [])

        good = store.enqueue_manifest([{"branch": "feat/s1"}, {"branch": "feat/s2"}], cfg)
        self.assertEqual([good[0]["depends_on"], good[1]["depends_on"]], [None, "mq-0001"])
        store.save_checkpoint("mq-0001", {"phase": "pushed"})
        self.assertEqual(store.load_checkpoint("mq-0001"), {"phase": "pushed"})
        store.clear_checkpoint("mq-0001")
        self.assertIsNone(store.load_checkpoint("mq-0001"))

    def test_strict_serial_vs_quarantine_independent_selection(self):
        cfg = mq_store.load_config(self.repo)
        store = mq_store.QueueStore(mq_store.resolve_state_dir(self.repo, "main"))
        store.enqueue_manifest({"chain": False, "items": [
            {"branch": "feat/one"},
            {"branch": "feat/two", "depends_on": "mq-0001"},
            {"branch": "feat/three"},
        ]}, cfg)
        ledger = store.load_ledger()
        ledger["items"][0]["state"] = "blocked"
        item, blocker = mq_store.next_actionable_item(ledger, "strict-serial")
        self.assertIsNone(item)
        self.assertEqual(blocker["id"], "mq-0001")

        item_q, blocker_q = mq_store.next_actionable_item(ledger, "quarantine-independent")
        self.assertEqual(item_q["id"], "mq-0003")
        self.assertIsNone(blocker_q)


if __name__ == "__main__":
    unittest.main()
