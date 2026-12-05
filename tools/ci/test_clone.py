"""Fast checks for rejecting unsafe clone inputs before invoking Git."""
import os
from pathlib import Path
import subprocess
import unittest

ENTRYPOINT = Path(__file__).with_name("clone-entrypoint.sh")
URL = "https://git.obaven.org/jdean/Noumena.git"
TOKEN = "fixture-only-clone-token"


class CloneEntrypointTests(unittest.TestCase):
    def invoke(self, **overrides):
        env = {"PATH": os.defpath, "CI_REPO_CLONE_URL": URL,
               "CI_PIPELINE_EVENT": "push", "PLUGIN_CLONE_TOKEN": TOKEN}
        result = subprocess.run(
            ["sh", "-x", ENTRYPOINT], env=env | overrides,
            capture_output=True, text=True, timeout=5,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertNotIn(TOKEN, result.stdout + result.stderr)
        return result.stderr

    def test_rejects_missing_or_netrc_unsafe_token(self):
        for token in ("", "one two", "one\ntwo"):
            with self.subTest(token=token):
                self.assertIn("clone token", self.invoke(PLUGIN_CLONE_TOKEN=token))

    def test_rejects_unapproved_checkout(self):
        for url in (URL.replace("https", "http"), URL.replace("Noumena", "another"), URL + "?query",
                    URL.replace("git.obaven.org", "git.obaven.org.example.test")):
            with self.subTest(url=url):
                self.assertIn("expected Noumena HTTPS clone URL", self.invoke(CI_REPO_CLONE_URL=url))

    def test_rejects_unexpected_plugin_settings(self):
        for key in ("PLUGIN_REMOTE", "PLUGIN_BRANCH", "PLUGIN_SHA", "PLUGIN_SUBMODULE_OVERRIDE"):
            with self.subTest(key=key):
                self.assertIn("unexpected clone setting", self.invoke(**{key: TOKEN}))

    def test_rejects_secret_mapped_to_an_allowed_setting(self):
        for key in ("PLUGIN_REF", "PLUGIN_DEPTH", "PLUGIN_PARTIAL",
                    "PLUGIN_FETCH_TARGET_BRANCH", "PLUGIN_TAGS"):
            with self.subTest(key=key):
                self.assertIn("invalid clone setting", self.invoke(**{key: TOKEN}))

    def test_rejects_a_shared_home(self):
        self.assertIn("clone home must be /tmp", self.invoke(PLUGIN_HOME="/woodpecker/src"))
