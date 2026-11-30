"""Reconcile an explicitly selected GitHub release against verified outputs."""
import argparse
from http.client import HTTPSConnection
import json
import os
from pathlib import Path
import subprocess
from urllib.parse import quote

from release_assets import MANIFEST, release_arguments, verify
from source import is_prerelease, release_tag_object, source

REPO = "JonTDean/Noumena"
ENDPOINT = f"repos/{REPO}"


def check_repository():
    if os.environ.get("GITHUB_REPOSITORY", "").lower() != REPO.lower():
        raise ValueError("GitHub publication requires the Noumena export repository")


def selected_tag_object(tag, sha):
    tag_object = release_tag_object(tag, sha)
    if tag_object != os.environ.get("NOUMENA_RELEASE_TAG_OBJECT"):
        raise ValueError("the GitHub tag object changed after the release gate")
    return tag_object


def api(path, *, pages=False, method="GET", data=None):
    args = ["gh", "api", "--hostname", "github.com", "--method", method, f"{ENDPOINT}/{path}"]
    if pages:
        args.extend(["--paginate", "--slurp"])
    if data is not None:
        args.extend(["--input", "-"])
    response = subprocess.run(args, input=json.dumps(data).encode() if data is not None else None,
                              stdout=subprocess.PIPE, check=True, timeout=120)
    parsed = json.loads(response.stdout)
    return [item for page in parsed for item in page] if pages else parsed


def verify_tag(tag, tag_object):
    ref = api(f"git/ref/tags/{quote(tag, safe='')}")
    if (ref["ref"] != f"refs/tags/{tag}" or ref["object"]["type"] not in ("commit", "tag")
            or ref["object"]["sha"] != tag_object):
        raise ValueError("GitHub tag differs from the checked-out tag object")


def lookup(tag):
    matches = [r for r in api("releases?per_page=100", pages=True) if r["tag_name"] == tag]
    if len(matches) > 1:
        raise ValueError("multiple GitHub releases match the selected tag")
    return matches[0] if matches else None


def check_release(release, tag, marker):
    if (not isinstance(release, dict) or type(release.get("id")) is not int or release["id"] <= 0
            or type(release.get("draft")) is not bool or release.get("tag_name") != tag
            or not isinstance(release.get("body"), str) or release["body"].split("\n", 1)[0] != marker):
        raise ValueError("GitHub release has a conflicting source, tag object, or manifest")
    return release["id"]


def check_assets(release_id, dist, assets):
    found = set()
    ids = set()
    for asset in api(f"releases/{release_id}/assets?per_page=100", pages=True):
        name = asset.get("name")
        asset_id = asset.get("id")
        if (not isinstance(name, str) or name not in assets or name in found
                or type(asset_id) is not int or asset_id <= 0 or asset_id in ids):
            raise ValueError("GitHub release contains an unexpected or duplicate asset")
        if (asset.get("state") != "uploaded" or asset.get("size") != (dist / name).stat().st_size
                or asset.get("digest") != f"sha256:{assets[name]}"):
            raise ValueError(f"conflicting GitHub asset checksum: {name}")
        found.add(name)
        ids.add(asset_id)
    return set(assets) - found


def upload(release_id, path):
    endpoint = f"/{ENDPOINT}/releases/{release_id}/assets?name={quote(path.name)}"
    conn = HTTPSConnection("uploads.github.com", timeout=120)
    try:
        with path.open("rb") as body:
            conn.request("POST", endpoint, body, {
                "Authorization": "Bearer " + os.environ["GH_TOKEN"],
                "X-GitHub-Api-Version": "2022-11-28",
                "User-Agent": "noumena-release",
                "Content-Type": "application/octet-stream",
                "Content-Length": str(os.fstat(body.fileno()).st_size),
            })
        status = conn.getresponse().status
        if status != 201:
            raise ValueError(f"GitHub asset upload returned HTTP {status} for {path.name}")
    finally:
        conn.close()


def publish(tag, sha, tag_object, dist, assets, notes):
    verify_tag(tag, tag_object)
    marker = (f"<!-- noumena-release source={sha} tag-object={tag_object} "
              f"manifest-sha256={assets[MANIFEST]} -->")
    release = lookup(tag)
    if release is None:
        api("releases", method="POST", data={
            "tag_name": tag, "target_commitish": sha, "name": f"Noumena {tag}",
            "draft": True, "prerelease": is_prerelease(tag), "body": f"{marker}\n\n{notes}",
        })
        release = lookup(tag)
    release_id = check_release(release, tag, marker)
    missing = check_assets(release_id, dist, assets)
    if not release["draft"]:
        if missing:
            raise ValueError("published GitHub release is incomplete")
        return release_id

    for name in sorted(missing):
        upload(release_id, dist / name)
    current = api(f"releases/{release_id}")
    if check_release(current, tag, marker) != release_id or check_assets(release_id, dist, assets):
        raise ValueError("GitHub draft changed or its uploads are incomplete")
    verify_tag(tag, tag_object)
    if current["draft"]:
        current = api(f"releases/{release_id}", method="PATCH", data={"draft": False})
    if (check_release(current, tag, marker) != release_id or current["draft"]
            or check_assets(release_id, dist, assets)):
        raise ValueError("GitHub did not publish the verified draft")
    return release_id


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    release_arguments(parser)
    parser.add_argument("--notes", required=True, type=Path)
    opts = parser.parse_args()
    check_repository()
    sha = source()
    tag_object = selected_tag_object(opts.tag, sha)
    assets = verify(opts.tag, sha, opts.dist, opts.image, opts.native, registry="ghcr")
    release_id = publish(opts.tag, sha, tag_object, opts.dist, assets,
                         opts.notes.read_text(encoding="utf-8"))
    print(f"Verified published GitHub release {release_id} for {opts.tag} at {sha}")
