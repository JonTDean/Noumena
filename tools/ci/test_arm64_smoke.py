"""Exercise the smoke helper's evidence and command boundaries with local fixtures."""
import argparse
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import arm64_smoke
from release_archive import LINUX, digest, pack

TAG = "v0.0.2-alpha.999"
SHA = "a" * 40
ARM = "sha256:" + "c" * 64
REPO = "registry.internal.obaven.org/noumena/noumena-server"
PARITY = "tick=600 hash=0123456789abcdef"
ELF = b"\x7fELF\x02\x01" + bytes(12) + (183).to_bytes(2, "little") + bytes(44)
DRIVER = """#!/usr/bin/python3
import os, pathlib, sys, time
root = pathlib.Path(os.environ["ARM64_FIXTURE"])
name = pathlib.Path(sys.argv[0]).name
args = sys.argv[1:]
mode = (root / "mode").read_text()
if name == "podman":
    if args[0] == "info":
        if mode == "rename-emulator":
            original = root / "tools/qemu-aarch64"
            original.rename(original.with_suffix(".replaced"))
        print("true")
    elif args[1] == "inspect":
        print((root / "config.json").read_text())
    elif args[1] == "mount":
        (root / "mounted").touch()
        print(root / "rootfs")
    elif args[1] == "unmount":
        (root / "mounted").unlink()
elif name == "qemu-aarch64":
    print("qemu-aarch64 version 10.fixture")
elif name == "readelf":
    print("[Requesting program interpreter: /lib/ld-linux-aarch64.so.1]")
elif name == "bwrap":
    assert "--unshare-all" in args and "--clearenv" in args and "--ro-bind" in args
    command = args[args.index("--") + 1:]
    assert command[:3] == ["/tmp/qemu-aarch64", "-L", "/"]
    if mode == "rename-emulator":
        bound = pathlib.Path(args[args.index("/tmp/qemu-aarch64") - 1])
        assert bound.read_bytes() == (root / "tools/qemu-aarch64.replaced").read_bytes()
    if "--list" in command:
        if mode == "missing-loader":
            sys.exit("Could not open ld-linux-aarch64.so.1")
    else:
        assert command[-7:] == ["--seed", "42", "--ticks", "600", "--unlimited",
                                "--health-addr", "127.0.0.1:0"]
        if mode == "timeout":
            time.sleep(3)
        print("tick=600 hash=" + ("0" * 16 if mode == "mismatch" else "0123456789abcdef"))
"""


class ArmSmokeTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        root = self.root = Path(directory.name)
        tools = root / "tools"
        tools.mkdir()
        for name in ("podman", "qemu-aarch64", "readelf", "bwrap"):
            path = tools / name
            path.write_text(DRIVER)
            path.chmod(0o755)
        env = patch.dict(os.environ, {"PATH": str(tools), "ARM64_FIXTURE": str(root)})
        env.start()
        self.addCleanup(env.stop)
        binary = root / "rootfs/usr/local/bin/noumena-server"
        binary.parent.mkdir(parents=True)
        binary.write_bytes(ELF)
        (root / "mode").write_text("success")
        self.config = {
            "Digest": ARM, "Architecture": "arm64", "Os": "linux",
            "Labels": {"org.opencontainers.image.revision": SHA},
        }
        self.write_config()
        archives = root / "archives"
        archive = pack(TAG, SHA, LINUX[1], binary.parent, archives)
        evidence = root / "image.json"
        image = {"repository": REPO, "digest": "sha256:" + "b" * 64,
                 "platforms": {"linux/arm64": ARM, "linux/amd64": "sha256:" + "d" * 64}}
        evidence.write_text(json.dumps(image | {"tag": TAG[1:], "source_sha": SHA,
                                                "parity": PARITY, "stop_ms": 100}))
        manifest = root / "release-manifest.json"
        manifest.write_text(json.dumps({"tag": TAG, "source_sha": SHA, "image": image,
                                        "archives": {archive.name: digest(archive)}}))
        self.opts = argparse.Namespace(
            archive=archive, release_manifest=manifest, image_evidence=evidence,
            emulator=tools / "qemu-aarch64", emulator_sha256=digest(tools / "qemu-aarch64"),
            emulator_provenance="fixture", output=root / "arm64.json", timeout=10,
        )

    def write_config(self, **changes):
        (self.root / "config.json").write_text(json.dumps([self.config | changes]))

    def refuse(self, message):
        with self.assertRaisesRegex((ValueError, RuntimeError), message):
            arm64_smoke.verify(self.opts)
        self.assertFalse(self.opts.output.exists())
        self.assertFalse((self.root / "mounted").exists())

    def test_records_separate_user_mode_evidence_with_exact_native_output(self):
        arm64_smoke.verify(self.opts)
        record = json.loads(self.opts.output.read_text())
        self.assertEqual(record["mode"], "arm64-user-mode")
        self.assertEqual(record["source_sha"], SHA)
        self.assertEqual(record["image_platform_manifest"], ARM)
        self.assertEqual(record["emulator"]["sha256"], self.opts.emulator_sha256)
        for name in ("archive_run", "image_run"):
            self.assertEqual(record[name]["stdout"], PARITY + "\n")
            self.assertEqual(record[name]["exit"], 0)
        self.assertEqual(record["native_amd64_reference"], PARITY)
        self.assertFalse((self.root / "mounted").exists())

    def test_uses_verified_emulator_after_original_is_renamed(self):
        (self.root / "mode").write_text("rename-emulator")
        arm64_smoke.verify(self.opts)
        self.assertFalse(self.opts.emulator.exists())
        record = json.loads(self.opts.output.read_text())
        self.assertEqual(record["emulator"]["sha256"], self.opts.emulator_sha256)
        self.assertEqual(record["emulator"]["version"], "qemu-aarch64 version 10.fixture")
        for name in ("archive_run", "image_run"):
            self.assertEqual(record[name]["stdout"], PARITY + "\n")

    def test_rejects_platform_source_and_digest_mismatches_before_mount(self):
        for changes in ({"Architecture": "amd64"}, {"Labels": {"org.opencontainers.image.revision": "b" * 40}},
                        {"Digest": "sha256:" + "f" * 64}):
            with self.subTest(changes=changes):
                self.write_config(**changes)
                self.refuse("ARM64 image identity")

    def test_rejects_malformed_manifest_provenance(self):
        evidence = json.loads(self.opts.image_evidence.read_text())
        for change, diagnostic in (({"digest": "not-sha256"}, "invalid release image digest"),
                                   ({"source_sha": "b" * 40}, "another source")):
            with self.subTest(change=change):
                self.opts.image_evidence.write_text(json.dumps(evidence | change))
                self.refuse(diagnostic)

    def test_rejects_archive_checksum_mismatch(self):
        with self.opts.archive.open("ab") as archive:
            archive.write(b"trailing bytes")
        self.refuse("archive checksum")

    def test_rejects_an_invalid_image_binary(self):
        (self.root / "rootfs/usr/local/bin/noumena-server").write_bytes(b"ordinary text")
        self.refuse("binary format")

    def test_rejects_a_missing_or_different_emulator(self):
        emulator = self.opts.emulator
        self.opts.emulator = self.root / "missing"
        self.refuse("emulator")
        self.opts.emulator = emulator
        self.opts.emulator_sha256 = "0" * 64
        self.refuse("emulator")

    def test_rejects_missing_loader_and_output_mismatch(self):
        for mode, message in (("missing-loader", "loader"), ("mismatch", "parity")):
            with self.subTest(mode=mode):
                (self.root / "mode").write_text(mode)
                self.refuse(message)

    def test_limits_emulation_time(self):
        (self.root / "mode").write_text("timeout")
        self.opts.timeout = 1
        self.refuse("timed out")
