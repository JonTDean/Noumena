"""Resolve and verify an immutable multi-platform server image."""
import json
import re
import subprocess


def check_digest(value):
    digest = value.decode().strip()
    if not re.fullmatch(r"sha256:[0-9a-f]{64}", digest):
        raise ValueError(f"invalid registry digest {digest!r}")
    return digest


def tag_digest(crane, ref):
    try:
        return check_digest(crane("digest", ref))
    except subprocess.CalledProcessError as exc:
        # Harbor reports absent artifacts with its own NOT_FOUND error code.
        missing = (rb"\b(?:MANIFEST_UNKNOWN|NAME_UNKNOWN)\b|"
                   rb"\bNOT_FOUND: artifact [^\r\n]+ not found(?:\r?\n|$)")
        if re.search(missing, exc.stderr or b""):
            return None
        if exc.stderr:
            print(exc.stderr.decode(errors="replace").strip())
        raise


def check_platform(crane, ref, platform, sha):
    config = json.loads(crane("config", ref))
    if (config["os"] + "/" + config["architecture"] != platform
            or config["config"]["Labels"]["org.opencontainers.image.revision"] != sha):
        raise ValueError(f"image metadata mismatch: {ref}")


def verify_index(crane, repo, digest, platforms, sha):
    index = json.loads(crane("manifest", f"{repo}@{digest}"))
    manifests = index["manifests"]
    indexed = {}
    for manifest in manifests:
        target = manifest["platform"]
        platform = target["os"] + "/" + target["architecture"]
        if platform not in platforms or platform in indexed:
            raise ValueError("image index has an unexpected or repeated platform")
        indexed[platform] = check_digest(manifest["digest"].encode())
    if set(indexed) != set(platforms) or len({digest, *indexed.values()}) != len(indexed) + 1:
        raise ValueError("image index lacks the required unique platform manifests")
    for platform, child in indexed.items():
        check_platform(crane, f"{repo}@{child}", platform, sha)
    return indexed


def publish_index(crane, repo, tag, digest, *, before_promotion=None):
    current = tag_digest(crane, f"{repo}:{tag}")
    if current is not None and current != digest:
        raise ValueError(f"image tag {repo}:{tag} points to another index")
    if before_promotion is not None:
        before_promotion()
    if current is None:
        crane("tag", f"{repo}@{digest}", tag)
    if check_digest(crane("digest", f"{repo}:{tag}")) != digest:
        raise ValueError(f"promotion verification failed: {repo}:{tag}")
