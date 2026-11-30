from contextlib import redirect_stdout
from io import StringIO
import json
import subprocess
import unittest
from unittest.mock import Mock, patch

from cluster import Cluster, FINALIZER
from image import kaniko_args, validate_tag, check_stop, verify
from image_index import publish_index, tag_digest, verify_index

REPO = "registry.example/noumena-server"
DIGEST = "sha256:" + "a" * 64
SHA = "f" * 40


class ImageTests(unittest.TestCase):
    def setUp(self):
        self.cluster = Cluster("build-42")
        self.transport = Mock()
        self.cluster.call = self.transport
        self.meta = {"name": "job", "uid": "123", "resourceVersion": "7",
                     "labels": self.cluster.labels, "finalizers": [FINALIZER]}


    def response(self, state):
        return json.dumps({"metadata": self.meta, "status": {"containerStatuses": [
            {"name": "work", "state": state}]}}).encode()


    def test_parity_failure_skips_stop(self):
        host = b"tick=600 hash=1234567890abcdef\n"
        self.transport.side_effect = [b"", self.response({"running": {}}), b"different\n"]
        with patch("image.subprocess.check_output", return_value=host), redirect_stdout(StringIO()) as out:
            with self.assertRaisesRegex(RuntimeError, "parity failed"):
                verify(self.cluster, "registry.example/server", "a" * 40)
        self.assertRegex(out.getvalue(), r"^Created noumena-server-[0-9a-f]{16} for a{40}\n$")
        self.assertEqual(self.transport.call_count, 3)


    def test_build_args(self):
        args = kaniko_args("arm64", "native@sha256:abc", "arm@sha256:def", "candidate", "a"*40)
        for arg in ["--custom-platform=linux/arm64", "--build-arg=TARGETARCH=arm64",
                    "--build-arg=RUST_IMAGE=native@sha256:abc", "--build-arg=RUNTIME_IMAGE=arm@sha256:def"]:
            self.assertIn(arg, args)


    def test_tags(self):
        validate_tag("1.0.2", True)
        for tag in ["1.0.2-rc.1", "latest", "ci-abc"]:
            with self.assertRaises(ValueError):
                validate_tag(tag, True)


    def test_stop(self):
        log = b"tick=6 hash=1234567890abcdef\n"
        check_stop(4999, 0, log)
        for args in [(5000, 0, log), (10, 1, log), (10, 0, log+b"oops\n")]:
            with self.assertRaises(RuntimeError):
                check_stop(*args)

    def test_only_unknown_tags_are_treated_as_missing(self):
        for status in (b"MANIFEST_UNKNOWN", b"NAME_UNKNOWN", b"UNAUTHORIZED", b"503"):
            error = subprocess.CalledProcessError(1, "crane", stderr=status)
            crane = Mock(side_effect=error)
            with self.subTest(status=status), redirect_stdout(StringIO()) as out:
                if status.endswith(b"_UNKNOWN"):
                    self.assertIsNone(tag_digest(crane, f"{REPO}:1.2.3"))
                    self.assertEqual(out.getvalue(), "")
                else:
                    with self.assertRaises(subprocess.CalledProcessError):
                        tag_digest(crane, f"{REPO}:1.2.3")
                    self.assertEqual(out.getvalue(), status.decode() + "\n")

    def test_harbor_missing_artifact_is_an_absent_tag(self):
        stderr = (
            b"HEAD request failed, falling back on GET: unexpected status code 404 Not Found\n"
            b"Error: GET https://registry.example/v2/noumena-server/manifests/ci-new: "
            b"NOT_FOUND: artifact noumena-server:ci-new not found\n"
            b"command terminated with exit code 1\n"
        )
        crane = Mock(side_effect=subprocess.CalledProcessError(1, "kubectl", stderr=stderr))
        with redirect_stdout(StringIO()) as out:
            self.assertIsNone(tag_digest(crane, f"{REPO}:ci-new"))
        self.assertEqual(out.getvalue(), "")
        crane.assert_called_once_with("digest", f"{REPO}:ci-new")

    def test_unrelated_not_found_responses_remain_errors(self):
        for stderr in (b"NOT_FOUND", b"unexpected status code 404 Not Found",
                       b"NOT_FOUND: project noumena not found",
                       b"NOT_FOUND: artifact lookup unavailable"):
            crane = Mock(side_effect=subprocess.CalledProcessError(1, "kubectl", stderr=stderr))
            with self.subTest(stderr=stderr), redirect_stdout(StringIO()):
                with self.assertRaises(subprocess.CalledProcessError):
                    tag_digest(crane, f"{REPO}:ci-new")

    def test_conflicting_version_tag_is_never_overwritten(self):
        crane = Mock(return_value=("sha256:" + "b" * 64).encode())
        with self.assertRaisesRegex(ValueError, "another index"):
            publish_index(crane, REPO, "1.2.3", DIGEST)
        crane.assert_called_once_with("digest", f"{REPO}:1.2.3")

    def test_existing_index_must_have_exact_platforms_and_revision(self):
        amd64 = "sha256:" + "b" * 64
        arm64 = "sha256:" + "c" * 64
        platforms = ["linux/amd64", "linux/arm64"]
        entries = [
            {"digest": amd64, "platform": {"os": "linux", "architecture": "amd64"}},
            {"digest": arm64, "platform": {"os": "linux", "architecture": "arm64"}},
        ]

        def evidence(manifests, revision):
            return Mock(side_effect=[
                json.dumps({"manifests": manifests}).encode(),
                *[json.dumps({"os": "linux", "architecture": arch, "config": {
                    "Labels": {"org.opencontainers.image.revision": revision},
                }}).encode() for arch in ("amd64", "arm64")],
            ])

        self.assertEqual(verify_index(evidence(entries, SHA), REPO, DIGEST, platforms, SHA),
                         dict(zip(platforms, (amd64, arm64))))
        for manifests, revision in ((entries[:1], SHA), (entries + entries, SHA),
                                    (entries, "e" * 40)):
            with self.subTest(manifests=manifests, revision=revision):
                with self.assertRaises(ValueError):
                    verify_index(evidence(manifests, revision), REPO, DIGEST, platforms, SHA)
