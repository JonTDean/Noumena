"""Build a fresh platform archive for the explicitly dispatched GitHub tag."""
import argparse
import os
from pathlib import Path
import subprocess
import tempfile

from github_release import selected_tag_object
from release_archive import pack
from source import source

TARGETS = {
    "linux-x86_64": ("x86_64-unknown-linux-gnu", ("noumena_server", "noumena_client", "noumena_mod_cli")),
    "linux-aarch64-server": ("aarch64-unknown-linux-gnu", ("noumena_server",)),
    "windows-x86_64": ("x86_64-pc-windows-msvc", ("noumena_client", "noumena_mod_cli")),
    "macos-aarch64": ("aarch64-apple-darwin", ("noumena_client", "noumena_mod_cli")),
}


def build(platform, dist):
    sha = source()
    tag = os.environ["GITHUB_REF_NAME"]
    selected_tag_object(tag, sha)
    target, packages = TARGETS[platform]
    subprocess.run(["rustup", "target", "add", target], check=True)
    tool, cargo_target = ("zigbuild", target + ".2.28") if platform == "linux-aarch64-server" else ("build", target)
    dist.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=dist.parent.resolve(), prefix=f"{platform}-") as fresh:
        args = ["cargo", tool, "--release", "--locked", "--target", cargo_target]
        for package in packages:
            args.extend(["-p", package])
        subprocess.run(args, env=dict(os.environ, CARGO_TARGET_DIR=fresh), check=True)
        print(pack(tag, sha, platform, Path(fresh) / target / "release", dist))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("platform", choices=TARGETS)
    parser.add_argument("dist", type=Path)
    opts = parser.parse_args()
    build(opts.platform, opts.dist)
