import hashlib
import os
from pathlib import Path
import tempfile
from unittest import TestCase
from unittest.mock import patch

from github_release import publish, selected_tag_object, verify_tag
from release_assets import MANIFEST

TAG = "v1.2.3-rc.1"
SHA = "a" * 40
OID = "b" * 40


class GithubPublishTests(TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dist = Path(tmp.name)
        self.assets = {}
        for name in (MANIFEST, "archive.tar.gz"):
            content = name.encode()
            self.assets[name] = hashlib.sha256(content).hexdigest()
            (self.dist / name).write_bytes(content)
        self.release = None
        self.remote = {}
        self.writes = []
        self.tag_oid = OID
        for name, fake in (("api", self.api), ("upload", self.upload)):
            patcher = patch(f"github_release.{name}", side_effect=fake)
            patcher.start()
            self.addCleanup(patcher.stop)

    def api(self, path, *, pages=False, method="GET", data=None):
        if path == f"git/ref/tags/{TAG}":
            return {"ref": f"refs/tags/{TAG}", "object": {"type": "tag", "sha": self.tag_oid}}
        if path == "releases?per_page=100":
            self.assertTrue(pages)
            return [self.release] if self.release else []
        if path == "releases/7/assets?per_page=100":
            return list(self.remote.values())
        if path == "releases" and method == "POST":
            self.writes.append("draft")
            self.release = {**data, "id": 7}
        elif path == "releases/7" and method == "PATCH":
            self.writes.append("publish")
            self.release.update(data)
        elif path != "releases/7" or method != "GET":
            self.fail(f"unexpected {method} {path}")
        return self.release

    def upload(self, release_id, path):
        self.assertEqual(release_id, 7)
        self.assertTrue(self.release["draft"])
        self.writes.append(path.name)
        self.remote[path.name] = {"name": path.name, "id": len(self.remote) + 1, "state": "uploaded",
                                  "size": path.stat().st_size,
                                  "digest": f"sha256:{self.assets[path.name]}"}

    def publish(self):
        return publish(TAG, SHA, OID, self.dist, self.assets, "notes")

    def test_matching_published_release_is_idempotent_and_conflicts_fail_closed(self):
        self.assertEqual(self.publish(), 7)
        self.assertEqual(self.writes, ["draft", "archive.tar.gz", MANIFEST, "publish"])
        self.writes.clear()
        self.assertEqual(self.publish(), 7)
        self.remote[MANIFEST]["digest"] = "sha256:" + "0" * 64
        with self.assertRaisesRegex(ValueError, "checksum"):
            self.publish()
        self.assertEqual(self.writes, [])

    def test_tag_replacement_fails_before_a_draft_is_written(self):
        self.tag_oid = SHA
        with self.assertRaisesRegex(ValueError, "checked-out tag object"):
            verify_tag(TAG, OID)
        with self.assertRaisesRegex(ValueError, "checked-out tag object"):
            self.publish()
        self.assertEqual(self.writes, [])

    def test_rebuilt_job_rejects_replacement_tag_even_at_same_commit(self):
        with patch.dict(os.environ, {"NOUMENA_RELEASE_TAG_OBJECT": OID}):
            with patch("github_release.release_tag_object", return_value=OID):
                self.assertEqual(selected_tag_object(TAG, SHA), OID)
            with patch("github_release.release_tag_object", return_value="c" * 40):
                with self.assertRaisesRegex(ValueError, "after the release gate"):
                    selected_tag_object(TAG, SHA)

    def test_retry_resumes_verified_partial_upload(self):
        def interrupted_upload(release_id, path):
            self.upload(release_id, path)
            raise TimeoutError("upload response was lost")

        with patch("github_release.upload", side_effect=interrupted_upload):
            with self.assertRaises(TimeoutError):
                self.publish()
        self.assertTrue(self.release["draft"])
        self.assertEqual(self.writes, ["draft", "archive.tar.gz"])
        self.assertEqual(self.publish(), 7)
        self.assertEqual(self.writes, ["draft", "archive.tar.gz", MANIFEST, "publish"])
