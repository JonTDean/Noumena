import gzip
import json
from pathlib import Path
import tempfile
from unittest import TestCase

from release_archive import archive_name, inspect_archive, pack
from release_assets import GHCR_REPOSITORY, SERVER_REPOSITORY, checksums, prepare, verify
from test_release_archive import ARM, SHA, TAG, WINDOWS, X86, binary

DIGEST = "sha256:" + "f" * 64


class ReleaseAssetsTests(TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.dist = self.root / "dist"
        self.binaries = self.root / "bin"
        self.binaries.mkdir()
        self.image = self.root / "image.json"
        self.evidence = {
            "source_sha": SHA, "tag": TAG[1:],
            "repository": "registry.internal.obaven.org/noumena/noumena-server",
            "digest": DIGEST,
            "platforms": {"linux/amd64": "sha256:" + "a" * 64, "linux/arm64": "sha256:" + "b" * 64},
            "parity": "tick=600 hash=" + "0" * 16, "stop_ms": 135,
        }
        self.image.write_text(json.dumps(self.evidence))
        self.package(X86, ("noumena-server", "noumena-client", "noumena-mod"))
        self.package(ARM, ("noumena-server",))

    def package(self, platform, names):
        for name in names:
            (self.binaries / name).write_bytes(binary(platform))
        return pack(TAG, SHA, platform, self.binaries, self.dist)

    def prepare(self, native=()):
        return prepare(TAG, SHA, self.dist, self.image, native)

    def verify(self, native=()):
        return verify(TAG, SHA, self.dist, self.image, native)

    def test_required_linux_archives_and_digests(self):
        manifest = self.prepare()
        self.assertEqual(set(manifest["archives"]), {archive_name(TAG, p) for p in (X86, ARM)})
        self.assertEqual(manifest["image"]["digest"], DIGEST)
        files = self.verify()
        self.assertEqual(set(files), {*manifest["archives"], "SHA256SUMS", "release-manifest.json"})
        self.assertEqual((self.dist / "SHA256SUMS").read_bytes(), checksums(manifest))

    def test_missing_extra_or_undeclared_native_archives_are_rejected(self):
        windows = self.package(WINDOWS, ("noumena-client.exe", "noumena-mod.exe"))
        with self.assertRaisesRegex(ValueError, "unexpected"):
            self.prepare()
        self.prepare([WINDOWS])
        self.verify([WINDOWS])
        windows.unlink()
        with self.assertRaisesRegex(ValueError, "missing"):
            self.verify([WINDOWS])
        (self.dist / archive_name(TAG, ARM)).unlink()
        with self.assertRaisesRegex(ValueError, "missing"):
            self.prepare()

    def test_wrong_release_image_is_rejected(self):
        for change in [
            {"source_sha": "b" * 40}, {"tag": "1.2.4"}, {"digest": "latest"},
            {"platforms": {"linux/amd64": DIGEST}}, {"stop_ms": True}, {"stop_ms": 5000},
            {"parity": "tick=10 hash=" + "0" * 16}, {"repository": "different.example/elsewhere"},
        ]:
            with self.subTest(change=change), self.assertRaisesRegex(ValueError, "image"):
                self.image.write_text(json.dumps(self.evidence | change))
                self.prepare()

    def test_registry_must_match_the_explicit_publication_provider(self):
        self.image.write_text(json.dumps(self.evidence | {"repository": GHCR_REPOSITORY}))
        with self.assertRaisesRegex(ValueError, "image"):
            self.prepare()
        prepare(TAG, SHA, self.dist, self.image, (), "ghcr")
        verify(TAG, SHA, self.dist, self.image, (), "ghcr")
        self.image.write_text(json.dumps(self.evidence | {"repository": SERVER_REPOSITORY}))
        with self.assertRaisesRegex(ValueError, "image"):
            verify(TAG, SHA, self.dist, self.image, (), "ghcr")

    def test_changed_checksum_or_archive_is_rejected(self):
        self.prepare()
        sums = self.dist / "SHA256SUMS"
        previous = sums.read_bytes()
        sums.write_text("forged")
        with self.assertRaisesRegex(ValueError, "SHA256SUMS"):
            self.verify()
        sums.write_bytes(previous)
        archive = self.dist / archive_name(TAG, X86)
        data = bytearray(archive.read_bytes())
        data[4] ^= 1  # Change the gzip header timestamp while preserving archive contents.
        archive.write_bytes(data)
        with self.assertRaisesRegex(ValueError, "release-manifest.json"):
            self.verify()

    def test_gzip_trailer_is_checked_for_inspect_manifest_and_check(self):
        self.prepare()
        archive = self.dist / archive_name(TAG, ARM)
        complete = archive.read_bytes()
        bad_crc = bytearray(complete)
        bad_crc[-8] ^= 1
        bad_size = bytearray(complete)
        bad_size[-4] ^= 1
        corruptions = [
            ("truncated", complete[:-8], EOFError),
            ("bad CRC", bad_crc, gzip.BadGzipFile),
            ("bad size", bad_size, gzip.BadGzipFile),
        ]

        def inspect():
            inspect_archive(archive, TAG, SHA, ARM)

        for label, content, error in corruptions:
            archive.write_bytes(content)
            for operation in (inspect, self.verify, self.prepare):
                with self.subTest(corruption=label, operation=operation.__name__):
                    with self.assertRaises(error):
                        operation()
