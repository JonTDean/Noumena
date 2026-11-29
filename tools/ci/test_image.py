import json
import subprocess
import unittest
from unittest.mock import Mock, patch

from cluster import Cluster, FINALIZER
from image import kaniko_args, validate_tag, check_stop, verify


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
        with patch("image.subprocess.check_output", return_value=host):
            with self.assertRaisesRegex(RuntimeError, "parity failed"):
                verify(self.cluster, "registry.example/server", "a" * 40)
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
