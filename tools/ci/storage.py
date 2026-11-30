"""Expire generated CI tags without deleting Harbor artifacts."""
import argparse
import base64
from datetime import datetime, timedelta, timezone
from http import HTTPStatus
from http.client import HTTPException, HTTPSConnection
import json
import os
from pathlib import Path
import re
import ssl
import sys
from urllib.parse import quote

REGISTRY = "registry.internal.obaven.org"
PROJECT = "/api/v2.0/projects/noumena/repositories"
PAGE_SIZE = 100
MAX_PAGES = 100
MAX_BODY = 4 * 1024 * 1024
RUN = r"[1-9][0-9]{0,19}-[1-9][0-9]{0,19}"
RETENTION = {
    "coverage": [(rf"{RUN}-coverage", 14)],
    "noumena-server": [
        (r"ci-[0-9a-f]{40}", 14),
        (rf"candidate-[0-9a-f]{{12}}-{RUN}-(?:main-image(?:-amd64)?|release-image(?:-amd64|-arm64)?)", 1),
    ],
}


def harbor():
    if os.environ.get("NOUMENA_REGISTRY") != REGISTRY:
        raise ValueError("unexpected Harbor registry")
    try:
        config_path = Path(os.environ["DOCKER_CONFIG"]) / "config.json"
        auth = json.loads(config_path.read_bytes())["auths"][REGISTRY]["auth"]
        user, separator, password = base64.b64decode(auth, validate=True).partition(b":")
        if not (user and separator and password):
            raise ValueError("incomplete Basic authentication")
    except (KeyError, OSError, TypeError, ValueError):
        raise ValueError("invalid Harbor Docker authentication config") from None

    context = ssl.create_default_context(cafile=os.environ["SSL_CERT_FILE"])

    def request(method, path):
        # A direct HTTPS connection does not follow redirects or proxy configuration.
        connection = HTTPSConnection(REGISTRY, context=context, timeout=20)
        try:
            connection.request(method, path, headers={"Authorization": f"Basic {auth}"})
            response = connection.getresponse()
            payload = None
            if method == "GET" and response.status == HTTPStatus.OK:
                body = response.read(MAX_BODY + 1)
                if len(body) > MAX_BODY:
                    raise ValueError("Harbor response exceeded size limit")
                payload = json.loads(body)
            return response.status, response.getheader("X-Total-Count"), payload
        finally:
            connection.close()

    return request


def inventory(request, path):
    expected = None
    for page in range(1, MAX_PAGES + 1):
        status, count, artifacts = request(
            "GET", f"{path}?page={page}&page_size={PAGE_SIZE}&with_tag=true&sort=id",
        )
        if status != HTTPStatus.OK:
            raise ValueError(f"Harbor artifact listing returned HTTP {status}")
        if not isinstance(count, str) or not re.fullmatch(r"[0-9]{1,10}", count):
            raise ValueError("missing or invalid Harbor pagination count")
        total = int(count)
        if expected is None:
            expected = total
        if artifacts is None and total == 0:
            artifacts = []
        previous = (page - 1) * PAGE_SIZE
        if (total != expected or total > MAX_PAGES * PAGE_SIZE or
                not isinstance(artifacts, list) or len(artifacts) != min(PAGE_SIZE, total - previous)):
            raise ValueError("inconsistent Harbor artifact pagination")
        yield from artifacts
        if previous + len(artifacts) == total:
            return


def tag_times(artifact):
    if not isinstance(artifact, dict):
        raise ValueError("malformed Harbor artifact")
    digest = artifact.get("digest")
    if not isinstance(digest, str) or not re.fullmatch(r"sha256:[0-9a-f]{64}", digest):
        raise ValueError("invalid Harbor artifact digest")
    tags = artifact.get("tags")
    if tags is None:
        tags = []
    if not isinstance(tags, list):
        raise ValueError("malformed Harbor tag list")
    times = {}
    for tag in tags:
        name = tag.get("name") if isinstance(tag, dict) else None
        if not isinstance(name, str) or not re.fullmatch(r"[\w][\w.-]{0,127}", name, re.ASCII) or name in times:
            raise ValueError("invalid or duplicate Harbor tag name")
        stamp = tag.get("push_time")
        if not isinstance(stamp, str) or not re.fullmatch(
            r"[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(?:\.[0-9]{1,9})?(?:Z|[+-][0-9]{2}:[0-9]{2})",
            stamp,
        ):
            raise ValueError("invalid Harbor tag push timestamp")
        try:
            pushed_at = datetime.fromisoformat(stamp)
        except ValueError:
            raise ValueError("invalid Harbor tag push timestamp") from None
        times[name] = (stamp, pushed_at)
    return digest, times


def prune(request, *, now, apply=False):
    expired = []
    for repo, rules in RETENTION.items():
        path = f"{PROJECT}/{quote(repo, safe='')}/artifacts"
        seen_digests, seen_tags = set(), set()
        for artifact in inventory(request, path):
            digest, times = tag_times(artifact)
            if digest in seen_digests or seen_tags.intersection(times):
                raise ValueError("duplicate artifact or tag in Harbor inventory")
            seen_digests.add(digest)
            seen_tags.update(times)
            for name, (stamp, pushed_at) in times.items():
                if any(re.fullmatch(pattern, name) and pushed_at < now - timedelta(days=days)
                       for pattern, days in rules):
                    expired.append((path, digest, name, stamp))

    deleted = 0
    if apply:
        for path, digest, name, stamp in expired:
            tag = quote(name, safe="")
            status, _, artifact = request("GET", f"{path}/{tag}?with_tag=true")
            if status == HTTPStatus.NOT_FOUND:
                continue
            if status != HTTPStatus.OK:
                raise ValueError(f"Harbor tag verification returned HTTP {status}")
            current, times = tag_times(artifact)
            if current != digest or name not in times or times[name][0] != stamp:
                continue
            # Use the observed digest to avoid deleting a tag moved to another artifact.
            reference = quote(digest, safe="")
            status, _, _ = request("DELETE", f"{path}/{reference}/tags/{tag}")
            if status == HTTPStatus.NOT_FOUND:
                continue
            if status != HTTPStatus.OK:
                raise ValueError(f"Harbor tag deletion returned HTTP {status}")
            deleted += 1
    return len(expired), deleted


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--apply", action="store_true", help="delete eligible tags after revalidation")
    args = parser.parse_args()
    try:
        eligible, deleted = prune(harbor(), now=datetime.now(timezone.utc), apply=args.apply)
    except (KeyError, OSError, HTTPException, ValueError):
        sys.exit("Harbor CI retention failed. Check registry configuration, permissions and API health.")
    mode = "apply" if args.apply else "dry run"
    print(f"Harbor CI retention ({mode}): {eligible} eligible tags, {deleted} deleted")


if __name__ == "__main__":
    main()
