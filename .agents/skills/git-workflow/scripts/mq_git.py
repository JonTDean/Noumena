#!/usr/bin/env python3
"""Isolated Git worktree synchronization, local gates, and lease-guarded pushes."""

import os
import hashlib
from pathlib import Path
import subprocess
import sys
from types import SimpleNamespace

sys.dont_write_bytecode = True

import measure_diff  # noqa: E402
from mq_store import QueueError, make_blocker, sanitize_slug, sanitize_url  # noqa: E402

GIT_OP_MARKERS = ("MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD", "BISECT_LOG", "rebase-merge", "rebase-apply")


def run_git(repo, *args, check=True, env_extra=None):
    if args and args[0] in ("fetch", "push", "ls-remote"):
        ensure_no_url_rewrites(repo)
    env = dict(os.environ, GIT_TERMINAL_PROMPT="0", GIT_EDITOR="true")
    if env_extra:
        env.update(env_extra)
    try:
        proc = subprocess.run(["git", "-C", str(repo), *args], capture_output=True, text=True, env=env, timeout=120)
    except subprocess.TimeoutExpired:
        raise QueueError("Git operation timed out; inspect before retry") from None
    if check and proc.returncode != 0:
        msg = proc.stderr.strip() or proc.stdout.strip() or f"git {args[0]} failed"
        raise QueueError(f"git {args[0]} failed (exit {proc.returncode}); inspect locally")
    return proc


def ensure_no_url_rewrites(repo):
    """A resolved URL is not transport-stable when Git can rewrite it again."""
    result = run_git(repo, "config", "--get-regexp", r"^url\..*\.(insteadof|pushinsteadof)$", check=False)
    if result.returncode == 0:
        raise QueueError("Git URL rewrites are incompatible with pinned queue transport")
    if result.returncode != 1:
        raise QueueError("cannot verify Git URL rewrite configuration")


def resolve_commit(repo, ref):
    return run_git(repo, "rev-parse", "--verify", "--end-of-options", f"{ref}^{{commit}}").stdout.strip()


def resolve_tree(repo, ref):
    return run_git(repo, "rev-parse", "--verify", "--end-of-options", f"{ref}^{{tree}}").stdout.strip()


def is_ancestor(repo, ancestor, descendant):
    proc = run_git(repo, "merge-base", "--is-ancestor", ancestor, descendant, check=False)
    if proc.returncode not in (0, 1):
        raise QueueError(sanitize_url(proc.stderr.strip() or "merge-base check failed"))
    return proc.returncode == 0


def in_progress_git_ops(worktree):
    found = []
    for marker in GIT_OP_MARKERS:
        p = Path(run_git(worktree, "rev-parse", "--path-format=absolute", "--git-path", marker).stdout.strip())
        if p.exists():
            found.append(marker)
    return found


def ensure_queue_worktree(repo, worktree_path, start_ref="HEAD"):
    worktree_path = Path(worktree_path)
    if not worktree_path.exists():
        worktree_path.parent.mkdir(parents=True, exist_ok=True)
        run_git(repo, "worktree", "add", "--detach", str(worktree_path), start_ref)
    ops = in_progress_git_ops(worktree_path)
    if ops:
        raise QueueError(f"in-progress git operation in queue worktree ({', '.join(ops)}); inspect before resume")
    if run_git(worktree_path, "status", "--porcelain").stdout.strip():
        raise QueueError("queue worktree is dirty; inspect before resume")
    return worktree_path


def fetch_base(worktree, remote, base_branch):
    if not remote or remote == "local":
        return resolve_commit(worktree, f"refs/heads/{base_branch}")
    key = hashlib.sha256(f"{remote}/{base_branch}".encode()).hexdigest()
    destination = f"refs/merge-queue/bases/{key}"
    run_git(worktree, "fetch", "--no-tags", "--no-write-fetch-head", remote,
            f"+refs/heads/{base_branch}:{destination}")
    return resolve_commit(worktree, destination)


def resolve_item_source(worktree, item, remote=None):
    if item.get("source_sha"):
        return resolve_commit(worktree, item["source_sha"])
    branch = item["branch"]
    for candidate in (f"refs/heads/{branch}", f"refs/remotes/{remote}/{branch}" if remote else None):
        if candidate and run_git(worktree, "rev-parse", "--verify", "--quiet", candidate, check=False).returncode == 0:
            return resolve_commit(worktree, candidate)
    if remote and remote != "local":
        run_git(worktree, "fetch", "--no-tags", remote, f"refs/heads/{branch}")
        return resolve_commit(worktree, "FETCH_HEAD")
    raise QueueError(f"cannot resolve source commit for branch {branch!r}")


