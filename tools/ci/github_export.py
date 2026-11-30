"""Export one explicit canonical Noumena branch or tag to GitHub."""
import argparse
import re
import subprocess
from urllib.parse import urlsplit

REMOTES = {
    "gitea": ("git.obaven.org", "jdean/noumena"),
    "gh": ("github.com", "jontdean/noumena"),
}
OID = re.compile(r"[0-9a-f]{40}")


def git(*args, allowed=()):
    result = subprocess.run(
        ["git", "--no-replace-objects", "-c", "remote.gh.mirror=false",
         "-c", "http.followRedirects=false", *args],
        check=False, capture_output=True, text=True, timeout=300,
    )
    if result.returncode and result.returncode not in allowed:
        raise ValueError(f"git {args[0]} failed with exit {result.returncode}")
    return result.returncode, result.stdout.strip()


def remote_identity(value):
    scp = re.fullmatch(r"git@([a-zA-Z0-9.-]+):([^:/?#]+/[^:/?#]+)", value)
    if scp:
        host, path = scp.groups()
    else:
        url = urlsplit(value)
        https = (url.scheme == "https" and url.username is None and url.port in (None, 443))
        ssh = (url.scheme == "ssh" and url.username == "git" and url.port in (None, 22))
        if (not ((https or ssh) and url.hostname) or url.password is not None
                or url.query or url.fragment):
            raise ValueError("expected an HTTPS or SSH repository URL without embedded credentials")
        host, path = url.hostname, url.path.removeprefix("/")
    if not re.fullmatch(r"[a-zA-Z0-9_.-]+/[a-zA-Z0-9_.-]+", path):
        raise ValueError("expected an owner and repository in the remote URL")
    return host.casefold(), path.casefold().removesuffix(".git")


def check_remotes():
    for remote, identity in REMOTES.items():
        directions = [()] if remote == "gitea" else [(), ("--push",)]
        for direction in directions:
            _, urls = git("remote", "get-url", *direction, "--all", remote)
            entries = urls.splitlines()
            try:
                valid = len(entries) == 1 and remote_identity(entries[0]) == identity
            except ValueError:
                valid = False
            if not valid:
                raise ValueError(f"remote {remote} does not name its canonical Noumena repository")


def remote_ref(remote, ref):
    code, output = git("ls-remote", "--refs", "--exit-code", "--", remote, ref, allowed=(2,))
    if code == 2:
        return None
    parts = output.split("\t")
    if len(parts) != 2 or parts[1] != ref or not OID.fullmatch(parts[0]):
        raise ValueError(f"unexpected ref response from {remote}")
    return parts[0]


def export_ref(ref, apply=False):
    branch = ref.startswith("refs/heads/")
    if not (branch or ref.startswith("refs/tags/")):
        raise ValueError("pass a full refs/heads/ or refs/tags/ name")
    git("check-ref-format", ref)
    check_remotes()
    _, local = git("show-ref", "--verify", "--hash", ref)
    if not OID.fullmatch(local) or remote_ref("gitea", ref) != local:
        raise ValueError("the local ref differs from the canonical Gitea ref")
    _, commit = git("rev-parse", "--verify", f"{local}^{{commit}}")
    if branch and local != commit:
        raise ValueError("source branch does not point directly to a commit")
    target = remote_ref("gh", ref)
    details = f"{ref} at {local}"
    if commit != local:
        details += f" (commit {commit})"
    if target == local:
        return f"already exported {details}"
    if target:
        if not branch:
            raise ValueError("the GitHub tag differs from the canonical tag object")
        status, _ = git("merge-base", "--is-ancestor", target, local, allowed=(1, 128))
        if status:
            raise ValueError("cannot prove the GitHub branch can fast-forward to the selected source")
    if not apply:
        transition = f"fast-forward from {target}" if target else "create missing ref"
        return f"dry run: {transition} on GitHub for {details}"
    if remote_ref("gitea", ref) != local or remote_ref("gh", ref) != target:
        raise ValueError("a selected remote ref moved during export preflight")
    git("push", "--no-follow-tags", "--recurse-submodules=no", "--", "gh", f"{local}:{ref}")
    if remote_ref("gh", ref) != local:
        raise ValueError("the GitHub ref does not match the selected source after push")
    return f"exported {details}"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ref")
    parser.add_argument("--apply", action="store_true")
    opts = parser.parse_args()
    try:
        print(export_ref(opts.ref, opts.apply))
    except (OSError, ValueError, subprocess.SubprocessError) as exc:
        parser.exit(1, f"GitHub export: {exc}\n")


if __name__ == "__main__":
    main()
