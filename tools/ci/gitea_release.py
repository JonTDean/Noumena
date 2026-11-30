"""Publish a verified Noumena release to its canonical Gitea repository."""
import argparse
from pathlib import Path
import subprocess
import sys
import tarfile
import zipfile

sys.dont_write_bytecode = True

from gitea import Gitea, token
from release_assets import MANIFEST, release_arguments, verify
from source import release_tag_object, source


def verify_tag(api, tag, tag_object):
    refs = api.api("GET", f"/git/refs/tags/{tag}")
    if isinstance(refs, dict):
        refs = [refs]
    if not isinstance(refs, list) or any(not isinstance(ref, dict) for ref in refs):
        raise ValueError("invalid Gitea tag response")
    exact = [ref.get("object") for ref in refs if ref.get("ref") == f"refs/tags/{tag}"]
    if (len(exact) != 1 or not isinstance(exact[0], dict)
            or exact[0].get("type") not in ("commit", "tag") or exact[0].get("sha") != tag_object):
        raise ValueError("canonical Gitea tag differs from the checked-out tag")


def check_release(release, tag, sha, marker):
    if (not isinstance(release, dict) or type(release.get("id")) is not int
            or release["id"] <= 0 or type(release.get("draft")) is not bool):
        raise ValueError("invalid Gitea release response")
    body = release.get("body")
    if (release.get("tag_name") != tag or release.get("target_commitish") != sha
            or not isinstance(body, str) or body.split("\n", 1)[0] != marker):
        raise ValueError("existing Gitea release has a conflicting source, tag object, or manifest")


def check_assets(api, release, dist, assets):
    remote = release.get("assets")
    if not isinstance(remote, list):
        raise ValueError("invalid Gitea asset listing")
    found = set()
    ids = set()
    for asset in remote:
        if not isinstance(asset, dict) or type(asset.get("id")) is not int or asset["id"] <= 0:
            raise ValueError("invalid Gitea asset")
        name = asset.get("name")
        if not isinstance(name, str) or name in found or name not in assets or asset["id"] in ids:
            raise ValueError("Gitea release contains an unexpected or duplicate asset")
        size = (dist / name).stat().st_size
        if asset.get("size") != size or api.asset_digest(asset, size) != assets[name]:
            raise ValueError(f"conflicting Gitea asset checksum: {name}")
        found.add(name)
        ids.add(asset["id"])
    return set(assets) - found


def publish(api, tag, sha, tag_object, dist, assets, notes):
    verify_tag(api, tag, tag_object)
    marker = (f"<!-- noumena-release source={sha} tag-object={tag_object} "
              f"manifest-sha256={assets[MANIFEST]} -->")
    lookup = f"/releases/tags/{tag}"
    release = api.api("GET", lookup, missing=True)
    if release is None:
        # Send a draft only. If the response is lost, rerunning looks up the draft by tag.
        api.api("POST", "/releases", data={
            "tag_name": tag, "target_commitish": sha, "name": f"Noumena {tag}",
            "draft": True, "prerelease": "-" in tag, "body": f"{marker}\n\n{notes}",
        })
        release = api.api("GET", lookup)
    check_release(release, tag, sha, marker)
    missing = check_assets(api, release, dist, assets)
    rid = release["id"]
    if not release["draft"]:
        if missing:
            raise ValueError("published release is incomplete")
        return rid

    for name in sorted(missing):
        api.upload(rid, dist / name)
    ready = api.api("GET", lookup)
    check_release(ready, tag, sha, marker)
    if ready["id"] != rid or check_assets(api, ready, dist, assets):
        raise ValueError("Gitea draft changed or its uploads are incomplete")
    if ready["draft"]:
        verify_tag(api, tag, tag_object)
        api.api("PATCH", f"/releases/{rid}", data={"draft": False})
    published = api.api("GET", lookup)
    check_release(published, tag, sha, marker)
    if published["id"] != rid or published["draft"]:
        raise ValueError("Gitea did not publish the verified draft")
    verified_assets = {(a["id"], a["name"], a["size"]) for a in ready["assets"]}
    if (not isinstance(published.get("assets"), list)
            or len(published["assets"]) != len(ready["assets"])
            or verified_assets != {(a["id"], a["name"], a["size"]) for a in published["assets"]}):
        raise ValueError("Gitea release attachments changed during publication")
    return rid


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    release_arguments(parser)
    parser.add_argument("--notes", required=True, type=Path)
    opts = parser.parse_args()
    try:
        sha = source()
        tag_object = release_tag_object(opts.tag, sha)
        assets = verify(opts.tag, sha, opts.dist, opts.image, opts.native)
        api = Gitea(token("GITEA_RELEASE_TOKEN"))
        rid = publish(api, opts.tag, sha, tag_object, opts.dist, assets,
                      opts.notes.read_text(encoding="utf-8"))
    except (OSError, ValueError, subprocess.CalledProcessError, tarfile.TarError,
            zipfile.BadZipFile, EOFError) as exc:
        parser.exit(1, f"Gitea release: {exc}\n")
    print(f"Verified published Gitea release {rid} for {opts.tag} at {sha}")


if __name__ == "__main__":
    main()
