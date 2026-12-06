from pathlib import Path
import shutil
import tempfile
import tarfile
import zipfile
from unittest import TestCase

from release_archive import REPO, archive_name, inspect_archive, pack, stem

TAG = "v1.2.3"
SHA = "a" * 40
X86 = "linux-x86_64"
ARM = "linux-aarch64-server"
WINDOWS = "windows-x86_64"
MAC = "macos-aarch64"


def binary(platform):
    if platform == WINDOWS:
        return b"MZ" + bytes(58) + (64).to_bytes(4, "little") + b"PE\x00\x00\x64\x86"
    if platform == MAC:
        return b"\xcf\xfa\xed\xfe\x0c\x00\x00\x01" + bytes(56)
    machine = 62 if platform == X86 else 183
    return b"\x7fELF\x02\x01" + bytes(12) + machine.to_bytes(2, "little") + bytes(44)


class ReleaseArchiveTests(TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.binaries = self.root / "bin"
        self.binaries.mkdir()

    def package(self, platform):
        names = {
            X86: ("noumena-client", "noumena-server", "noumena-mod"), ARM: ("noumena-server",),
            WINDOWS: ("noumena-client.exe", "noumena-mod.exe"), MAC: ("noumena-client", "noumena-mod"),
        }[platform]
        for name in names:
            (self.binaries / name).write_bytes(binary(platform))
        return pack(TAG, SHA, platform, self.binaries, self.root / "dist")

    def test_linux_and_native_round_trip_reproducibly(self):
        for platform in (X86, ARM, WINDOWS, MAC):
            with self.subTest(platform=platform):
                archive = self.package(platform)
                self.assertEqual(archive.name, archive_name(TAG, platform))
                inspect_archive(archive, TAG, SHA, platform)
                previous = archive.read_bytes()
                self.assertEqual(self.package(platform).read_bytes(), previous)

    def test_missing_and_wrong_architecture_are_rejected(self):
        with self.assertRaises(FileNotFoundError):
            pack(TAG, SHA, ARM, self.binaries, self.root)
        (self.binaries / "noumena-server").write_bytes(binary(X86))
        with self.assertRaisesRegex(ValueError, "binary"):
            pack(TAG, SHA, ARM, self.binaries, self.root)
        self.assertFalse((self.root / archive_name(TAG, ARM)).exists())

    def test_wrong_source_tag_and_platform_are_rejected(self):
        archive = self.package(X86)
        for tag, sha, platform in [("v1.2.4", SHA, X86), (TAG, "b" * 40, X86), (TAG, SHA, ARM)]:
            with self.subTest(tag=tag, sha=sha, platform=platform):
                renamed = self.root / archive_name(tag, platform)
                shutil.copyfile(archive, renamed)
                with self.assertRaises(ValueError):
                    inspect_archive(renamed, tag, sha, platform)

    def test_archive_contains_the_base_package_in_sorted_path_order(self):
        base = tuple(f"content/base/{name}" for name in (
            "package.toml", "data/materials.toml", "data/ecology.toml",
            "assets/meadow_grass.toml", "assets/meadow_grazer.toml",
        ))
        for platform in (X86, WINDOWS):
            with self.subTest(platform=platform):
                archive = self.package(platform)
                prefix = stem(TAG, platform)
                if platform == WINDOWS:
                    with zipfile.ZipFile(archive) as zipped:
                        names = zipped.namelist()
                        for name in base:
                            self.assertEqual(zipped.read(f"{prefix}/{name}"), (REPO / name).read_bytes())
                else:
                    with tarfile.open(archive) as tar:
                        names = tar.getnames()
                        for name in base:
                            self.assertEqual(tar.extractfile(f"{prefix}/{name}").read(), (REPO / name).read_bytes())
                self.assertEqual(names, sorted(names))
                tool = "noumena-mod.exe" if platform == WINDOWS else "noumena-mod"
                self.assertIn(f"{prefix}/{tool}", names)
                for license_id in ("MIT", "Apache-2.0"):
                    self.assertIn(f"{prefix}/LICENSES/{license_id}.txt", names)
