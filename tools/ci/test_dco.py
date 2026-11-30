import os
from pathlib import Path
import subprocess
import tempfile
from unittest import TestCase
from unittest.mock import Mock

from gitea_pr import author

CHECK = Path(__file__).resolve().parents[1] / "dco-check.sh"
BOT_EMAIL = "renovate@git.obaven.org"
BOT_LOGIN = "renovate"
OID = "a" * 40


class DcoTests(TestCase):
    def git(self, *args):
        return subprocess.check_output(["git", *args], cwd=self.repo, text=True).strip()

    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.repo = temp.name
        self.git("init", "--quiet")
        self.git("config", "user.name", "CI Test")
        self.git("config", "user.email", "test@example.invalid")
        self.git("config", "commit.gpgsign", "false")
        self.git("commit", "--quiet", "--allow-empty", "-m", "base")

    def check(self, *, email=BOT_EMAIL, signed=False, head="HEAD", **env):
        args = ["commit", "--quiet", "--allow-empty", "--author", f"Author <{email}>",
                "-m", "a change"]
        if signed:
            args.append("--signoff")
        base = self.git("rev-parse", "HEAD")
        self.git(*args)
        config = dict(os.environ, PR_AUTHOR="", PR_FORGE="", GITEA_BOT_EMAIL=BOT_EMAIL,
                      GITEA_BOT_LOGIN=BOT_LOGIN)
        config.update(env)
        return subprocess.run([CHECK, base, head], cwd=self.repo, env=config,
                              capture_output=True, text=True)

    def test_only_verified_gitea_bot_commits_in_its_own_pr_are_exempt(self):
        self.assertEqual(self.check(PR_FORGE="gitea", PR_AUTHOR=BOT_LOGIN).returncode, 0)
        for env in [{}, {"PR_FORGE": "unknown", "PR_AUTHOR": BOT_LOGIN},
                    {"PR_FORGE": "gitea", "PR_AUTHOR": "person"},
                    {"PR_FORGE": "gitea", "PR_AUTHOR": BOT_LOGIN, "GITEA_BOT_EMAIL": ""}]:
            with self.subTest(env=env):
                self.assertNotEqual(self.check(**env).returncode, 0)
        self.assertNotEqual(self.check(email="different@example.invalid",
                                       PR_FORGE="gitea", PR_AUTHOR=BOT_LOGIN).returncode, 0)

    def test_signed_human_commit_passes_without_author_lookup(self):
        self.assertEqual(self.check(signed=True).returncode, 0)

    def test_unknown_commits_fail_closed(self):
        self.assertNotEqual(self.check(head="unknown").returncode, 0)

    def test_github_renovate_exception_is_preserved(self):
        self.assertEqual(self.check(PR_FORGE="github", PR_AUTHOR="renovate[bot]",
                                    email="29139614+renovate[bot]@users.noreply.github.com").returncode, 0)


class PullAuthorTests(TestCase):
    def test_api_author_is_bound_to_requested_pr_and_head(self):
        api = Mock()
        data = {
            "number": 42, "user": {"login": BOT_LOGIN},
            "head": {"sha": OID}, "base": {"repo": {"full_name": "jdean/Noumena"}},
        }
        api.api.return_value = data
        self.assertEqual(author(api, 42, OID), BOT_LOGIN)
        api.api.assert_called_once_with("GET", "/pulls/42")
        for change in [{"number": 21}, {"head": {"sha": "b" * 40}}, {"user": {"login": ""}},
                       {"base": {"repo": {"full_name": "other/Noumena"}}}]:
            with self.subTest(change=change), self.assertRaises(ValueError):
                api.api.return_value = data | change
                author(api, 42, OID)
