"""Package and validate a complete Noumena release."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tarfile
import tempfile
import zipfile

sys.dont_write_bytecode = True

from release_archive import BINARIES, LINUX, NATIVE, archive_name, digest, inspect_archive, pack
from source import release_image_tag, release_version, source, tag_source

MANIFEST = "release-manifest.json"
SUMS = "SHA256SUMS"
SERVER_REPOSITORY = "registry.internal.obaven.org/noumena/noumena-server"
GHCR_REPOSITORY = "ghcr.io/jontdean/noumena-server"
REPOSITORIES = {"harbor": SERVER_REPOSITORY, "ghcr": GHCR_REPOSITORY}
IMAGE_DIGEST = re.compile(r"sha256:[0-9a-f]{64}")
IMAGE_PLATFORMS = {"linux/amd64", "linux/arm64"}


def image_identity(path, tag, sha, registry="harbor"):
    if path.is_symlink():
        raise ValueError("unexpected symlink for release image evidence")
    data = json.loads(path.read_bytes())
    evidence = isinstance(data, dict) and data.get("source_sha") == sha
    if not evidence or data.get("tag") != release_version(tag):
        raise ValueError("release image evidence names another source or tag")
    if data.get("registry_tag", data.get("tag")) != release_image_tag(tag):
        raise ValueError("release image evidence names another registry tag")
    platforms = data.get("platforms")
    if (data.get("repository") != REPOSITORIES[registry]
            or not isinstance(platforms, dict) or set(platforms) != IMAGE_PLATFORMS
            or not re.fullmatch(r"tick=600 hash=[0-9a-f]{16}", str(data.get("parity")))
            or type(data.get("stop_ms")) is not int or not 0 <= data["stop_ms"] < 5000):
        raise ValueError("incomplete release image evidence")
    digests = (data.get("digest"), *platforms.values())
    if (any(not isinstance(value, str) or not IMAGE_DIGEST.fullmatch(value) for value in digests)
            or len(set(digests)) != len(digests)):
        raise ValueError("invalid release image digest")
    return {key: data[key] for key in ("repository", "digest", "platforms")}


def expected(tag, sha, dist, image, native, registry="harbor"):
    if len(set(native)) != len(native) or not set(native).issubset(NATIVE):
        raise ValueError("invalid optional native release platforms")
    archives = {archive_name(tag, platform): platform for platform in (*LINUX, *native)}
    actual = {p.name for p in dist.iterdir()}
    missing = archives.keys() - actual
    extra = actual - archives.keys() - {MANIFEST, SUMS}
    if missing:
        raise ValueError("missing release archives: " + ", ".join(sorted(missing)))
    if extra:
        raise ValueError("unexpected release files: " + ", ".join(sorted(extra)))

    server = image_identity(image, tag, sha, registry)
    hashes = {}
    for name, platform in archives.items():
        path = dist / name
        if not path.is_file():
            raise ValueError(f"release archive is not a file: {name}")
        inspect_archive(path, tag, sha, platform)
        hashes[name] = digest(path)
    return {"tag": tag, "source_sha": sha, "archives": hashes, "image": server}


def checksums(manifest):
    return "".join(f"{sha}  {name}\n" for name, sha in sorted(manifest["archives"].items())).encode()


def metadata(manifest):
    return {
        MANIFEST: (json.dumps(manifest, sort_keys=True, indent=2) + "\n").encode(),
        SUMS: checksums(manifest),
    }


def prepare(tag, sha, dist, image, native, registry="harbor"):
    manifest = expected(tag, sha, dist, image, native, registry)
    with tempfile.TemporaryDirectory(dir=dist) as staging:
        for name, data in metadata(manifest).items():
            path = Path(staging) / name
            path.write_bytes(data)
            path.replace(dist / name)
    return manifest


def verify(tag, sha, dist, image, native, registry="harbor"):
    manifest = expected(tag, sha, dist, image, native, registry)
    assets = manifest["archives"].copy()
    for name, data in metadata(manifest).items():
        path = dist / name
        if (path.is_symlink() or not path.is_file() or path.stat().st_size != len(data)
                or path.read_bytes() != data):
            raise ValueError(f"{name} differs from the verified release data")
        assets[name] = hashlib.sha256(data).hexdigest()
    return assets


def release_arguments(parser):
    parser.add_argument("--tag", required=True)
    parser.add_argument("--dist", required=True, type=Path)
    parser.add_argument("--image", required=True, type=Path)
    parser.add_argument("--native", action="append", choices=NATIVE, default=[])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    package = commands.add_parser("pack")
    package.add_argument("--tag", required=True)
    package.add_argument("--platform", required=True, choices=BINARIES)
    package.add_argument("--binaries", required=True, type=Path)
    package.add_argument("--dist", required=True, type=Path)
    for name in ("manifest", "check"):
        command = commands.add_parser(name)
        release_arguments(command)
        command.add_argument("--registry", choices=REPOSITORIES, default="harbor")
    opts = parser.parse_args()
    try:
        sha = tag_source(opts.tag, source())
        if opts.action == "pack":
            print(pack(opts.tag, sha, opts.platform, opts.binaries, opts.dist))
        else:
            action = prepare if opts.action == "manifest" else verify
            action(opts.tag, sha, opts.dist, opts.image, opts.native, opts.registry)
    except (OSError, ValueError, subprocess.CalledProcessError, tarfile.TarError,
            zipfile.BadZipFile, EOFError) as exc:
        parser.exit(1, f"release assets: {exc}\n")


if __name__ == "__main__":
    main()
