"""Verify release parity in isolated QEMU ARM64 user mode using a local Podman image."""
import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
import tempfile

from release_archive import LINUX, check_binary, digest, inspect_archive, stem
from release_assets import image_identity
from source import release_version

PLATFORM = "linux/arm64"
SERVER = "/usr/local/bin/noumena-server"
LOADER = "/lib/ld-linux-aarch64.so.1"
QEMU = "/tmp/qemu-aarch64"
ARGS = ["--seed", "42", "--ticks", "600", "--unlimited", "--health-addr", "127.0.0.1:0"]


def command(label, args, timeout):
    try:
        result = subprocess.run(args, timeout=timeout, capture_output=True,
                                env=os.environ | {"LC_ALL": "C"})
    except subprocess.TimeoutExpired:
        raise RuntimeError(f"{label} timed out after {timeout}s") from None
    except OSError as exc:
        raise RuntimeError(f"{label} could not start: {exc}") from None
    if result.returncode:
        detail = result.stderr.decode(errors="replace").strip()[-2000:]
        raise RuntimeError(f"{label} failed with exit {result.returncode}: {detail}")
    return result.stdout


def inputs(opts, scratch):
    manifest = json.loads(opts.release_manifest.read_bytes())
    tag, sha = manifest["tag"], manifest["source_sha"]
    release_version(tag)
    if not re.fullmatch(r"[0-9a-f]{40}", sha):
        raise ValueError("invalid release source commit")
    # Keep the native reference and its validated identity in the same snapshot.
    if opts.image_evidence.is_symlink():
        raise ValueError("unexpected symlink for release image evidence")
    snapshot = scratch / "image.json"
    snapshot.write_bytes(opts.image_evidence.read_bytes())
    image = image_identity(snapshot, tag, sha)
    if manifest["image"] != image:
        raise ValueError("release and native image evidence name different image digests")
    if opts.archive.is_symlink():
        raise ValueError("unexpected symlink for the ARM64 archive")
    archive = scratch / opts.archive.name
    shutil.copyfile(opts.archive, archive)
    checksum = digest(archive)
    if manifest["archives"].get(archive.name) != checksum:
        raise ValueError("ARM64 archive checksum differs from the release manifest")
    inspect_archive(archive, tag, sha, LINUX[1])
    native = json.loads(snapshot.read_bytes())["parity"]
    return tag, sha, image, native, archive, checksum


def snapshot_emulator(opts, scratch):
    if (not re.fullmatch(r"[0-9a-f]{64}", opts.emulator_sha256)
            or opts.emulator.is_symlink() or not opts.emulator.is_file()
            or not os.access(opts.emulator, os.X_OK)):
        raise ValueError("missing emulator or invalid emulator checksum")
    if not opts.emulator_provenance.strip():
        raise ValueError("emulator provenance is required")
    emulator = scratch / "qemu-aarch64"
    shutil.copyfile(opts.emulator, emulator)
    if digest(emulator) != opts.emulator_sha256:
        raise ValueError("emulator checksum mismatch")
    emulator.chmod(0o555)
    return emulator


def check_image(ref, platform_digest, sha):
    info = ["podman", "info", "--format", "{{.Host.Security.Rootless}}"]
    if command("rootless Podman", info, 30).strip() != b"true":
        raise ValueError("run ARM64 smoke within rootless podman unshare")
    image, = json.loads(command("inspect ARM64 image", ["podman", "image", "inspect", ref], 30))
    if (image.get("Digest") != platform_digest or image.get("Architecture") != "arm64"
            or image.get("Os") != "linux"
            or (image.get("Labels") or {}).get("org.opencontainers.image.revision") != sha):
        raise ValueError("ARM64 image identity differs from the verified release")


def run_server(sandbox, host_path, guest_path, native, timeout):
    with host_path.open("rb") as binary:
        check_binary(binary, guest_path, LINUX[1])
    headers = command("read ARM64 ELF headers", ["readelf", "-W", "-l", host_path], 15)
    if f"[Requesting program interpreter: {LOADER}]".encode() not in headers:
        raise ValueError("unexpected ARM64 ELF loader")
    command("resolve ARM64 loader and libraries",
            [*sandbox, "--", QEMU, "-L", "/", LOADER, "--list", guest_path], 30)
    args = [QEMU, "-L", "/", guest_path, *ARGS]
    stdout = command("ARM64 user-mode server", [*sandbox, "--", *args], timeout)
    if stdout != (native + "\n").encode():
        raise RuntimeError(f"ARM64 parity differed for {guest_path}")
    return {"command": args, "exit": 0, "stdout": stdout.decode(), "binary_sha256": digest(host_path)}


