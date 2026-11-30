import base64
from datetime import datetime, timezone
from http import HTTPStatus
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase
from unittest.mock import Mock, call, patch

import storage

NOW = datetime(2026, 11, 29, tzinfo=timezone.utc)
OLD = "2026-11-01T00:00:00.000Z"
RECENT = "2026-11-28T12:00:00Z"
TWO_DAYS = "2026-11-27T00:00:00Z"
DIGEST = "sha256:" + "a" * 64
OTHER_DIGEST = "sha256:" + "b" * 64
IMAGE = "/api/v2.0/projects/noumena/repositories/noumena-server/artifacts"
COVERAGE = "/api/v2.0/projects/noumena/repositories/coverage/artifacts"
CI_TAG = "ci-" + "b" * 40
CANDIDATE = "candidate-0123456789ab-42-1-main-image-amd64"


def artifact(*names, pushed=OLD, digest=DIGEST):
    return {"digest": digest, "tags": [{"name": name, "push_time": pushed} for name in names]}


def response(payload, *, total=None, status=HTTPStatus.OK):
    return status, str(total) if total is not None else None, payload


class RetentionTests(TestCase):
    def test_apply_deletes_only_expired_ci_tags_via_tag_endpoint(self):
        api = Mock()
        api.side_effect = [
            response([artifact("1234-1-coverage", "latest", "legacy-coverage"),
                      artifact("1234-2-coverage", pushed=TWO_DAYS, digest=OTHER_DIGEST)], total=2),
            response([artifact(CI_TAG, "latest", "0.1.0", "0.1.1-alpha.1",
                               "ci-legacy", "candidate-legacy"),
                      artifact(CANDIDATE, "ci-" + "c" * 40, pushed=TWO_DAYS, digest=OTHER_DIGEST)], total=2),
            response(artifact("1234-1-coverage")), response(None),
            response(artifact(CI_TAG)), response(None),
            response(artifact(CANDIDATE, pushed=TWO_DAYS, digest=OTHER_DIGEST)), response(None),
        ]
        self.assertEqual(storage.prune(api, now=NOW, apply=True), (3, 3))
        self.assertEqual([entry for entry in api.call_args_list if entry.args[0] == "DELETE"], [
            call("DELETE", COVERAGE + "/sha256%3A" + "a" * 64 + "/tags/1234-1-coverage"),
            call("DELETE", IMAGE + "/sha256%3A" + "a" * 64 + "/tags/" + CI_TAG),
            call("DELETE", IMAGE + "/sha256%3A" + "b" * 64 + "/tags/" + CANDIDATE),
        ])

    def test_dry_run_and_recheck_retag_or_new_timestamp(self):
        covered = response([], total=0)
        server = response([artifact(CI_TAG, CANDIDATE)], total=1)
        api = Mock(side_effect=[covered, server])
        self.assertEqual(storage.prune(api, now=NOW), (2, 0))
        self.assertEqual(api.call_count, 2)

        api = Mock(side_effect=[
            covered, server, response(artifact(CI_TAG, digest=OTHER_DIGEST)),
            response(artifact(CANDIDATE, pushed=RECENT)),
        ])
        self.assertEqual(storage.prune(api, now=NOW, apply=True), (2, 0))
        self.assertFalse(any(c.args[0] == "DELETE" for c in api.call_args_list))

    def test_https_rejects_redirect_without_contacting_another_host(self):
        with TemporaryDirectory() as directory:
            auth = base64.b64encode(b"robot$noumena+test:fixture").decode()
            (Path(directory) / "config.json").write_text(
                json.dumps({"auths": {storage.REGISTRY: {"auth": auth}}}),
            )
            env = {"NOUMENA_REGISTRY": storage.REGISTRY, "DOCKER_CONFIG": directory,
                   "SSL_CERT_FILE": "/path/to/fixture-ca.pem"}
            with (patch.dict("os.environ", env),
                  patch("storage.ssl.create_default_context") as tls,
                  patch("storage.HTTPSConnection") as https):
                https.return_value.getresponse.return_value.status = 302
                with self.assertRaisesRegex(ValueError, "HTTP 302"):
                    storage.prune(storage.harbor(), now=NOW, apply=True)
                tls.assert_called_once_with(cafile=env["SSL_CERT_FILE"])
                https.assert_called_once_with(storage.REGISTRY, context=tls.return_value, timeout=20)
                https.return_value.request.assert_called_once()

    def test_later_page_failure_prevents_any_delete(self):
        api = Mock(side_effect=[
            response([artifact("1234-1-coverage")], total=1),
            response([artifact(CI_TAG)], total=2),
            response([], total=2),
        ])
        with patch.object(storage, "PAGE_SIZE", 1):
            with self.assertRaisesRegex(ValueError, "pagination"):
                storage.prune(api, now=NOW, apply=True)
        self.assertIn("page=2", api.call_args.args[1])
        self.assertFalse(any(c.args[0] == "DELETE" for c in api.call_args_list))

    def test_malformed_timestamp_prevents_any_delete(self):
        api = Mock(side_effect=[
            response([artifact("1234-1-coverage")], total=1),
            response([artifact(CI_TAG, pushed="2026-11-01")], total=1),
        ])
        with self.assertRaisesRegex(ValueError, "timestamp"):
            storage.prune(api, now=NOW, apply=True)
        self.assertEqual(api.call_count, 2)
