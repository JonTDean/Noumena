from pathlib import Path
import re
from unittest import TestCase

ROOT = Path(__file__).resolve().parents[2]
LOCAL = ROOT / ".woodpecker"
HOSTED = ROOT / ".github/workflows"


class WorkflowTests(TestCase):
    def test_main_fetch_settings_do_not_override_event_checkout(self):
        for name in ("ci.yaml", "branch-dco.yaml"):
            with self.subTest(workflow=name):
                clones = (LOCAL / name).read_text().split("\nclone:\n")[1].split("\nsteps:\n")[0]
                fetch_main, event_checkout = clones.split("  - name: clone\n")
                self.assertIn("      ref: refs/heads/main\n", fetch_main)
                self.assertNotRegex(fetch_main, r"(?m)^    settings: &")
                self.assertNotRegex(event_checkout, r"(?m)^      (?:ref|<<):")
                for steps in (fetch_main, event_checkout):
                    self.assertIn("      depth: 0\n", steps)
                    self.assertIn("      partial: false\n", steps)


    def test_pr_and_feature_dco_have_distinct_statuses(self):
        pr = (LOCAL / "dco.yaml").read_text()
        branch = (LOCAL / "branch-dco.yaml").read_text()
        self.assertIn("event: pull_request", pr)
        self.assertNotIn("event: push", pr)
        self.assertIn("fetch-target-branch: true", pr)
        self.assertIn("from_secret: gitea_bot_login", pr)
        self.assertIn("event: push", branch)
        self.assertNotIn("event: pull_request", branch)
        self.assertNotIn("from_secret", branch)
        self.assertNotIn("serviceAccountName", pr + branch)
