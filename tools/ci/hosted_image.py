"""Build and verify the optional GHCR release image without homelab services."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess

from github_release import check_repository, selected_tag_object, verify_tag
from image import PARITY, record_image
from image_index import check_digest, check_platform, publish_index, tag_digest, verify_index
from release_assets import GHCR_REPOSITORY
from source import release_image_tag, release_version, source

PLATFORMS = ("linux/amd64", "linux/arm64")


def crane(*args):
    return subprocess.check_output(["crane", *args], stderr=subprocess.PIPE, timeout=60)


def build(repo, candidate, sha, out):
    manifests = {}
    for platform in PLATFORMS:
        arch = platform.split("/")[1]
        tag = f"{candidate}-{arch}"
        metadata = out / f"buildx-{arch}.json"
        subprocess.run(["docker", "buildx", "build", "--platform", platform,
                        "--provenance=false", "--sbom=false",
                        "--build-arg", "CARGO_BUILD_JOBS",
                        "--file", "deploy/docker/Dockerfile.server", "--metadata-file", str(metadata),
                        "--label", f"org.opencontainers.image.revision={sha}",
                        "--label", "org.opencontainers.image.source=https://github.com/JonTDean/Noumena",
                        "--tag", tag, "--push", "."], check=True)
        digest = check_digest(json.loads(metadata.read_text())["containerimage.digest"].encode())
        if check_digest(crane("digest", tag)) != digest:
            raise ValueError("published candidate differs from the BuildKit result")
        check_platform(crane, f"{repo}@{digest}", platform, sha)
        manifests[platform] = digest
    crane("index", "append", "--tag", candidate,
          "--manifest", f"{repo}@{manifests[PLATFORMS[0]]}",
          "--manifest", f"{repo}@{manifests[PLATFORMS[1]]}")
    return check_digest(crane("digest", candidate)), manifests


def smoke(ref):
    subprocess.run(["docker", "pull", "--platform", "linux/amd64", ref], check=True)
    expected = subprocess.check_output(["cargo", "run", "-q", "--locked", "-p",
                                        "noumena_server", "--", *PARITY], timeout=2400)
    actual = subprocess.check_output(["docker", "run", "--rm", ref, *PARITY,
                                      "--health-addr", "127.0.0.1:0"], timeout=120)
    if actual != expected or not re.fullmatch(rb"tick=600 hash=[0-9a-f]{16}\n", actual):
        raise ValueError(f"image parity failed: host={expected!r}, image={actual!r}")
    stop = subprocess.check_output(["bash", "tools/container-stop-check.sh", "docker", ref],
                                   text=True, timeout=30)
    print(stop, end="")
    ms = int(re.fullmatch(r"stop-check: ok \(stopped in ([0-9]+) ms; tick=[0-9]+ hash=[0-9a-f]{16}\)\n",
                          stop)[1])
    return {"parity": actual.decode().strip(), "stop_ms": ms}


def run(out):
    check_repository()
    sha = source()
    tag = os.environ["GITHUB_REF_NAME"]
    tag_object = selected_tag_object(tag, sha)
    verify_tag(tag, tag_object)
    version = release_version(tag)
    destination = release_image_tag(tag)
    repo = GHCR_REPOSITORY
    run_label = f"{os.environ['GITHUB_RUN_ID']}-{os.environ['GITHUB_RUN_ATTEMPT']}"
    candidate = f"{repo}:candidate-{sha[:12]}-{run_label}"
    out.mkdir(parents=True, exist_ok=False)
    existing = tag_digest(crane, f"{repo}:{destination}")
    digest, built = (existing, None) if existing else build(repo, candidate, sha, out)
    indexed = verify_index(crane, repo, digest, PLATFORMS, sha)
    if built is not None and indexed != built:
        raise ValueError("candidate index differs from the BuildKit results")
    result = smoke(f"{repo}@{indexed['linux/amd64']}")
    publish_index(crane, repo, destination, digest, before_promotion=lambda: verify_tag(tag, tag_object))
    record_image(out / "image.json", sha, repo, version, digest, indexed, result,
                 registry_tag=destination)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path)
    run(parser.parse_args().out)
