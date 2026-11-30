from contextlib import contextmanager, redirect_stdout
from io import StringIO
import json
import unittest
from unittest.mock import Mock, patch

from cluster import Cluster
from image import verify


class ImageStopTests(unittest.TestCase):
    def test_server_must_still_be_running_after_log_attachment(self):
        cluster = Mock()
        status = b"tick=600 hash=1234567890abcdef\n"
        attached = False

        @contextmanager
        def capture():
            nonlocal attached
            attached = True
            yield Mock(finish=Mock(return_value=status))

        def pod(_):
            state = {"terminated": {"exitCode": 0}} if attached else {"running": {}}
            return {"metadata": {"uid": "123"}, "status": {
                "containerStatuses": [{"name": "work", "state": state}]}}

        cluster.execute.side_effect = [status, b"ok tick=1\n"]
        cluster.pod.side_effect = pod
        cluster.follow_logs.return_value = capture()
        cluster.wait.return_value = {"exitCode": 0}
        with (patch("image.subprocess.check_output", return_value=status),
              self.assertRaisesRegex(RuntimeError, "server exited before stop")):
            verify(cluster, "registry.example/server", "a" * 40)
        cluster.delete.assert_not_called()

    def test_shutdown_uses_attached_logs_when_deleted_container_logs_are_gone(self):
        cluster = Cluster("stop-test")
        status = b"tick=600 hash=1234567890abcdef\n"
        attached = False
        deleted = False

        @contextmanager
        def capture():
            nonlocal attached
            attached = True
            yield Mock(finish=Mock(return_value=status))

        def transport(*args, **kwargs):
            nonlocal deleted
            if args[0] == "delete":
                deleted = True
            if args[0] == "logs":
                return b"unable to retrieve container logs for containerd://gone\n"
            if args[0] == "exec":
                return status if "--ticks" in args else b"ok tick=1\n"
            if args[0] == "get":
                state = {"terminated": {"exitCode": 0}} if deleted else {"running": {}}
                return json.dumps({"metadata": {"uid": "123", "labels": cluster.labels},
                                   "status": {"containerStatuses": [
                                       {"name": "work", "state": state}]}}).encode()
            return b""

        cluster.call = Mock(side_effect=transport)
        with (patch("image.subprocess.check_output", return_value=status),
              patch.object(cluster, "follow_logs", create=True, return_value=capture()),
              redirect_stdout(StringIO())):
            result = verify(cluster, "registry.example/server", "a" * 40)
        self.assertEqual(result["parity"], status.decode().strip())
        self.assertTrue(attached)
        self.assertFalse(any(c.args[0] == "logs" for c in cluster.call.call_args_list))


if __name__ == "__main__":
    unittest.main()
