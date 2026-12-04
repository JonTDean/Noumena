import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

import mq_config


class QueueConfigTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.repo = self.root / "repo"
        self.repo.mkdir()
        subprocess.check_call(["git", "-C", str(self.repo), "init", "-q", "-b", "main"])
        subprocess.check_call(["git", "-C", str(self.repo), "config", "user.email", "test@example.invalid"])
        subprocess.check_call(["git", "-C", str(self.repo), "config", "user.name", "Skill Test"])
        (self.repo / "README.md").write_text("init\n", encoding="utf-8")
        subprocess.check_call(["git", "-C", str(self.repo), "add", "README.md"])
        subprocess.check_call(["git", "-C", str(self.repo), "commit", "-qm", "chore: initial"])

    def test_inline_secrets_and_invalid_titles_are_rejected(self):
        agents = self.repo / ".agents"
        agents.mkdir()
        (agents / "git-workflow-queue.json").write_text(
            json.dumps({"gitea": {"token": "super-secret"}}), encoding="utf-8"
        )
        with self.assertRaisesRegex(mq_config.QueueError, "inline secret"):
            mq_config.load_config(self.repo)

        (agents / "git-workflow-queue.json").write_text(
            json.dumps({"conventional_title_pattern": r"^(feat|fix): [a-z].+$", "max_title_length": 40}),
            encoding="utf-8",
        )
        cfg = mq_config.load_config(self.repo)
        with self.assertRaisesRegex(mq_config.QueueError, "pattern"):
            mq_config.validate_item_spec({"branch": "feat/bad", "title": "Bad title"}, cfg, set())
        with self.assertRaisesRegex(mq_config.QueueError, "exceeds 40"):
            mq_config.validate_item_spec({"branch": "feat/long", "title": "feat: " + "x" * 40}, cfg, set())
        with self.assertRaisesRegex(mq_config.QueueError, "bridge"):
            mq_config.validate_item_spec({"branch": "feat/br", "sync_mode": "bridge"}, cfg, set())

    def test_read_secret_and_url_redaction(self):
        self.assertIn("***@", mq_config.make_blocker("auth", "https://user:pw@host/repo")["message"])
        secret_file = self.root / "token.txt"
        secret_file.write_text("tok_12345\n", encoding="utf-8")
        old_env = os.environ.copy()
        try:
            os.environ["TEST_MQ_TOKEN_FILE"] = str(secret_file)
            os.environ.pop("TEST_MQ_TOKEN", None)
            self.assertEqual(mq_config.read_secret("TEST_MQ_TOKEN"), "tok_12345")
            os.environ["TEST_MQ_TOKEN"] = "conflict"
            with self.assertRaisesRegex(mq_config.QueueError, "only one"):
                mq_config.read_secret("TEST_MQ_TOKEN")
        finally:
            os.environ.clear()
            os.environ.update(old_env)

    def test_ref_syntax_rejects_git_invalid_names(self):
        cfg = mq_config.DEFAULT_CONFIG
        for branch in ('feat/.hidden', 'feat/end.', 'feat/name.lock', 'feat//nested'):
            with self.subTest(branch=branch), self.assertRaises(mq_config.QueueError):
                mq_config.validate_item_spec({'branch': branch}, cfg, set())


if __name__ == "__main__":
    unittest.main()


class DeliveryProfileTests(unittest.TestCase):
    def test_gitea_empty_gate_profiles_are_rejected(self):
        import copy
        good = copy.deepcopy(mq_config.DEFAULT_CONFIG)
        good.update(provider='gitea')
        good['gitea'].update(host='git.invalid', repo='owner/repo', required_contexts=['ci', 'dco'])
        good['woodpecker'].update(url='https://ci.invalid', repo_id=1, post_merge_base_steps=['ci'])
        for section, field, invalid in [('gitea', 'required_contexts', []),
                                        ('woodpecker', 'post_merge_base_steps', []),
                                        ('woodpecker', 'repo_id', None),
                                        ('woodpecker', 'url', '')]:
            cfg = copy.deepcopy(good)
            cfg[section][field] = invalid
            with self.subTest(field=field), self.assertRaises(mq_config.QueueError):
                mq_config.validate_delivery_profile(cfg)
        mq_config.validate_delivery_profile(good)
