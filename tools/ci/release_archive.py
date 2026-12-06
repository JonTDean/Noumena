"""Create and inspect deterministic per-platform release archives."""
import gzip
import hashlib
import io
import json
from pathlib import Path
import shutil
import stat
import tarfile
import tempfile
import tomllib
import zipfile

from source import release_version

LINUX = ("linux-x86_64", "linux-aarch64-server")
NATIVE = ("windows-x86_64", "macos-aarch64")
BINARIES = {
    LINUX[0]: ("noumena-client", "noumena-mod", "noumena-server"),
    LINUX[1]: ("noumena-server",),
    NATIVE[0]: ("noumena-client.exe", "noumena-mod.exe"),
    NATIVE[1]: ("noumena-client", "noumena-mod"),
}
DOCS = ("LICENSE", "LICENSE-EXCEPTION.md", "LICENSES/MIT.txt", "LICENSES/Apache-2.0.txt", "README.md")
REPO = Path(__file__).resolve().parents[2]
IDENTITY = "release.json"
BASE = "content/base"


def stem(tag, platform):
    if platform not in BINARIES:
        raise ValueError("unsupported archive platform")
    return f"noumena-{release_version(tag)}-{platform}"


def archive_name(tag, platform):
    return stem(tag, platform) + (".zip" if platform == NATIVE[0] else ".tar.gz")


def digest(path):
    checksum = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            checksum.update(block)
    return checksum.hexdigest()


def identity(tag, sha, platform):
    return (json.dumps({"tag": tag, "source_sha": sha, "platform": platform}, sort_keys=True)
            + "\n").encode()


def check_binary(stream, name, platform):
    head = stream.read(64)
    if platform == NATIVE[0]:
        valid = False
        if len(head) == 64 and head.startswith(b"MZ"):
            stream.seek(int.from_bytes(head[60:64], "little"))
            valid = stream.read(6) == b"PE\x00\x00\x64\x86"
    elif platform == NATIVE[1]:
        valid = head.startswith(b"\xcf\xfa\xed\xfe\x0c\x00\x00\x01")
    else:
        machine = 62 if platform == LINUX[0] else 183
        valid = (head.startswith(b"\x7fELF\x02\x01")
                 and int.from_bytes(head[18:20], "little") == machine)
    if not valid:
        raise ValueError(f"unexpected {platform} binary format: {name}")


def write_archive(dest, prefix, platform, entries):
    if platform == NATIVE[0]:
        with zipfile.ZipFile(dest, "w", compression=zipfile.ZIP_DEFLATED) as archive:
            for name, src, size, mode in entries:
                member = zipfile.ZipInfo(f"{prefix}/{name}")
                member.create_system = 3
                member.external_attr = (stat.S_IFREG | mode) << 16
                member.compress_type = zipfile.ZIP_DEFLATED
                member.file_size = size
                with archive.open(member, "w") as out:
                    shutil.copyfileobj(src, out)
    else:
        with gzip.GzipFile(filename="", fileobj=dest, mode="wb", mtime=0) as compressed:
            with tarfile.open(fileobj=compressed, mode="w") as archive:
                for name, src, size, mode in entries:
                    member = tarfile.TarInfo(f"{prefix}/{name}")
                    member.mode = mode
                    member.size = size
                    archive.addfile(member, src)


def base_files():
    manifest = REPO / BASE / "package.toml"
    with manifest.open("rb") as stream:
        package = tomllib.load(stream)
    names = (
        "package.toml", *package.get("data", ()), *package.get("assets", ()),
        *(package[key] for key in ("server", "client") if key in package),
    )
    if len(set(names)) != len(names):
        raise ValueError("duplicate bundled package paths")
    for name in names:
        path = REPO / BASE
        for part in name.split("/"):
            if part in ("", ".", "..") or any(c in part for c in "\\:\0"):
                raise ValueError(f"invalid bundled package path: {name}")
            path /= part
            if path.is_symlink():
                raise ValueError(f"symlink in bundled package path: {name}")
        if not path.is_file():
            raise ValueError(f"invalid bundled package file: {name}")
    return {f"{BASE}/{name}" for name in names}


def pack(tag, sha, platform, binaries, dist):
    prefix = stem(tag, platform)
    paths = {name: binaries / name for name in BINARIES[platform]}
    paths.update({name: REPO / name for name in (*DOCS, *base_files())})

    def entries():
        for name, file in sorted(paths.items()):
            with file.open("rb") as src:
                mode = 0o644
                if name in BINARIES[platform]:
                    check_binary(src, name, platform)
                    src.seek(0)
                    mode = 0o755
                yield name, src, file.stat().st_size, mode
        data = identity(tag, sha, platform)
        yield IDENTITY, io.BytesIO(data), len(data), 0o644

    dist.mkdir(parents=True, exist_ok=True)
    dest = dist / archive_name(tag, platform)
    with tempfile.TemporaryDirectory(dir=dist) as staging:
        temporary = Path(staging) / dest.name
        with temporary.open("wb") as stream:
            write_archive(stream, prefix, platform, entries())
        temporary.replace(dest)
    return dest


def check_contents(members, opener, tag, sha, platform):
    prefix = stem(tag, platform)
    base = base_files()
    expected = sorted(f"{prefix}/{name}" for name in (*BINARIES[platform], *DOCS, *base, IDENTITY))
    if [name for name, _ in members] != expected:
        raise ValueError(f"unexpected contents in {prefix}")
    for name, size in members:
        if not size:
            raise ValueError(f"empty archive entry: {name}")
        with opener(name) as stream:
            relative = name.removeprefix(f"{prefix}/")
            if relative == IDENTITY:
                data = identity(tag, sha, platform)
                if size != len(data) or stream.read(len(data) + 1) != data:
                    raise ValueError(f"archive source or tag differs: {prefix}")
            elif relative in BINARIES[platform]:
                check_binary(stream, name, platform)
            elif relative in base or relative in DOCS:
                source = REPO / relative
                if size != source.stat().st_size or hashlib.file_digest(stream, "sha256").hexdigest() != digest(source):
                    raise ValueError(f"bundled source differs: {name}")


def inspect_archive(path, tag, sha, platform):
    if path.name != archive_name(tag, platform) or path.is_symlink():
        raise ValueError("unexpected archive filename")
    if platform == NATIVE[0]:
        with zipfile.ZipFile(path) as archive:
            members = archive.infolist()
            if any(not stat.S_ISREG(entry.external_attr >> 16) for entry in members):
                raise ValueError(f"non-file entry in {path.name}")
            check_contents([(m.filename, m.file_size) for m in members], archive.open, tag, sha,
                           platform)
            if archive.testzip():
                raise ValueError(f"corrupt ZIP entry in {path.name}")
    else:
        with gzip.open(path, "rb") as compressed:
            with tarfile.open(fileobj=compressed, mode="r:") as archive:
                members = archive.getmembers()
                if any(not m.isfile() for m in members):
                    raise ValueError(f"non-file entry in {path.name}")
                check_contents([(m.name, m.size) for m in members], archive.extractfile, tag, sha,
                               platform)
            # Tar ends before gzip validates its CRC and uncompressed size.
            while compressed.read(1024 * 1024):
                pass