def _abort_and_collect_conflicts(worktree, op, base_sha):
    conflicts = sorted(filter(None, run_git(worktree, "diff", "--name-only", "--diff-filter=U", check=False).stdout.splitlines()))
    run_git(worktree, op, "--abort")
    ensure_queue_worktree(worktree, worktree, base_sha)
    run_git(worktree, "checkout", "--detach", "-q", base_sha)
    return conflicts


def sync_in_worktree(worktree, item, base_sha, config):
    ensure_queue_worktree(worktree, worktree, base_sha)
    source_sha = resolve_item_source(worktree, item, config.get("remote"))
    mode = item["sync_mode"]
    sign = ["--signoff"] if config.get("require_signoff") else []

    if mode == "none":
        if not is_ancestor(worktree, base_sha, source_sha):
            return None, make_blocker("outdated-branch", "branch is behind target base", base=base_sha, head=source_sha)
        run_git(worktree, "checkout", "--detach", "-q", source_sha)
        head = source_sha
    elif mode == "rebase":
        pred = item.get("predecessor_tip")
        if is_ancestor(worktree, base_sha, source_sha) and not pred:
            run_git(worktree, "checkout", "--detach", "-q", source_sha)
        else:
            args = ["rebase", "--onto", base_sha, pred, source_sha] if pred else ["rebase", base_sha, source_sha]
            proc = run_git(worktree, "-c", "rebase.updateRefs=false", *args, check=False)
            if proc.returncode != 0:
                files = _abort_and_collect_conflicts(worktree, "rebase", base_sha)
                return None, make_blocker("conflict", "rebase onto target base conflicted", files=files)
        head = resolve_commit(worktree, "HEAD")
    elif mode == "merge":
        run_git(worktree, "checkout", "--detach", "-q", source_sha)
        if not is_ancestor(worktree, base_sha, source_sha):
            proc = run_git(worktree, "merge", "--no-ff", *sign,
                           "-m", f"chore: integrate {config['base_branch']}", base_sha, check=False)
            if proc.returncode != 0:
                files = _abort_and_collect_conflicts(worktree, "merge", base_sha)
                return None, make_blocker("conflict", "merge with target base conflicted", files=files)
        head = resolve_commit(worktree, "HEAD")
    elif mode == "bridge":
        pred, exp_tree = item["predecessor_tip"], item["expected_tree"]
        if resolve_tree(worktree, pred) != resolve_tree(worktree, base_sha):
            return None, make_blocker("conflict", "target base tree diverges from predecessor_tip tree")
        if not is_ancestor(worktree, pred, source_sha):
            return None, make_blocker("ambiguous-state", "predecessor_tip is not an ancestor of branch source")
        run_git(worktree, "checkout", "--detach", "-q", pred)
        if pred != base_sha:
            run_git(worktree, "merge", "--no-ff", *sign, "-m", "chore: link identically integrated predecessor", base_sha)
        bridge_sha = resolve_commit(worktree, "HEAD")
        run_git(worktree, "checkout", "--detach", "-q", source_sha)
        if not is_ancestor(worktree, bridge_sha, source_sha):
            run_git(worktree, "merge", "--no-ff", *sign, "-m", f"chore: integrate {config['base_branch']}", bridge_sha)
        head = resolve_commit(worktree, "HEAD")
        if resolve_tree(worktree, head) != exp_tree:
            run_git(worktree, "checkout", "--detach", "-q", base_sha)
            return None, make_blocker("conflict", "bridged tree differs from expected_tree")
    else:
        raise QueueError(f"unsupported sync_mode: {mode!r}")

    run_git(worktree, "update-ref", f"refs/merge-queue/heads/{sanitize_slug(item['id'])}", head)
    return head, None