def verify(opts):
    if not 1 <= opts.timeout <= 600:
        raise ValueError("emulation timeout must be between 1 and 600 seconds")
    if opts.output.exists() or opts.output.is_symlink():
        raise ValueError("ARM64 evidence output already exists")
    with tempfile.TemporaryDirectory(prefix="noumena-arm64-smoke-") as temp:
        scratch = Path(temp)
        tag, sha, image, native, archive_path, archive_checksum = inputs(opts, scratch)
        emulator = snapshot_emulator(opts, scratch)
        platform_digest = image["platforms"][PLATFORM]
        ref = f"{image['repository']}@{platform_digest}"
        check_image(ref, platform_digest, sha)
        version = command("emulator version", [emulator, "--version"], 10)
        version = version.decode().partition("\n")[0]
        if not version.startswith("qemu-aarch64 version "):
            raise ValueError("expected a qemu-aarch64 emulator")

        # Extract only the validated archive's regular server file.
        archived = scratch / "noumena-server"
        member = f"{stem(tag, LINUX[1])}/noumena-server"
        with tarfile.open(archive_path, "r:gz") as archive:
            with archive.extractfile(member) as source, archived.open("xb") as destination:
                shutil.copyfileobj(source, destination)
        archived.chmod(0o755)

        # Podman mounts the exact local manifest's merged OCI filesystem, including
        # layer whiteouts. Inside bwrap the guest sees no workstation files or network.
        mount_args = ["podman", "image"]
        rootfs = Path(command("mount ARM64 image", [*mount_args, "mount", ref], 60).decode().strip())
        try:
            image_binary = (rootfs / SERVER.lstrip("/")).resolve(strict=True)
            if not rootfs.is_absolute() or not image_binary.is_relative_to(rootfs.resolve()):
                raise ValueError("image server path escapes the mounted rootfs")
            sandbox = ["bwrap", "--unshare-all", "--new-session", "--die-with-parent", "--clearenv",
                       "--uid", "65532", "--gid", "65532", "--cap-drop", "ALL",
                       "--ro-bind", rootfs, "/", "--proc", "/proc", "--dev", "/dev",
                       "--tmpfs", "/tmp", "--chdir", "/tmp",
                       "--ro-bind", emulator, QEMU]
            archive_guest = "/tmp/noumena-archive-server"
            archive_run = run_server([*sandbox, "--ro-bind", archived, archive_guest],
                                     archived, archive_guest, native, opts.timeout)
            image_run = run_server(sandbox, image_binary, SERVER, native, opts.timeout)
        finally:
            command("unmount ARM64 image", [*mount_args, "unmount", ref], 30)

        record = {
            "mode": "arm64-user-mode", "source_sha": sha, "tag": tag,
            "image_platform_manifest": platform_digest, "image_index": image["digest"],
            "rootfs_source": ref, "archive": archive_path.name, "archive_sha256": archive_checksum,
            "emulator": {"version": version, "sha256": opts.emulator_sha256,
                         "provenance": opts.emulator_provenance},
            "native_amd64_reference": native, "archive_run": archive_run, "image_run": image_run,
        }
        with opts.output.open("x") as output:
            json.dump(record, output, sort_keys=True, indent=2)
            output.write("\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__, epilog=(
        "Pull the exact ARM64 manifest separately. Run this helper with podman unshare."
    ))
    for name in ("archive", "release-manifest", "image-evidence", "emulator", "output"):
        parser.add_argument(f"--{name}", type=Path, required=True)
    parser.add_argument("--emulator-sha256", required=True)
    parser.add_argument("--emulator-provenance", required=True)
    parser.add_argument("--timeout", type=int, default=120, help="seconds per emulated server run")
    opts = parser.parse_args()
    try:
        verify(opts)
    except (OSError, ValueError, RuntimeError, KeyError, TypeError, tarfile.TarError) as exc:
        parser.exit(1, f"arm64 smoke: {exc}\n")
    print(f"ARM64 user-mode parity passed: {opts.output}")


if __name__ == "__main__":
    main()
