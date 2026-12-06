import json
import os
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory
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


class WorkflowRunIDTests(TestCase):
    def run_workflow(self, action, reruns=0):
        with TemporaryDirectory() as tmp:
            fixture = Path(tmp)
            workspace = fixture / "repo"
            workspace.mkdir()
            env = {
                "PATH": f"{fixture}{os.pathsep}{os.environ['PATH']}",
                "GIT_CONFIG_GLOBAL": str(fixture / "gitconfig"), "GIT_CONFIG_NOSYSTEM": "1",
                "CI_WORKSPACE": str(workspace), "CI_PIPELINE_NUMBER": "158",
                "CI_PIPELINE_RERUNS": str(reruns), "WORKFLOW_TEST_TOOLS": str(ROOT / "tools/ci"),
                "CI_COMMIT_TAG": "v0.0.2-alpha.1", "CI_PIPELINE_EVENT": "tag",
                "CI_COMMIT_REF": "refs/tags/v0.0.2-alpha.1",
            }

            def git(*args):
                return subprocess.check_output(
                    ["git", "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", *args],
                    cwd=workspace, env=env, text=True).strip()

            git("init", "-q")
            (workspace / ".gitignore").write_text("/target/\n")
            git("add", ".gitignore")
            git("commit", "-qm", "fixture")
            git("tag", "-am", "fixture", env["CI_COMMIT_TAG"])
            env["CI_COMMIT_SHA"] = git("rev-parse", env["CI_COMMIT_TAG"])
            (workspace / "target/ci").mkdir(parents=True)

            # Keep the real source check and kube CLI. Replace the runtime lookup,
            # workload runs and archive writing so this fixture needs no cluster.
            python = fixture / "python3"
            python.write_text(f"#!{sys.executable}\n" + '''\
import json, os, runpy, sys
from unittest.mock import patch
sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["WORKFLOW_TEST_TOOLS"])
_, _, script, *args = sys.argv
sys.argv = [script, *args]
if script == "tools/ci/source.py":
    runpy.run_path(os.path.join(sys.path[0], "source.py"), run_name="__main__")
elif script == "tools/ci/runtime.py" and args[:4] == ["--", "python3", "-B", "tools/ci/kube.py"]:
    import kube
    sys.argv = args[3:]
    print(f"Cluster run input: {os.environ['NOUMENA_CI_RUN_ID']}", file=sys.stderr)
    def record(cluster, options, source):
        print(json.dumps({"run": cluster.labels["ci.noumena.org/run"], **vars(options)}))
    with patch.object(kube.release, "run", record), patch.object(kube.image, "run", record):
        kube.main()
elif script == "tools/ci/release_assets.py" and args[0] == "pack":
    print(json.dumps({"archive_platform": args[args.index("--platform") + 1]}))
else:
    raise SystemExit(f"Unexpected Python command: {script}")
''')
            python.chmod(0o700)
            kubectl = fixture / "kubectl"
            kubectl.write_text("#!/bin/sh\nexit 88\n")
            kubectl.chmod(0o700)
            result = subprocess.run(["bash", str(ROOT / "tools/ci/woodpecker.sh"), action],
                                    cwd=workspace, env=env, capture_output=True, text=True, timeout=20)
            self.assertEqual(result.returncode, 0, result.stderr)
            return [json.loads(line) for line in result.stdout.splitlines() if line.startswith("{")]

    def test_release_workload_ids_are_dns_labels_and_keep_archive_platforms(self):
        for reruns in (0, 1):
            with self.subTest(attempt=reruns + 1):
                x86, x86_archive, arm64, arm64_archive = self.run_workflow("release-build", reruns)
                self.assertEqual(x86["run"], f"158-{reruns + 1}-linux-x86-64")
                self.assertEqual(arm64["run"], f"158-{reruns + 1}-linux-aarch64-server")
                self.assertEqual(x86["target"], "x86_64-unknown-linux-gnu")
                self.assertEqual(arm64["target"], "aarch64-unknown-linux-gnu")
                self.assertEqual(x86_archive["archive_platform"], "linux-x86_64")
                self.assertEqual(arm64_archive["archive_platform"], "linux-aarch64-server")

    def test_main_image_keeps_the_existing_id(self):
        image, = self.run_workflow("main-image")
        self.assertEqual(image["run"], "158-1-main-image")

    def test_ci_warms_rust_toolchain_serially_before_moon(self):
        with TemporaryDirectory() as tmp:
            fixture = Path(tmp)
            workspace = fixture / "repo"
            workspace.mkdir()
            order = fixture / "order.log"
            env = {
                "PATH": f"{fixture}{os.pathsep}{os.environ['PATH']}",
                "GIT_CONFIG_GLOBAL": str(fixture / "gitconfig"), "GIT_CONFIG_NOSYSTEM": "1",
                "CI_WORKSPACE": str(workspace), "CI_PIPELINE_NUMBER": "180",
                "CI_PIPELINE_RERUNS": "0", "WORKFLOW_TEST_TOOLS": str(ROOT / "tools/ci"),
                "ORDER_LOG": str(order),
            }

            def git(*args):
                return subprocess.check_output(
                    ["git", "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", *args],
                    cwd=workspace, env=env, text=True).strip()

            git("init", "-q")
            (workspace / ".gitignore").write_text("/target/\n")
            git("add", ".gitignore")
            git("commit", "-qm", "fixture")
            head = git("rev-parse", "HEAD")
            git("update-ref", "refs/remotes/origin/main", head)
            env["CI_COMMIT_SHA"] = head

            python = fixture / "python3"
            python.write_text(f"#!{sys.executable}\n" + '''\
import os, runpy, sys
sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["WORKFLOW_TEST_TOOLS"])
_, _, script, *args = sys.argv
sys.argv = [script, *args]
if script == "tools/ci/source.py":
    runpy.run_path(os.path.join(sys.path[0], "source.py"), run_name="__main__")
else:
    raise SystemExit(f"Unexpected Python command: {script}")
''')
            python.chmod(0o700)
            for name in ("rustc", "moon"):
                stub = fixture / name
                if name == "moon":
                    stub.write_text(
                        '#!/bin/sh\n'
                        'printf "moon %s CARGO_BUILD_JOBS=%s DEV_DEBUG=%s TEST_DEBUG=%s '
                        'MOON_CONCURRENCY=%s NEXTEST_TEST_THREADS=%s CARGO_INCREMENTAL=%s\\n" '
                        '"$*" "$CARGO_BUILD_JOBS" "$CARGO_PROFILE_DEV_DEBUG" "$CARGO_PROFILE_TEST_DEBUG" '
                        '"$MOON_CONCURRENCY" "$NEXTEST_TEST_THREADS" "$CARGO_INCREMENTAL" >> "$ORDER_LOG"\n'
                    )
                else:
                    stub.write_text(f'#!/bin/sh\nprintf "%s %s\\n" "{name}" "$*" >> "$ORDER_LOG"\n')
                stub.chmod(0o700)

            result = subprocess.run(["bash", str(ROOT / "tools/ci/woodpecker.sh"), "ci"],
                                    cwd=workspace, env=env, capture_output=True, text=True, timeout=20)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(
                order.read_text().splitlines(),
                [
                    "rustc --version",
                    "moon run :ci CARGO_BUILD_JOBS=2 DEV_DEBUG=0 TEST_DEBUG=0 "
                    "MOON_CONCURRENCY=1 NEXTEST_TEST_THREADS=2 CARGO_INCREMENTAL=0",
                ],
            )

    def test_ci_falls_back_to_writable_rustup_home_when_image_rustup_is_readonly(self):
        with TemporaryDirectory() as tmp:
            fixture = Path(tmp)
            workspace = fixture / "repo"
            workspace.mkdir()
            home = fixture / "home"
            home.mkdir()
            order = fixture / "order.log"
            env = {
                "PATH": f"{fixture}{os.pathsep}{os.environ['PATH']}",
                "HOME": str(home), "RUSTUP_HOME": "/usr/local/rustup",
                "GIT_CONFIG_GLOBAL": str(fixture / "gitconfig"), "GIT_CONFIG_NOSYSTEM": "1",
                "CI_WORKSPACE": str(workspace), "CI_PIPELINE_NUMBER": "181",
                "CI_PIPELINE_RERUNS": "0", "WORKFLOW_TEST_TOOLS": str(ROOT / "tools/ci"),
                "ORDER_LOG": str(order),
            }

            def git(*args):
                return subprocess.check_output(
                    ["git", "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", *args],
                    cwd=workspace, env=env, text=True).strip()

            git("init", "-q")
            (workspace / ".gitignore").write_text("/target/\n")
            git("add", ".gitignore")
            git("commit", "-qm", "fixture")
            head = git("rev-parse", "HEAD")
            git("update-ref", "refs/remotes/origin/main", head)
            env["CI_COMMIT_SHA"] = head

            python = fixture / "python3"
            python.write_text(f"#!{sys.executable}\n" + '''\
import os, runpy, sys
sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["WORKFLOW_TEST_TOOLS"])
_, _, script, *args = sys.argv
sys.argv = [script, *args]
if script == "tools/ci/source.py":
    runpy.run_path(os.path.join(sys.path[0], "source.py"), run_name="__main__")
else:
    raise SystemExit(f"Unexpected Python command: {script}")
''')
            python.chmod(0o700)
            rustc = fixture / "rustc"
            rustc.write_text(
                '#!/bin/sh\n'
                'printf "rustc %s RUSTUP_HOME=%s\\n" "$*" "$RUSTUP_HOME" >> "$ORDER_LOG"\n'
                'if [ "$RUSTUP_HOME" = "/usr/local/rustup" ]; then exit 1; fi\n'
            )
            rustc.chmod(0o700)
            rustup = fixture / "rustup"
            rustup.write_text(
                '#!/bin/sh\n'
                'printf "rustup %s RUSTUP_HOME=%s\\n" "$*" "$RUSTUP_HOME" >> "$ORDER_LOG"\n'
                'if [ "$1" = "show" ] && [ "$2" = "active-toolchain" ]; then\n'
                '  printf "1.100.1-x86_64-unknown-linux-gnu (overridden by rust-toolchain.toml)\\n"\n'
                'fi\n'
            )
            rustup.chmod(0o700)
            moon = fixture / "moon"
            moon.write_text('#!/bin/sh\nprintf "moon %s RUSTUP_HOME=%s\\n" "$*" "$RUSTUP_HOME" >> "$ORDER_LOG"\n')
            moon.chmod(0o700)

            result = subprocess.run(["bash", str(ROOT / "tools/ci/woodpecker.sh"), "ci"],
                                    cwd=workspace, env=env, capture_output=True, text=True, timeout=20)
            self.assertEqual(result.returncode, 0, result.stderr)
            expected_home = str(home / ".rustup")
            self.assertTrue((home / ".rustup").is_dir())
            self.assertEqual(
                order.read_text().splitlines(),
                [
                    "rustc --version RUSTUP_HOME=/usr/local/rustup",
                    f"rustc --version RUSTUP_HOME={expected_home}",
                    f"rustup show active-toolchain RUSTUP_HOME={expected_home}",
                    f"rustup default 1.100.1-x86_64-unknown-linux-gnu RUSTUP_HOME={expected_home}",
                    f"moon run :ci RUSTUP_HOME={expected_home}",
                ],
            )
