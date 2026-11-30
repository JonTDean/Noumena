from io import BytesIO
import json
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
from unittest import TestCase
from unittest.mock import Mock, patch

import kube
from release import ARM, X86
import runtime
from storage import REGISTRY

SHA = "a" * 40
DIGEST = "sha256:" + "b" * 64


class WorkloadJobsTests(TestCase):
    def run_from_configmap(self, cluster, *args):
        config = {
            "NOUMENA_CI_NAMESPACE": "noumena-ci-jobs",
            "NOUMENA_REGISTRY": REGISTRY,
            "NOUMENA_CI_IMAGE": f"{REGISTRY}/noumena/ci@{DIGEST}",
            "NOUMENA_RELEASE_IMAGE": f"{REGISTRY}/noumena/release@{DIGEST}",
            "NOUMENA_KANIKO_IMAGE": f"ghcr.io/osscontainertools/kaniko@{DIGEST}",
            "CARGO_BUILD_JOBS": "1",
        }
        command = ["python3", "-B", "tools/ci/kube.py", *args]

        def execvpe(executable, argv, env):
            self.assertEqual((executable, argv), (command[0], command))
            with (patch.dict(os.environ, env, clear=True),
                  patch.object(sys, "argv", argv[2:]),
                  patch("kube.Cluster", return_value=cluster),
                  patch("kube.source", return_value=SHA),
                  patch("kube.signal.signal")):
                kube.main()

        with (patch.dict(os.environ, {"NOUMENA_CI_RUN_ID": "42-1", "CARGO_BUILD_JOBS": "9"}, clear=True),
              patch.object(sys, "argv", ["tools/ci/runtime.py", "--", *command]),
              patch("runtime.subprocess.check_output", return_value=json.dumps({"data": config}).encode()),
              patch("runtime.os.execvpe", side_effect=execvpe)):
            runtime.main()

    def test_native_and_cross_release_cargo_receive_the_runtime_limit(self):
        def execute(_pod, program, *args, stdout):
            if program == "tar":
                with tarfile.open(fileobj=stdout, mode="w") as archive:
                    for name in args[4:]:
                        content = b"fixture binary"
                        member = tarfile.TarInfo(name)
                        member.size = len(content)
                        archive.addfile(member, BytesIO(content))

        for target, tool, cargo_target in ((X86, "build", X86), (ARM, "zigbuild", ARM + ".2.28")):
            with (self.subTest(target=target), tempfile.TemporaryDirectory() as output,
                  patch("release.workspace", return_value="builder")):
                cluster = Mock()
                cluster.execute.side_effect = execute
                self.run_from_configmap(cluster, "release-build", "--target", target, "--out", output)
                call = cluster.execute.call_args_list[0].args
                self.assertEqual(call[:4], ("builder", "cargo", tool, "--release"))
                self.assertEqual(call[call.index("--target") + 1], cargo_target)
                self.assertIn("--jobs", call)
                self.assertEqual(call[call.index("--jobs") + 1], "1")
                self.assertTrue((Path(output) / "noumena-server").is_file())

    def test_kaniko_builds_receive_the_runtime_limit_for_both_architectures(self):
        ci_tag = f"ci-{SHA}"
        promoted = False

        def execute(_pod, program, *args, **_kwargs):
            nonlocal promoted
            if program == "crane" and args[0] == "digest":
                if args[-1].endswith(f":{ci_tag}") and not promoted:
                    raise subprocess.CalledProcessError(1, "crane", stderr=b"MANIFEST_UNKNOWN")
                return DIGEST.encode()
            if program == "crane" and args[0] == "tag":
                promoted = True

        cluster = Mock()
        cluster.execute.side_effect = execute
        index = {"linux/amd64": DIGEST, "linux/arm64": DIGEST}
        with (patch("image.workspace", side_effect=lambda _cluster, role, *_args, **_kw: role),
              patch("image.check_platform"), patch("image.verify_index", return_value=index),
              patch("image.verify", return_value={}), patch("image.record_image")):
            self.run_from_configmap(cluster, "image", "--tag", ci_tag, "--platforms", "linux/amd64,linux/arm64")
        calls = [call.args for call in cluster.execute.call_args_list if call.args[1] == "/kaniko/executor"]
        self.assertEqual([call[0] for call in calls], ["build-amd64", "build-arm64"])
        for call in calls:
            self.assertIn("--build-arg=CARGO_BUILD_JOBS=1", call)

    def test_server_dockerfile_declares_optional_jobs_in_both_compiling_stages(self):
        dockerfile = Path(__file__).resolve().parents[2] / "deploy/docker/Dockerfile.server"
        chef = dockerfile.read_text().split(" AS chef\n", 1)[1].split("\nFROM ", 1)[0]
        builder = dockerfile.read_text().split(" AS builder\n", 1)[1].split("\nFROM ", 1)[0]
        for stage in (chef, builder):
            self.assertIn("ARG CARGO_BUILD_JOBS\n", stage)
