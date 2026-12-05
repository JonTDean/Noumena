"""Run the pinned Git plugin adapter against a disposable authenticated HTTPS Git origin."""
import argparse
import base64
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import os
from pathlib import Path
import select
import socket
from socketserver import StreamRequestHandler, ThreadingTCPServer
import ssl
import subprocess
import tempfile
from threading import Thread
from urllib.parse import urlsplit

import yaml

HOST = "git.obaven.org"
URL = f"https://{HOST}/jdean/Noumena.git"
TOKEN = "fixture-only-clone-token"
STALE = "expired-fixture-oauth"
MISPLACED = "separately-mapped-fixture-token"
TAG = "v0.0.2-alpha.999"
ROOT = Path(__file__).resolve().parents[3]


def run(*command, **kwargs):
    return subprocess.run(command, capture_output=True, timeout=45, **kwargs)


def checked(*command, **kwargs):
    result = run(*command, **kwargs)
    if result.returncode:
        raise ValueError(f"{command[0]} failed: {result.stderr.decode()}")
    return result.stdout.decode().strip()


def git(directory, *args):
    return checked("git", "-C", directory, *args)


def repository(root):
    source = root / "source"
    git(root, "init", "-q", "-b", "main", str(source))
    git(source, "config", "user.name", "Clone fixture")
    git(source, "config", "user.email", "fixture@example.test")
    (source / "fixture.txt").write_text("shared source\n")
    git(source, "add", "fixture.txt")
    git(source, "commit", "-qm", "test: initial")
    initial = git(source, "rev-parse", "HEAD")
    git(source, "commit", "--allow-empty", "-qm", "test: main")
    main = git(source, "rev-parse", "HEAD")
    git(source, "tag", "-a", TAG, "-m", "fixture tag")
    git(source, "switch", "-qc", "staging")
    git(source, "commit", "--allow-empty", "-qm", "test: staging")
    staging = git(source, "rev-parse", "HEAD")
    git(source, "switch", "-qc", "feature", main)
    git(source, "commit", "--allow-empty", "-qm", "test: feature")
    feature = git(source, "rev-parse", "HEAD")
    origin = root / "jdean" / "Noumena.git"
    git(root, "clone", "-q", "--bare", str(source), str(origin))
    return initial, main, staging, feature, git(source, "rev-parse", f"refs/tags/{TAG}")


class GitHTTPS(BaseHTTPRequestHandler):
    def log_message(self, *_args):
        pass

    def do_GET(self):
        self.serve_git()

    def do_POST(self):
        self.serve_git()

    def serve_git(self):
        auth = base64.b64encode(f"noumena-clone:{TOKEN}".encode()).decode()
        self.server.requests += 1
        path = urlsplit(self.path)
        if path.path not in ("/jdean/Noumena.git/info/refs", "/jdean/Noumena.git/git-upload-pack"):
            self.send_error(404)
            return
        supplied = self.headers.get("Authorization")
        if supplied != f"Basic {auth}":
            if supplied:
                self.server.rejected += 1
            self.send_response(401)
            self.send_header("WWW-Authenticate", 'Basic realm="fixture"')
            self.send_header("Content-Length", "0")
            self.end_headers()
            return
        env = os.environ | {
            "GIT_PROJECT_ROOT": str(self.server.root), "GIT_HTTP_EXPORT_ALL": "1",
            "PATH_INFO": path.path, "QUERY_STRING": path.query, "REQUEST_METHOD": self.command,
            "CONTENT_TYPE": self.headers.get("Content-Type", ""),
            "HTTP_GIT_PROTOCOL": self.headers.get("Git-Protocol", ""),
        }
        request = self.rfile.read(int(self.headers.get("Content-Length", "0")))
        result = run("git", "http-backend", input=request, env=env, check=True)
        headers, body = result.stdout.split(b"\r\n\r\n", 1)
        headers = dict(line.decode().split(": ", 1) for line in headers.split(b"\r\n"))
        self.send_response(int(headers.pop("Status", "200").split()[0]))
        for name, value in headers.items():
            self.send_header(name, value)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


