from pathlib import Path
import re
from unittest import TestCase

ROOT = Path(__file__).resolve().parents[2]
LOCAL = ROOT / ".woodpecker"
HOSTED = ROOT / ".github/workflows"
CLONE_IMAGE = ("registry.internal.obaven.org/noumena/clone@"
               "sha256:16aab76eb98ac359839e004acbe9b33eb17862512e110fc6e0edef16d608693b")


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

    def test_clone_secret_is_confined_to_approved_plugin_steps(self):
        for path in LOCAL.glob("*.yaml"):
            with self.subTest(workflow=path.name):
                clones, ordinary = path.read_text().split("\nclone:\n", 1)[1].split("\nsteps:\n", 1)
                steps = re.split(r"(?m)^  - name: ", clones)[1:]
                self.assertTrue(steps)
                self.assertNotIn("gitea_clone_token", ordinary)
                for step in steps:
                    self.assertEqual(re.findall(r"(?m)^ +image: (.+)$", step), [CLONE_IMAGE])
                    self.assertEqual(step.count("from_secret:"), 1)
                    self.assertIn("      clone_token: {from_secret: gitea_clone_token}\n", step)
                    self.assertNotRegex(step, r"(?m)^    (?:commands|entrypoint|environment):")

    def test_local_images_and_release_tokens_stay_in_their_event_scopes(self):
        for path in LOCAL.glob("*.yaml"):
            text = path.read_text()
            self.assertIn('noumena-local: "true"', text, path.name)
            images = re.findall(r"^    image: (.+)$", text, re.MULTILINE)
            self.assertTrue(images, path.name)
            for image in images:
                self.assertRegex(image, r"@sha256:[0-9a-f]{64}$", path.name)
        ci = (LOCAL / "ci.yaml").read_text()
        trigger, steps = ci.split("\nsteps:\n", 1)
        checks, image = steps.split("  - name: main-image\n")
        self.assertIn("event: [push, pull_request, manual]", trigger)
        self.assertIn("name: ci", checks)
        self.assertNotIn("serviceAccountName", checks)
        self.assertNotIn("from_secret", checks)
        self.assertIn("event: push\n        branch: main\n        ref: refs/heads/main", image)
        release = (LOCAL / "release.yaml").read_text()
        self.assertIn("event: tag\n    ref: refs/tags/v*", release)
        builds, publication = release.split("  - name: image\n")
        image, publisher = publication.split("  - name: gitea-release\n")
        self.assertNotIn("from_secret", builds.split("\nsteps:\n", 1)[1])
        self.assertIn("from_secret: gitea_release_token", image)
        self.assertIn("from_secret: gitea_release_token", publisher)

    def test_pr_and_feature_dco_have_distinct_statuses(self):
        pr = (LOCAL / "dco.yaml").read_text()
        branch = (LOCAL / "branch-dco.yaml").read_text()
        self.assertIn("event: pull_request", pr)
        self.assertNotIn("event: push", pr)
        self.assertIn("fetch-target-branch: true", pr)
        self.assertEqual(re.findall(r"(?m)^ +from_secret: ([a-z0-9_]+)$", pr.split("\nsteps:\n", 1)[1]),
                         ["gitea_bot_login", "gitea_bot_email"])
        self.assertIn("event: push", branch)
        self.assertNotIn("event: pull_request", branch)
        self.assertNotIn("from_secret", branch.split("\nsteps:\n", 1)[1])
        self.assertNotIn("serviceAccountName", pr + branch)

    def test_hosted_workflows_use_the_dispatch_ref(self):
        for path in HOSTED.glob("*.yml"):
            text = path.read_text()
            triggers = text.split("\non:\n", 1)[1].split("\npermissions:", 1)[0]
            self.assertEqual(re.findall(r"^  (\w+):", triggers, re.MULTILINE), ["workflow_dispatch"],
                             path.name)
            count = text.count("uses: actions/checkout@")
            self.assertGreater(count, 0)
            self.assertEqual(text.count("ref: ${{ github.ref }}"), count)
            self.assertEqual(text.count("persist-credentials: false"), count)
        release = (HOSTED / "release.yml").read_text()
        self.assertIn('test "$GITHUB_REF_TYPE" = tag', release)
        self.assertIn('platform: "linux-x86_64", os: "ubuntu-22.04"', release)
        self.assertIn('platform: "linux-aarch64-server", os: "ubuntu-22.04"', release)
        self.assertEqual(release.count("NOUMENA_RELEASE_TAG_OBJECT: ${{ needs.gate.outputs.tag_object }}"), 2)
        self.assertIn("group: release-${{ needs.gate.outputs.tag_key }}", release)
        self.assertNotIn("cancel-in-progress: true", release)
