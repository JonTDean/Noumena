from pathlib import Path
import subprocess
import tempfile
from unittest import TestCase
from unittest.mock import patch

from github_export import export_ref, remote_identity

MAIN = "refs/heads/main"
TAG = "refs/tags/v1.2.3"


class ExportTests(TestCase):
    def git(self, *args):
        return subprocess.check_output(["git", *args], cwd=self.repo, text=True).strip()

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        self.repo = root / "source"
        self.repo.mkdir()
        self.git("init", "--quiet", "--initial-branch=main")
        self.git("config", "user.name", "CI Test")
        self.git("config", "user.email", "test@example.invalid")
        self.git("config", "commit.gpgsign", "false")
        self.git("config", "tag.gpgsign", "false")
        self.git("commit", "--quiet", "--allow-empty", "-m", "base")
        self.base = self.git("rev-parse", "HEAD")
        for name in ("gh", "gitea"):
            remote = root / name
            self.git("init", "--bare", "--quiet", str(remote))
            self.git("remote", "add", name, str(remote))
            self.git("push", "--quiet", name, f"HEAD:{MAIN}")
        remotes = patch("github_export.check_remotes")
        self.addCleanup(remotes.stop)
        remotes.start()
        cwd = self.repo
        git_run = subprocess.run

        def in_repo(args, **kwargs):
            kwargs.setdefault("cwd", cwd)
            return git_run(args, **kwargs)

        commands = patch("github_export.subprocess.run", side_effect=in_repo)
        self.addCleanup(commands.stop)
        commands.start()

    def remote_oid(self, remote, ref):
        return self.git("ls-remote", "--refs", remote, ref).split("\t")[0]

    def make_commit(self, message):
        self.git("commit", "--quiet", "--allow-empty", "-m", message)
        return self.git("rev-parse", "HEAD")

    def test_default_dry_run_then_explicit_exact_fast_forward(self):
        oid = self.make_commit("canonical")
        self.git("push", "--quiet", "gitea", f"HEAD:{MAIN}")
        self.git("tag", "--annotate", "v1.2.3", "-m", "tag")
        self.git("config", "push.followTags", "true")
        self.assertIn("dry run", export_ref(MAIN))
        self.assertEqual(self.remote_oid("gh", MAIN), self.base)
        self.assertIn("exported", export_ref(MAIN, apply=True))
        self.assertEqual(self.remote_oid("gh", MAIN), oid)
        self.assertEqual(self.remote_oid("gh", TAG), "")

    def test_diverged_branch_and_noncanonical_source_are_rejected(self):
        divergent = self.make_commit("GitHub only")
        self.git("push", "--quiet", "gh", f"HEAD:{MAIN}")
        self.git("switch", "--quiet", "--detach", self.base)
        canonical = self.make_commit("Gitea only")
        self.git("branch", "--force", "main", canonical)
        with self.assertRaisesRegex(ValueError, "canonical"):
            export_ref(MAIN, apply=True)
        self.git("push", "--quiet", "gitea", f"HEAD:{MAIN}")
        with self.assertRaisesRegex(ValueError, "fast-forward"):
            export_ref(MAIN, apply=True)
        self.assertEqual(self.remote_oid("gh", MAIN), divergent)

    def test_annotated_tag_is_exported_as_an_object_and_conflicts_on_same_commit(self):
        self.git("tag", "--annotate", "v1.2.3", "-m", "canonical")
        object_id = self.git("rev-parse", TAG)
        self.git("push", "--quiet", "gitea", TAG)
        self.assertNotEqual(object_id, self.base)
        result = export_ref(TAG, apply=True)
        self.assertIn(object_id, result)
        self.assertIn(self.base, result)
        self.assertEqual(self.remote_oid("gh", TAG), object_id)
        self.git("tag", "--force", "--annotate", "v1.2.3", "-m", "different")
        self.git("push", "--quiet", "--force", "gitea", TAG)
        with self.assertRaisesRegex(ValueError, "tag differs"):
            export_ref(TAG, apply=True)

    def test_requires_an_explicit_branch_or_tag_ref(self):
        for ref in ("HEAD", "main", "refs/heads/*", ":refs/heads/main", "refs/tags/v1.2.3^{}"):
            with self.subTest(ref=ref), self.assertRaises(ValueError):
                export_ref(ref)


class RemoteIdentityTests(TestCase):
    def test_supported_canonical_git_urls(self):
        for url in ["git@github.com:JonTDean/Noumena.git", "ssh://git@github.com/JonTDean/Noumena",
                    "https://github.com/JonTDean/Noumena.git"]:
            self.assertEqual(remote_identity(url), ("github.com", "jontdean/noumena"))

    def test_unexpected_protocol_or_credentials_are_rejected(self):
        for url in ["file:///tmp/repo", "https://token@github.com/x/y", "ext::command",
                    "https://github.com/x/y?query=sensitive"]:
            with self.subTest(url=url), self.assertRaises(ValueError):
                remote_identity(url)
