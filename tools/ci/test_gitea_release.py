import copy
import hashlib
from pathlib import Path
import tempfile
from unittest import TestCase
from unittest.mock import patch

from gitea_release import publish
from test_release_archive import SHA, TAG

TAG_OBJECT = "9" * 40


class Forge:
    def __init__(self):
        self.release = None
        self.pushed_tag = TAG_OBJECT
        self.writes = []
        self.content = {}
        self.drop_upload_response = False

    def api(self, method, path, *, missing=False, data=None):
        if method == "GET" and path == f"/git/refs/tags/{TAG}":
            return [{"ref": f"refs/tags/{TAG}", "object": {"type": "tag", "sha": self.pushed_tag}}]
        if method == "GET" and path == f"/releases/tags/{TAG}" and missing:
            return copy.deepcopy(self.release)
        if method == "GET" and path == f"/releases/tags/{TAG}":
            return copy.deepcopy(self.release)
        self.writes.append((method, path))
        if method == "POST" and path == "/releases":
            self.release = data | {"id": 42, "assets": []}
        elif method == "PATCH" and path == "/releases/42":
            self.release.update(data)
        else:
            raise AssertionError((method, path))
        return copy.deepcopy(self.release)

    def upload(self, release, path):
        self.writes.append(("POST", release, path.name))
        self.content[path.name] = path.read_bytes()
        self.release["assets"].append({
            "id": len(self.content), "name": path.name, "size": len(self.content[path.name]),
        })
        if self.drop_upload_response:
            self.drop_upload_response = False
            raise OSError("lost upload response")

    def asset_digest(self, asset, size, *, tag):
        if tag != TAG:
            raise AssertionError("unexpected asset release tag")
        data = self.content[asset["name"]]
        if len(data) != size:
            raise ValueError("wrong asset size")
        return hashlib.sha256(data).hexdigest()


class GiteaReleaseTests(TestCase):
    def setUp(self):
        self.forge = Forge()
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.dist = Path(temp.name)
        self.assets = {}
        for name in ("release-manifest.json", "SHA256SUMS", "noumena-archive"):
            data = (name + "\n").encode()
            (self.dist / name).write_bytes(data)
            self.assets[name] = hashlib.sha256(data).hexdigest()

    def publish(self, tag_object=TAG_OBJECT):
        return publish(self.forge, TAG, SHA, tag_object, self.dist, self.assets, "Test release.")

    def test_retry_resumes_draft_after_ambiguous_upload_and_published_retry_is_read_only(self):
        self.forge.drop_upload_response = True
        with self.assertRaises(OSError):
            self.publish()
        self.assertTrue(self.forge.release["draft"])
        self.assertEqual(len(self.forge.content), 1)
        self.assertEqual(self.publish(), 42)
        self.assertFalse(self.forge.release["draft"])
        self.assertEqual(self.forge.writes[-1], ("PATCH", "/releases/42"))
        self.assertEqual(set(self.forge.content), self.assets.keys())
        writes = self.forge.writes.copy()
        self.publish()
        self.assertEqual(self.forge.writes, writes)

    def test_different_canonical_tag_is_rejected_before_writes(self):
        self.forge.pushed_tag = SHA
        with self.assertRaisesRegex(ValueError, "Gitea tag"):
            self.publish()
        self.assertEqual(self.forge.writes, [])

    def test_existing_draft_with_another_source_or_manifest_is_immutable(self):
        self.forge.drop_upload_response = True
        with self.assertRaises(OSError):
            self.publish()
        writes = self.forge.writes.copy()
        self.assets["release-manifest.json"] = "0" * 64
        with self.assertRaisesRegex(ValueError, "conflicting source"):
            self.publish()
        self.assertEqual(self.forge.writes, writes)

    def test_conflicting_asset_and_incomplete_published_release_are_immutable(self):
        self.publish()
        writes = self.forge.writes.copy()
        name = next(iter(self.forge.content))
        self.forge.content[name] = b"x" * len(self.forge.content[name])
        with self.assertRaisesRegex(ValueError, "checksum"):
            self.publish()
        self.forge.release["assets"] = []
        with self.assertRaisesRegex(ValueError, "published release is incomplete"):
            self.publish()
        self.assertEqual(self.forge.writes, writes)

    def test_retries_reject_replacement_annotation_on_the_same_commit(self):
        for draft in (True, False):
            with self.subTest(draft=draft):
                self.forge = Forge()
                if draft:
                    self.forge.drop_upload_response = True
                    with self.assertRaises(OSError):
                        self.publish()
                else:
                    self.publish()
                self.assertEqual(self.forge.release["draft"], draft)
                writes = self.forge.writes.copy()

                # Local and remote refs agree on a new annotation at the original commit.
                replacement = "8" * 40
                self.forge.pushed_tag = replacement
                with self.assertRaisesRegex(ValueError, "tag object"):
                    self.publish(replacement)
                self.assertEqual(self.forge.writes, writes)

    def test_hyphen_in_build_metadata_is_not_a_prerelease(self):
        for tag, prerelease in (("v1.2.3+build-7", False), ("v1.2.3-rc.1+build-7", True)):
            with self.subTest(tag=tag), patch("test_gitea_release.TAG", tag):
                self.forge = Forge()
                publish(self.forge, tag, SHA, TAG_OBJECT, self.dist, self.assets, "Test release.")
                self.assertEqual(self.forge.release["prerelease"], prerelease)
