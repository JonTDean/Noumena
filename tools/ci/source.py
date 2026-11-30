"""Check the immutable source selected by a CI workflow."""
import argparse
import os
import re
import subprocess

NUMBER = r"(?:0|[1-9][0-9]*)"
PRERELEASE = r"(?:0|[1-9][0-9]*|[0-9A-Za-z-]*[A-Za-z-][0-9A-Za-z-]*)"
RELEASE_TAG = re.compile(
    rf"v{NUMBER}\.{NUMBER}\.{NUMBER}(?:-{PRERELEASE}(?:\.{PRERELEASE})*)?"
    r"(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?"
)


def git(*args):
    return subprocess.check_output(["git", "--no-replace-objects", *args], text=True).strip()


def release_version(tag):
    if len(tag) > 129 or not RELEASE_TAG.fullmatch(tag):
        raise ValueError("expected a v-prefixed SemVer release tag (at most 129 characters)")
    return tag[1:]


def release_image_tag(tag):
    # OCI excludes '+', while SemVer excludes '_': this encoding is reversible.
    return release_version(tag).replace("+", "_")


def is_prerelease(tag):
    return "-" in release_version(tag).split("+", 1)[0]


def matches_woodpecker_tag(event_sha, head):
    # Older Woodpecker versions report the raw annotated tag OID for Gitea tag events.
    tag = os.environ.get("CI_COMMIT_TAG", "")
    ref = f"refs/tags/{tag}"
    if os.environ.get("CI_PIPELINE_EVENT") != "tag" or os.environ.get("CI_COMMIT_REF") != ref:
        return False
    try:
        return release_tag_object(tag, head) == event_sha
    except ValueError:
        return False


def source():
    if git("status", "--porcelain", "--untracked-files=normal"):
        raise ValueError("build requires a clean checkout")
    sha = git("rev-parse", "HEAD")
    if not re.fullmatch(r"[0-9a-f]{40}", sha) or os.environ.get("SOURCE_SHA") != sha:
        raise ValueError("SOURCE_SHA must equal the full checkout commit")
    if os.environ.get("GITHUB_SHA", sha) != sha:
        raise ValueError("GITHUB_SHA differs from checkout")
    woodpecker = os.environ.get("CI_COMMIT_SHA", sha)
    if woodpecker != sha and not matches_woodpecker_tag(woodpecker, sha):
        raise ValueError("CI_COMMIT_SHA differs from checkout")
    return sha


def release_tag_object(tag, sha):
    release_version(tag)
    for key, expected in (
        ("CI_COMMIT_TAG", tag), ("GITHUB_REF", f"refs/tags/{tag}")
    ):
        if key in os.environ and os.environ[key] != expected:
            raise ValueError(f"{key} differs from release tag")
    try:
        raw = git("rev-parse", "--verify", f"refs/tags/{tag}")
        tagged = git("rev-parse", "--verify", f"{raw}^{{commit}}")
    except subprocess.CalledProcessError:
        raise ValueError(f"release tag {tag} is missing or does not point to a commit") from None
    if tagged != sha:
        raise ValueError(f"release tag {tag} differs from checkout")
    return raw


def tag_source(tag, sha):
    release_tag_object(tag, sha)
    return sha


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tag")
    opts = parser.parse_args()
    try:
        sha = source()
        print(tag_source(opts.tag, sha) if opts.tag else sha)
    except (OSError, ValueError, subprocess.CalledProcessError) as exc:
        parser.exit(1, f"source: {exc}\n")


if __name__ == "__main__":
    main()
