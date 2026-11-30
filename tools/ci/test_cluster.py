import json
import subprocess
import unittest
from unittest.mock import Mock, patch

from cluster import Cluster, FINALIZER
from workload import spec


class ClusterTests(unittest.TestCase):
    def setUp(self):
        self.cluster = Cluster("build-42")
        self.transport = Mock()
        self.cluster.call = self.transport
        self.meta = {"name": "job", "uid": "123", "resourceVersion": "7",
                     "labels": self.cluster.labels, "finalizers": [FINALIZER]}


    def response(self, state):
        return json.dumps({"metadata": self.meta, "status": {"containerStatuses": [
            {"name": "work", "state": state}]}}).encode()


    def test_terminal(self):
        self.transport.return_value = self.response({"terminated": {"exitCode": 17}})
        self.assertEqual(self.cluster.wait("job", "terminated", 3)["exitCode"], 17)


    def test_missing(self):
        self.transport.side_effect = subprocess.CalledProcessError(1, "kubectl")
        with self.assertRaises(subprocess.CalledProcessError):
            self.cluster.wait("job", "terminated", 3)


    def test_timeout(self):
        self.transport.return_value = self.response({"running": {}})
        with patch("cluster.time.monotonic", side_effect=[0, 0, 5]), patch("cluster.time.sleep"):
            with self.assertRaises(TimeoutError):
                self.cluster.wait("job", "terminated", 3)


    def test_foreign_cleanup(self):
        self.meta["labels"] = {}
        self.transport.return_value = self.response({})
        with self.assertRaises(ValueError):
            self.cluster.remove("job")
        self.assertEqual(self.transport.call_count, 1)


    def test_cleanup_uses_uid_and_removes_only_owned_finalizer(self):
        self.meta["finalizers"] = ["other.example/retain", FINALIZER]
        self.transport.side_effect = [self.response({}), b"", b""]
        self.cluster.remove("job")
        _, deletion, patch_call = self.transport.call_args_list
        self.assertEqual(json.loads(deletion.kwargs["input"])["preconditions"], {"uid": "123"})
        patch_ops = json.loads(patch_call.args[-1])
        self.assertEqual(patch_ops[-1], {"op": "remove", "path": "/metadata/finalizers/1"})
        self.assertEqual(patch_ops[0]["value"], "123")
        self.assertEqual(patch_ops[1]["value"], FINALIZER)


    def test_exec_errors_propagate(self):
        self.transport.side_effect = subprocess.CalledProcessError(9, "kubectl exec")
        with self.assertRaises(subprocess.CalledProcessError) as error:
            self.cluster.execute("release", "cargo", "build")
        self.assertEqual(error.exception.returncode, 9)


    def test_secret_scope(self):
        for kind in ["tool", "server"]:
            pod = spec("image", kind)
            self.assertFalse(pod["automountServiceAccountToken"])
            self.assertFalse(any("secret" in v for v in pod["volumes"]))
        pod = spec("image", "kaniko", credentials=True)
        self.assertFalse(pod["containers"][0]["securityContext"]["allowPrivilegeEscalation"])
        self.assertEqual(pod["volumes"][1]["secret"]["secretName"], "harbor-ci-push")


    def test_image_peak_fits_quota(self):
        helper = spec("ci", "registry")
        for workload in [spec("build", "kaniko"), spec("server", "server")]:
            limits = [p["containers"][0]["resources"]["limits"] for p in (helper, workload)]
            for resource, quota in [("memory", 24), ("ephemeral-storage", 80)]:
                def mib(limit):
                    value = limit[resource]
                    return int(value[:-2]) * {"Gi": 1024, "Mi": 1}[value[-2:]]
                self.assertLessEqual(sum(map(mib, limits)), quota * 1024)


    def test_kaniko_inherits_its_bundled_public_ca_directory(self):
        pod = spec("kaniko", "kaniko", credentials=True)
        env = {item["name"]: item["value"] for item in pod["containers"][0]["env"]}
        self.assertNotIn("SSL_CERT_DIR", env)
        self.assertEqual(env["DOCKER_CONFIG"], "/registry")


    def test_registry_helper_keeps_public_and_private_ca_directories(self):
        pod = spec("ci-tools", "registry", credentials=True)
        env = {item["name"]: item["value"] for item in pod["containers"][0]["env"]}
        self.assertEqual(env["SSL_CERT_DIR"], "/etc/ssl/certs:/registry")


    def test_turnover_waits_for_absence_after_finalizer_patch(self):
        existing = self.response({})
        self.transport.side_effect = [existing, b"", b"", existing, existing, b""]
        with patch("cluster.time.sleep") as sleep:
            self.cluster.remove("job", wait=True)
        self.assertEqual(sleep.call_count, 2)
        self.assertEqual(self.transport.call_count, 6)