def verify_local_gates(worktree, item, base_sha, head_sha, config):
    ns = SimpleNamespace(
        repo=str(worktree), staged=False, base=base_sha, head=head_sha,
        mechanical=list(item.get("mechanical_paths") or []),
        max_lines=config.get("max_lines"), max_files=config.get("max_files"),
    )
    try:
        sizing, _ = measure_diff.measure(ns)
    except ValueError as exc:
        return None, make_blocker("local-check", str(exc))

    accepted = item.get("accepted_binaries") or {}
    for entry in sizing["files"]:
        if entry["binary"]:
            blob = run_git(worktree, "rev-parse", "--verify", f"{head_sha}:{entry['path']}").stdout.strip()
            if accepted.get(entry["path"]) != blob:
                return sizing, make_blocker("binary-review", f"unaccepted or modified binary: {entry['path']}", blob=blob)

    if sizing["status"] == "split-required" and not item.get("size_exception"):
        return sizing, make_blocker("size-limit", "PR diff exceeds review limits", review=sizing["review"])

    ws_check = run_git(worktree, "diff", "--check", base_sha, head_sha, check=False)
    if ws_check.returncode != 0:
        return sizing, make_blocker("local-check", "git diff --check reported whitespace/conflict markers")

    if config.get("require_signoff"):
        commits = [c for c in run_git(worktree, "rev-list", f"{base_sha}..{head_sha}").stdout.splitlines() if c]
        missing = [
            sha for sha in commits
            if not any(line.startswith("Signed-off-by: ")
                       for line in run_git(worktree, "log", "-1", "--format=%B", sha).stdout.splitlines())
        ]
        if missing:
            return sizing, make_blocker("dco-missing", "commits missing Signed-off-by line", commits=missing)

    run_git(worktree, "checkout", "--detach", "-q", head_sha)
    for index, cmd in enumerate(config.get("local_checks") or []):
        cmd_args = cmd if isinstance(cmd, list) else ["sh", "-c", cmd]
        try:
            proc = subprocess.run(cmd_args, cwd=str(worktree), capture_output=True, text=True, timeout=900)
        except subprocess.TimeoutExpired:
            return sizing, make_blocker("local-check", f"local check {index + 1} timed out; inspect its processes")
        if proc.returncode != 0:
            return sizing, make_blocker("local-check", f"local check {index + 1} failed", exit_code=proc.returncode)
        if run_git(worktree, "status", "--porcelain").stdout.strip():
            return sizing, make_blocker("local-check", f"local check {index + 1} dirtied queue worktree; evidence preserved")

    return sizing, None


def remote_branch_head(worktree, remote, branch):
    if not remote or remote == "local":
        proc = run_git(worktree, "rev-parse", "--verify", "--quiet", f"refs/heads/{branch}", check=False)
        return proc.stdout.strip() if proc.returncode == 0 else None
    lines = run_git(worktree, "ls-remote", "--heads", remote, f"refs/heads/{branch}").stdout.splitlines()
    if len(lines) > 1:
        raise QueueError(f"ambiguous ls-remote response for {branch}")
    return lines[0].split()[0] if lines else None


def push_synced_head(worktree, remote, branch, head_sha, prior_remote_sha, allow_lease_rewrite=False):
    if not remote or remote == "local":
        checked_out = {
            line.removeprefix("branch ")
            for line in run_git(worktree, "worktree", "list", "--porcelain").stdout.splitlines()
            if line.startswith("branch ")
        }
        if f"refs/heads/{branch}" not in checked_out:
            run_git(worktree, "update-ref", f"refs/heads/{branch}", head_sha)
        return None

    live = remote_branch_head(worktree, remote, branch)
    if live == head_sha:
        return None
    if live != prior_remote_sha:
        return make_blocker("concurrent-modification", "remote branch moved unexpectedly",
                            expected=prior_remote_sha, actual=live)
    push_args = ["push", f"--force-with-lease=refs/heads/{branch}:{prior_remote_sha or ''}", remote, f"{head_sha}:refs/heads/{branch}"]
    if live is not None and not is_ancestor(worktree, live, head_sha):
        if not allow_lease_rewrite:
            return make_blocker("concurrent-modification", "non-fast-forward push forbidden for sync_mode")
        push_args = ["push", f"--force-with-lease=refs/heads/{branch}:{live}", remote, f"{head_sha}:refs/heads/{branch}"]

    proc = run_git(worktree, *push_args, check=False)
    confirmed = remote_branch_head(worktree, remote, branch)
    if confirmed == head_sha:
        return None
    msg = proc.stderr.strip() or proc.stdout.strip() or "push failed and remote head not confirmed"
    return make_blocker("concurrent-modification" if "stale info" in msg.lower() else "ambiguous-state", "push not confirmed; inspect destination")
