"""Authenticated requests limited to Noumena's canonical Gitea origin."""
import base64
from contextlib import contextmanager
import hashlib
from http.client import HTTPException, HTTPSConnection
import json
import os
from pathlib import Path
import re
from urllib.parse import quote

HOST = "git.obaven.org"
REPO = "jdean/Noumena"
API = f"/api/v1/repos/{REPO}"
MAX_JSON = 2 * 1024 * 1024


def token(name):
    value = os.environ.get(name, "")
    filename = os.environ.get(name + "_FILE")
    if filename:
        if value:
            raise ValueError(f"set only one of {name} and {name}_FILE")
        try:
            with Path(filename).open("rb") as stream:
                value = stream.read(1025).decode("ascii").strip()
        except (OSError, UnicodeDecodeError):
            raise ValueError(f"cannot read {name}_FILE") from None
    if ":" in value or not re.fullmatch(r"[\x21-\x7e]{1,512}", value):
        raise ValueError(f"missing or invalid {name} credential")
    return value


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


class Gitea:
    def __init__(self, credential):
        self._credential = credential

    @contextmanager
    def response(self, method, path, headers, body=None):
        connection = HTTPSConnection(HOST, timeout=120)
        try:
            connection.request(method, path, body=body, headers=headers)
            yield connection.getresponse()
        except (HTTPException, OSError) as exc:
            raise OSError(f"Gitea {method} transport failed ({type(exc).__name__})") from None
        finally:
            connection.close()

    def api(self, method, path, *, data=None, missing=False, upload=None):
        headers = {"Accept": "application/json", "Authorization": f"token {self._credential}"}
        body = None
        if data is not None:
            headers["Content-Type"] = "application/json"
            body = json.dumps(data).encode()
        if upload is not None:
            headers.update({"Content-Type": "application/octet-stream",
                            "Content-Length": str(os.fstat(upload.fileno()).st_size)})
            body = upload
        with self.response(method, API + path, headers, body) as response:
            if missing and response.status == 404:
                return None
            if response.status != (201 if method == "POST" else 200):
                raise ValueError(f"Gitea {method} returned HTTP {response.status}")
            raw = response.read(MAX_JSON + 1)
            if len(raw) > MAX_JSON:
                raise ValueError("Gitea JSON response exceeded size limit")
            try:
                return json.loads(raw)
            except ValueError:
                raise ValueError("Gitea returned invalid JSON") from None

    def upload(self, release, path):
        endpoint = f"/releases/{release}/assets?name={quote(path.name, safe='')}"
        with path.open("rb") as stream:
            self.api("POST", endpoint, upload=stream)

    def asset_digest(self, asset, size, *, tag):
        location = asset.get("browser_download_url")
        if not isinstance(location, str):
            raise ValueError("missing Gitea asset download URL")
        name = quote(asset["name"], safe="")
        path = f"/{REPO}/releases/download/{quote(tag, safe='')}/{name}"
        if location != f"https://{HOST}{path}":
            attachment = re.fullmatch(rf"https://{re.escape(HOST)}(/attachments/[A-Za-z0-9-]+)", location)
            if attachment is None:
                raise ValueError("unexpected Gitea asset download URL")
            path = attachment[1]
        basic = base64.b64encode(f"{self._credential}:x-oauth-basic".encode()).decode()
        headers = {"Authorization": f"Basic {basic}", "Accept-Encoding": "identity"}
        with self.response("GET", path, headers) as response:
            if response.status != 200:
                raise ValueError(f"Gitea asset download returned HTTP {response.status}")
            result = hashlib.sha256()
            remaining = size
            while remaining:
                block = response.read(min(remaining, 1024 * 1024))
                if not block:
                    raise ValueError("incomplete Gitea asset download")
                result.update(block)
                remaining -= len(block)
            if response.read(1):
                raise ValueError("Gitea asset download exceeds expected size")
            return result.hexdigest()