class LoopbackTunnel(StreamRequestHandler):
    """Tunnel only the canonical HTTPS endpoint to the local Git listener."""

    def handle(self):
        self.connection.settimeout(5)
        request = self.rfile.readline().split()
        if request[:2] != [b"CONNECT", f"{HOST}:443".encode()]:
            return
        while self.rfile.readline() not in (b"\r\n", b""):
            pass
        with socket.create_connection(("127.0.0.1", self.server.git_port), timeout=5) as origin:
            self.wfile.write(b"HTTP/1.1 200 Connection established\r\n\r\n")
            peers = {self.connection: origin, origin: self.connection}
            while ready := select.select(tuple(peers), [], [], 5)[0]:
                for source in ready:
                    data = source.recv(65536)
                    if not data:
                        return
                    peers[source].sendall(data)


def clone(image, root, workspace, port, event, sha, branch, settings, token=TOKEN):
    env = {
        "CI_WORKSPACE": "/work", "CI_REPO_CLONE_URL": URL, "CI_COMMIT_SHA": sha,
        "CI_PIPELINE_EVENT": event, "CI_COMMIT_BRANCH": branch,
        "CI_COMMIT_REF": f"refs/tags/{TAG}" if event == "tag" else f"refs/heads/{branch}",
        "CI_COMMIT_TARGET_BRANCH": "staging" if event == "pull_request" else "",
        "CI_NETRC_USERNAME": "expired-oauth-user", "CI_NETRC_MACHINE": HOST,
        "CI_NETRC_PASSWORD": STALE,
        "GIT_SSL_CAINFO": "/fixture-ca.pem",
        "https_proxy": f"http://127.0.0.1:{port}",
    }
    env.update({f"PLUGIN_{key.upper().replace('-', '_')}": str(value).lower()
                if isinstance(value, bool) else str(value) for key, value in settings.items()})
    if token is not None:
        env["PLUGIN_CLONE_TOKEN"] = token
    result = run(
        "podman", "run", "--rm", "--pull=never", "--userns=keep-id", "--user=1000:1000",
        "--network=host", "--http-proxy=false", "--add-host", f"{HOST}:127.0.0.1",
        "--cap-drop=ALL", "--security-opt=no-new-privileges",
        "-v", f"{workspace}:/work", "-v", f"{root / 'cert.pem'}:/fixture-ca.pem:ro",
        *(arg for key in env for arg in ("--env", key)), image,
        env=os.environ | env,
    )
    logs = result.stdout + result.stderr
    secrets = (TOKEN.encode(), STALE.encode(), MISPLACED.encode(), b"wrong-fixture-token")
    files = [path for path in workspace.rglob("*") if path.is_file() and not path.is_symlink()]
    if any(secret in logs for secret in secrets) or any(
            secret in path.read_bytes() for secret in secrets for path in files):
        raise ValueError("credential escaped into clone logs or the shared checkout")
    if (workspace / ".netrc").exists():
        raise ValueError("credential persisted in the shared workspace")
    return result.returncode, logs.decode()


