"""Full game versions survive archive and image-evidence boundaries."""
from contextlib import redirect_stdout
import io
import json
from pathlib import Path
import tempfile
from unittest import TestCase

from image import record_image
from release_archive import archive_name, inspect_archive, pack
from release_assets import SERVER_REPOSITORY, image_identity
from source import is_prerelease, release_image_tag
from test_release_archive import SHA, X86, binary


class ReleaseMetadataTests(TestCase):
    def test_archive_keeps_the_full_version(self):
        tag = "v1.2.3-rc.1+build.7"
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            binaries = root / "bin"
            binaries.mkdir()
            for name in ("noumena-client", "noumena-server", "noumena-mod"):
                (binaries / name).write_bytes(binary(X86))
            archive = pack(tag, SHA, X86, binaries, root / "dist")
            self.assertEqual(archive.name, "noumena-1.2.3-rc.1+build.7-linux-x86_64.tar.gz")
            self.assertEqual(archive.name, archive_name(tag, X86))
            inspect_archive(archive, tag, SHA, X86)

    def test_image_evidence_preserves_logical_version_and_checks_registry_tag(self):
        tag = "v1.2.3+build-7"
        index = {"linux/amd64": "sha256:" + "a" * 64,
                 "linux/arm64": "sha256:" + "b" * 64}
        result = {"parity": "tick=600 hash=" + "0" * 16, "stop_ms": 20}
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "image.json"
            with redirect_stdout(io.StringIO()):
                record_image(path, SHA, SERVER_REPOSITORY, tag[1:], "sha256:" + "c" * 64,
                             index, result, registry_tag=release_image_tag(tag))
            evidence = json.loads(path.read_text())
            self.assertEqual(evidence["tag"], "1.2.3+build-7")
            self.assertEqual(evidence["registry_tag"], "1.2.3_build-7")
            image_identity(path, tag, SHA)
            for spelling in ("1.2.3-build-7", "1.2.3+build-7", "1.2.3_build-8"):
                path.write_text(json.dumps(evidence | {"registry_tag": spelling}))
                with self.subTest(spelling=spelling), self.assertRaisesRegex(ValueError, "registry tag"):
                    image_identity(path, tag, SHA)

    def test_prerelease_classification_and_registry_encoding_do_not_collide(self):
        self.assertFalse(is_prerelease("v1.2.3+build-7"))
        self.assertTrue(is_prerelease("v1.2.3-build-7"))
        self.assertNotEqual(release_image_tag("v1.2.3+build-7"),
                            release_image_tag("v1.2.3-build-7"))
