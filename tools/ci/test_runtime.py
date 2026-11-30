import io
import json
import subprocess
from unittest import TestCase
from unittest.mock import patch

from runtime import main, validate

HOST = "registry.internal.obaven.org"
DIGEST = "sha256:" + "a" * 64


class RuntimeTests(TestCase):
    def setUp(self):
        self.config = {
            "NOUMENA_CI_NAMESPACE": "noumena-ci-jobs",
            "NOUMENA_REGISTRY": HOST,
            "NOUMENA_CI_IMAGE": f"{HOST}/noumena/ci:runner@{DIGEST}",
            "NOUMENA_RELEASE_IMAGE": f"{HOST}/noumena/release@{DIGEST}",
            "NOUMENA_KANIKO_IMAGE": f"ghcr.io/osscontainertools/kaniko:version-debug@{DIGEST}",
            "CARGO_BUILD_JOBS": "8",
        }

    def test_accepts_scoped_config_with_pinned_images(self):
        self.assertEqual(validate(self.config), self.config)

    def test_rejects_untrusted_config_and_missing_keys(self):
        for changes in [
            {"PATH": "/untrusted"}, {"NOUMENA_CI_NAMESPACE": "default"}, {"CARGO_BUILD_JOBS": "0"},
            {"NOUMENA_REGISTRY": "elsewhere"},
            {"NOUMENA_CI_IMAGE": f"{HOST}/noumena/ci:latest"},
            {"NOUMENA_KANIKO_IMAGE": f"other.example/kaniko@{DIGEST}"},
        ]:
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                validate(self.config | changes)
        del self.config["CARGO_BUILD_JOBS"]
        with self.assertRaises(ValueError):
            validate(self.config)

    def test_lookup_preserves_in_cluster_auth_and_process_deadline(self):
        command = ["python3", "-B", "tools/ci/kube.py", "image"]
        with (patch("runtime.sys.argv", ["runtime.py", "--", *command]),
              patch("runtime.subprocess.check_output", return_value=json.dumps({
                  "data": self.config}).encode()) as lookup,
              patch("runtime.os.execvpe") as execute):
            main()
        lookup.assert_called_once_with([
            "kubectl", "-n", "noumena-ci-pipelines", "get", "configmap",
            "noumena-ci-runtime", "-o", "json",
        ], timeout=25)
        execute.assert_called_once()
        self.assertEqual(execute.call_args.args[:2], (command[0], command))
        env = execute.call_args.args[2]
        self.assertEqual({key: env[key] for key in self.config}, self.config)

    def test_lookup_timeout_stops_before_orchestrator_execution(self):
        with (patch("runtime.sys.argv", ["runtime.py", "--", "python3", "worker.py"]),
              patch("runtime.subprocess.check_output", side_effect=
                    subprocess.TimeoutExpired("kubectl", 25)),
              patch("runtime.os.execvpe") as execute,
              patch("runtime.sys.stderr", new_callable=io.StringIO),
              self.assertRaises(SystemExit) as stopped):
            main()
        self.assertEqual(stopped.exception.code, 1)
        execute.assert_not_called()
