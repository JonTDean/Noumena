import os
import subprocess
from types import SimpleNamespace
from unittest import TestCase
from unittest.mock import Mock, patch

from image import run

TAG = "v1.2.3"
SOURCE = "a" * 40
TAG_OBJECT = "b" * 40
OTHER_OBJECT = "c" * 40
DIGEST = "sha256:" + "d" * 64
INDEX = {"linux/amd64": "sha256:" + "e" * 64, "linux/arm64": "sha256:" + "f" * 64}


class HarborReleasePromotionTests(TestCase):
    def setUp(self):
        self.cluster = Mock()
        self.cluster.execute.side_effect = self.registry
        self.writes = []
        self.existing = False
        self.missing_error = b"MANIFEST_UNKNOWN"
        self.object = TAG_OBJECT
        self.after_smoke = TAG_OBJECT
        self.after_version = TAG_OBJECT
        self.on_promotion_lookup = TAG_OBJECT
        self.version_lookups = 0
        self.registry_version = None
        self.opts = SimpleNamespace(tag="1.2.3", platforms="linux/amd64,linux/arm64",
                                    publish_latest=True, release_tag=TAG)
        env = {
            "CI_PIPELINE_EVENT": "tag", "CI_COMMIT_TAG": TAG,
            "GITEA_RELEASE_TOKEN": "fixture-token", "GITEA_RELEASE_TOKEN_FILE": "",
            "NOUMENA_REGISTRY": "registry.example",
            "NOUMENA_CI_IMAGE": "fixture-image",
            "NOUMENA_CI_RUN_ID": "42-1-release-image",
        }
        contexts = [
            patch.dict(os.environ, env, clear=True),
            patch("source.git", side_effect=[TAG_OBJECT, SOURCE]),
            patch("image.workspace", return_value="registry"),
            patch("image.build_candidates", return_value=(DIGEST, INDEX)),
            patch("image.verify_index", return_value=INDEX),
            patch("image.verify", side_effect=self.smoke),
            patch("image.record_image"),
        ]
        for context in contexts:
            context.start()
            self.addCleanup(context.stop)
        canonical = patch("gitea.Gitea.api", side_effect=self.canonical)
        self.gitea = canonical.start()
        self.addCleanup(canonical.stop)

    def canonical(self, method, endpoint):
        self.assertEqual((method, endpoint), ("GET", f"/git/refs/tags/{self.opts.release_tag}"))
        if self.object is None:
            raise ValueError("Gitea GET returned HTTP 404")
        return [{"ref": f"refs/tags/{self.opts.release_tag}", "object": {"type": "tag", "sha": self.object}}]

    def registry(self, _pod, binary, command, *args, **_kwargs):
        self.assertEqual(binary, "crane")
        destination = self.registry_version or self.opts.tag
        if command == "tag":
            self.writes.append(args[-1])
            if args[-1] == destination:
                self.object = self.after_version
        elif command == "digest":
            if args[0].endswith(f":{destination}"):
                self.version_lookups += 1
                if self.version_lookups == 2 and self.on_promotion_lookup != TAG_OBJECT:
                    self.object = self.on_promotion_lookup
                if not self.existing and destination not in self.writes:
                    raise subprocess.CalledProcessError(1, "crane", stderr=self.missing_error)
            return DIGEST.encode()
        else:
            self.fail(f"unexpected registry command {command}")

    def smoke(self, *_):
        self.object = self.after_smoke
        return {"parity": "tick=600 hash=" + "0" * 16, "stop_ms": 10}

    def test_retag_during_first_build_blocks_version_and_latest(self):
        self.after_smoke = OTHER_OBJECT
        with self.assertRaisesRegex(ValueError, "canonical Gitea tag differs"):
            run(self.cluster, self.opts, SOURCE)
        self.assertEqual(self.writes, [])

    def test_deleted_canonical_tag_blocks_latest_on_index_reuse(self):
        self.existing = True
        self.after_smoke = None
        with self.assertRaisesRegex(ValueError, "HTTP 404"):
            run(self.cluster, self.opts, SOURCE)
        self.assertEqual(self.writes, [])

    def test_retag_after_version_write_blocks_latest(self):
        self.after_version = OTHER_OBJECT
        with self.assertRaisesRegex(ValueError, "canonical Gitea tag differs"):
            run(self.cluster, self.opts, SOURCE)
        self.assertEqual(self.writes, [self.opts.tag])

    def test_tag_moved_while_checking_registry_availability_blocks_write(self):
        self.on_promotion_lookup = OTHER_OBJECT
        with self.assertRaisesRegex(ValueError, "canonical Gitea tag differs"):
            run(self.cluster, self.opts, SOURCE)
        self.assertEqual(self.writes, [])

    def test_unchanged_tag_promotes_version_and_latest(self):
        run(self.cluster, self.opts, SOURCE)
        self.assertEqual(self.writes, [self.opts.tag, "latest"])

    def test_harbor_missing_artifact_builds_before_promotion(self):
        self.missing_error = b"NOT_FOUND: artifact noumena/noumena-server:1.2.3 not found\n"
        with patch("image.build_candidates", return_value=(DIGEST, INDEX)) as build:
            run(self.cluster, self.opts, SOURCE)
        build.assert_called_once()
        self.assertEqual(self.writes, [self.opts.tag, "latest"])

    def test_version_promotion_requires_a_matching_release_tag_argument(self):
        for tag, error in ((None, "requires --release-tag"), ("v1.2.4", "must match --release-tag")):
            with self.subTest(tag=tag), self.assertRaisesRegex(ValueError, error):
                self.opts.release_tag = tag
                run(self.cluster, self.opts, SOURCE)
        self.gitea.assert_not_called()
        self.cluster.execute.assert_not_called()

    def test_main_image_promotion_uses_no_gitea_credential(self):
        self.opts.release_tag = None
        self.opts.tag = f"ci-{SOURCE}"
        self.opts.publish_latest = False
        self.opts.platforms = "linux/amd64"
        with patch.dict(os.environ, {"CI_PIPELINE_EVENT": "push", "GITEA_RELEASE_TOKEN": ""}):
            run(self.cluster, self.opts, SOURCE)
        self.assertEqual(self.writes, [self.opts.tag])
        self.gitea.assert_not_called()

    def test_build_metadata_uses_a_distinct_valid_registry_tag(self):
        self.opts.tag = "1.2.3+build-7"
        self.opts.release_tag = "v" + self.opts.tag
        self.registry_version = "1.2.3_build-7"
        with patch.dict(os.environ, {"CI_COMMIT_TAG": self.opts.release_tag}):
            try:
                run(self.cluster, self.opts, SOURCE)
            except ValueError as error:
                self.fail(f"full release version cannot be published: {error}")
        self.assertEqual(self.writes, [self.registry_version, "latest"])

    def test_prerelease_with_build_metadata_cannot_promote_latest(self):
        self.opts.tag = "1.2.3-rc.1+build-7"
        self.opts.release_tag = "v" + self.opts.tag
        with self.assertRaisesRegex(ValueError, "latest requires a stable version"):
            run(self.cluster, self.opts, SOURCE)
        self.assertEqual(self.writes, [])
        self.gitea.assert_not_called()
        self.cluster.execute.assert_not_called()

    def test_encoded_release_destination_requires_the_canonical_tag(self):
        self.opts.release_tag = None
        self.opts.tag = "1.2.3_build-7"
        self.opts.publish_latest = False
        with patch.dict(os.environ, {"CI_PIPELINE_EVENT": "push", "GITEA_RELEASE_TOKEN": ""}):
            with self.assertRaisesRegex(ValueError, "requires --release-tag"):
                run(self.cluster, self.opts, SOURCE)
        self.assertEqual(self.writes, [])
        self.gitea.assert_not_called()
        self.cluster.execute.assert_not_called()
