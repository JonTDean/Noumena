import json
import os
from pathlib import Path
import subprocess
import tempfile
from unittest import TestCase
from urllib.parse import quote
from unittest.mock import patch

from hosted_image import build, run
from release_assets import GHCR_REPOSITORY

TAG = "v1.2.3"
TAG_OBJECT = "a" * 40
SOURCE = "b" * 40
DIGEST = "sha256:" + "c" * 64
INDEX = {"linux/amd64": "sha256:" + "d" * 64, "linux/arm64": "sha256:" + "e" * 64}


class HostedImageTests(TestCase):
    def run_image(self, after_lookup, tag=TAG):
        self.writes = []
        self.reads = 0
        self.ref = TAG_OBJECT
        self.version = None
        version_ref = f"{GHCR_REPOSITORY}:" + tag[1:].replace("+", "_")

        def registry(command, *args):
            if command == "tag":
                self.writes.append(args)
                self.version = DIGEST
                return b""
            self.assertEqual((command, args), ("digest", (version_ref,)))
            self.reads += 1
            if self.reads == 2:
                self.ref = after_lookup
            if not self.version:
                raise subprocess.CalledProcessError(1, "crane", stderr=b"MANIFEST_UNKNOWN")
            return self.version.encode()

        def github(path):
            self.assertEqual(path, "git/ref/tags/" + quote(tag, safe=""))
            if self.ref is None:
                raise ValueError("GitHub tag lookup returned HTTP 404")
            return {"ref": f"refs/tags/{tag}", "object": {"type": "tag", "sha": self.ref}}

        env = {
            "GITHUB_REPOSITORY": "JonTDean/Noumena", "GITHUB_REF_NAME": tag,
            "NOUMENA_RELEASE_TAG_OBJECT": TAG_OBJECT, "GITHUB_RUN_ID": "31",
            "GITHUB_RUN_ATTEMPT": "1",
        }
        with (tempfile.TemporaryDirectory() as root,
              patch.dict(os.environ, env, clear=True),
              patch("github_release.release_tag_object", return_value=TAG_OBJECT),
              patch("github_release.api", side_effect=github),
              patch("hosted_image.source", return_value=SOURCE),
              patch("hosted_image.crane", side_effect=registry),
              patch("hosted_image.build", return_value=(DIGEST, INDEX)),
              patch("hosted_image.verify_index", return_value=INDEX),
              patch("hosted_image.smoke", return_value={}),
              patch("hosted_image.record_image") as record):
            run(Path(root) / "out")
            record.assert_called_once()

    def test_removed_or_replaced_tag_during_ghcr_lookup_blocks_version_write(self):
        for ref, message in ((None, "HTTP 404"), ("f" * 40, "checked-out tag object")):
            with self.subTest(ref=ref):
                with self.assertRaisesRegex(ValueError, message):
                    self.run_image(ref)
                self.assertEqual(self.reads, 2)
                self.assertEqual(self.writes, [])

    def test_unchanged_tag_publishes_only_the_version(self):
        self.run_image(TAG_OBJECT)
        self.assertEqual(self.writes, [(f"{GHCR_REPOSITORY}@{DIGEST}", "1.2.3")])

    def test_hosted_buildx_inherits_the_cargo_job_setting(self):
        candidate = f"{GHCR_REPOSITORY}:candidate-test"

        def docker(argv, *, check):
            self.assertTrue(check)
            self.assertEqual(argv[argv.index("--build-arg") + 1], "CARGO_BUILD_JOBS")
            self.assertEqual(os.environ["CARGO_BUILD_JOBS"], "2")
            platform = argv[argv.index("--platform") + 1]
            metadata = Path(argv[argv.index("--metadata-file") + 1])
            metadata.write_text(json.dumps({"containerimage.digest": INDEX[platform]}))

        def registry(command, *args):
            for platform, digest in INDEX.items():
                if command == "digest" and args[0].endswith("-" + platform.split("/")[1]):
                    return digest.encode()
            return DIGEST.encode()

        with (tempfile.TemporaryDirectory() as output,
              patch.dict(os.environ, {"CARGO_BUILD_JOBS": "2"}),
              patch("hosted_image.subprocess.run", side_effect=docker) as invoke,
              patch("hosted_image.crane", side_effect=registry),
              patch("hosted_image.check_platform")):
            self.assertEqual(build(GHCR_REPOSITORY, candidate, SOURCE, Path(output)), (DIGEST, INDEX))
            self.assertEqual(invoke.call_count, 2)

    def test_full_version_maps_only_the_registry_tag(self):
        try:
            self.run_image(TAG_OBJECT, "v1.2.3-rc.1+build.7")
        except ValueError as error:
            self.fail(f"full release version cannot be exported: {error}")
        self.assertEqual(self.writes, [(f"{GHCR_REPOSITORY}@{DIGEST}", "1.2.3-rc.1_build.7")])