def verify(image, root, server, proxy_port, revisions):
    port = proxy_port
    initial, main, staging, feature, tag = revisions
    variants = [
        ("ci", "push", feature, "feature"),
        ("ci", "manual", main, "main"),
        ("ci", "pull_request", feature, "staging"),
        ("dco", "pull_request", feature, "staging"),
        ("branch-dco", "push", feature, "feature"),
        ("nightly", "cron", main, "main"),
        ("release", "tag", main, "main"),
    ]
    for workflow, event, sha, branch in variants:
        workspace = root / f"{workflow}-{event}"
        workspace.mkdir()
        config = yaml.safe_load((ROOT / ".woodpecker" / f"{workflow}.yaml").read_text())
        for step in config["clone"]:
            settings = dict(step["settings"])
            settings.pop("clone_token", None)
            if settings.get("ref") == "${CI_COMMIT_REF}":
                settings["ref"] = f"refs/tags/{TAG}"
            code, logs = clone(image, root, workspace, port, event, sha, branch, settings)
            if code:
                raise ValueError(f"{workflow}/{event}/{step['name']} exited {code}\n{logs}")
        if git(workspace, "rev-parse", "HEAD") != sha:
            raise ValueError(f"{workflow}/{event} checked out the wrong commit")
        if git(workspace, "rev-parse", "--is-shallow-repository") != "false":
            raise ValueError(f"{workflow}/{event} produced a shallow repository")
        git(workspace, "merge-base", "--is-ancestor", initial, "HEAD")
        if git(workspace, "config", "--get", "remote.origin.url") != URL:
            raise ValueError("clone changed the persisted Git origin")
        if workflow in ("ci", "dco", "branch-dco"):
            if git(workspace, "rev-parse", "origin/main") != main:
                raise ValueError("main tracking ref is missing or stale")
        if event == "pull_request" and git(workspace, "rev-parse", "origin/staging") != staging:
            raise ValueError("PR target tracking ref is missing or stale")
        if event == "tag" and git(workspace, "rev-parse", f"refs/tags/{TAG}") != tag:
            raise ValueError("release did not preserve the annotated tag object")
        print(f"PASS {workflow}/{event}")
    missing = root / "missing"
    missing.mkdir()
    requests = server.requests
    code, logs = clone(image, root, missing, port, "push", feature, "feature",
                       {"home": "/tmp"}, token=None)
    if code == 0 or "clone token" not in logs or server.requests != requests:
        raise ValueError(f"missing credential must fail before network access: {logs}")
    print("PASS missing credential rejected")

    wrong = root / "wrong"
    wrong.mkdir()
    rejected = server.rejected
    code, logs = clone(image, root, wrong, port, "push", feature, "feature",
                       {"home": "/tmp"}, "wrong-fixture-token")
    if code == 0 or server.rejected <= rejected:
        raise ValueError(f"wrong credential must fail at the authenticated origin: {logs}")
    print("PASS wrong credential rejected")

    for label, setting, diagnostic in (("unexpected-setting", "branch", "unexpected clone setting"),
                                       ("invalid-ref", "ref", "invalid clone setting")):
        checkout = root / label
        checkout.mkdir()
        requests = server.requests
        code, logs = clone(image, root, checkout, port, "push", feature, "feature",
                           {"home": "/tmp", setting: MISPLACED})
        if code == 0 or diagnostic not in logs or server.requests != requests or any(checkout.iterdir()):
            raise ValueError(f"{label} must fail before Git or network access")
        print(f"PASS {label} credential mapping rejected")

    checkout = root / "ci-push"
    for key, value, diagnostic in (
            ("remote.origin.url", URL.replace("Noumena", "other"), "canonical origin"),
            ("include.path", "/tmp/fixture-extra-git-config", "unexpected Git configuration"),
    ):
        git(checkout, "config", key, value)
        requests = server.requests
        previous = git(checkout, "rev-parse", "HEAD")
        code, logs = clone(image, root, checkout, port, "push", feature, "feature", {"home": "/tmp"})
        if code == 0 or diagnostic not in logs or server.requests != requests:
            raise ValueError(f"reused checkout with {key} must fail before network access")
        if git(checkout, "rev-parse", "HEAD") != previous:
            raise ValueError("rejected checkout changed HEAD")
        git(checkout, "config", "--unset", key)
        git(checkout, "config", "remote.origin.url", URL)
        print(f"PASS reused checkout rejected for {key}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("image", help="locally available adapter image; no pulls")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="noumena-clone-") as directory:
        root = Path(directory)
        revisions = repository(root)
        checked("openssl", "req", "-x509", "-newkey", "rsa:2048", "-noenc", "-days", "1",
                "-subj", f"/CN={HOST}", "-addext", f"subjectAltName=DNS:{HOST}",
                "-keyout", root / "key.pem", "-out", root / "cert.pem")
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        context.load_cert_chain(root / "cert.pem", root / "key.pem")
        with ThreadingHTTPServer(("127.0.0.1", 0), GitHTTPS) as server:
            server.root = root
            server.requests = server.rejected = 0
            server.socket = context.wrap_socket(server.socket, server_side=True)
            with ThreadingTCPServer(("127.0.0.1", 0), LoopbackTunnel) as proxy:
                proxy.git_port = server.server_port
                threads = [Thread(target=listener.serve_forever, daemon=True) for listener in (server, proxy)]
                for thread in threads:
                    thread.start()
                try:
                    verify(args.image, root, server, proxy.server_address[1], revisions)
                finally:
                    server.shutdown()
                    proxy.shutdown()
                    for thread in threads:
                        thread.join()



if __name__ == "__main__":
    main()
