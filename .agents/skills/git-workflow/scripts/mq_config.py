#!/usr/bin/env python3
"""Merge queue configuration, secret loading, and item schema validation."""

import copy
import json
import os
from pathlib import Path
import re
import subprocess
import sys

sys.dont_write_bytecode = True

SYNC_MODES = ("rebase", "bridge", "merge", "none")
QUEUE_POLICIES = ("strict-serial", "quarantine-independent")
MERGE_METHODS = ("squash", "merge", "rebase")
PROVIDERS = ("gitea", "github", "local")
IN_FLIGHT_STATES = ("preparing", "waiting-ci", "ready-to-merge", "queued-native", "merging", "waiting-base-ci")
TERMINAL_STATES = ("merged", "canceled")
ITEM_STATES = ("queued", *IN_FLIGHT_STATES, "blocked", *TERMINAL_STATES)
FORBIDDEN_SECRET_KEYS = frozenset({"token", "secret", "password", "authorization", "private_key", "api_key"})
HEX40 = re.compile(r"^[0-9a-f]{40}$")
SAFE_REF = re.compile(r"^[A-Za-z0-9._/-]{1,200}$")

DEFAULT_CONFIG = {
    "provider": "github", "remote": "origin", "base_branch": "main",
    "merge_method": "squash", "require_signoff": False,
    "conventional_title_pattern": None, "max_title_length": 72,
    "queue_policy": "strict-serial", "default_sync_mode": "rebase",
    "local_checks": [], "max_lines": None, "max_files": None,
    "gitea": {"stage_as_wip": False, "required_contexts": [], "token_env": "GITEA_TOKEN"},
    "woodpecker": {
        "token_env": "WOODPECKER_TOKEN", "cancel_duplicate_push_workflows": {},
        "restart_expired_clone_once": False, "post_merge_base_steps": [],
    },
    "github": {"native_queue": "auto"},
}


class QueueError(ValueError):
    """Configuration, validation, or queue state error."""


class RunnerActiveError(RuntimeError):
    """Raised when another runner already holds runner.lock."""


def make_blocker(kind, message, **details):
    return {"kind": kind, "message": sanitize_url(str(message)), **details}


def sanitize_url(text):
    return re.sub(r"(https?://)[^/\s@]+@", r"\1***@", str(text))


def sanitize_slug(value):
    slug = re.sub(r"[^A-Za-z0-9._-]+", "_", str(value).strip("/"))
    if not slug or slug in (".", ".."):
        raise QueueError(f"invalid slug value: {value!r}")
    return slug


def git_path(repo, *flags):
    proc = subprocess.run(["git", "-C", str(repo), "rev-parse", "--path-format=absolute", *flags],
                          capture_output=True, text=True)
    if proc.returncode != 0:
        raise QueueError(sanitize_url(proc.stderr.strip() or "not a git repository"))
    return Path(proc.stdout.strip())


def repo_toplevel(repo):
    return git_path(repo, "--show-toplevel")


def git_common_dir(repo):
    return git_path(repo, "--git-common-dir")


def resolve_state_dir(repo, base_branch="main", explicit_dir=None):
    if explicit_dir is not None:
        return Path(explicit_dir).resolve()
    return git_common_dir(repo) / "merge-queue" / sanitize_slug(base_branch)


def read_secret(env_name):
    if not re.fullmatch(r"[A-Z][A-Z0-9_]{1,63}", env_name or ""):
        raise QueueError(f"invalid credential environment variable name: {env_name!r}")
    direct, file_var = os.environ.get(env_name, ""), f"{env_name}_FILE"
    file_path = os.environ.get(file_var, "")
    if file_path:
        if direct:
            raise QueueError(f"set only one of {env_name} and {file_var}")
        try:
            raw = Path(file_path).read_bytes()
            if len(raw) > 1024:
                raise QueueError(f"{file_var} exceeds maximum credential size")
            direct = raw.decode("ascii").strip()
        except (OSError, UnicodeDecodeError):
            raise QueueError(f"cannot read valid ASCII credential from {file_var}") from None
    if not re.fullmatch(r"[\x21-\x7e]{1,512}", direct):
        raise QueueError(f"missing or invalid {env_name} credential")
    return direct


def _reject_inline_secrets(node, path="config"):
    if isinstance(node, dict):
        for key, value in node.items():
            if str(key).lower() in FORBIDDEN_SECRET_KEYS:
                raise QueueError(f"inline secret key {path}.{key} is forbidden; use *_env variable names")
            _reject_inline_secrets(value, f"{path}.{key}")
    elif isinstance(node, list):
        for idx, item in enumerate(node):
            _reject_inline_secrets(item, f"{path}[{idx}]")


def _deep_merge(base, extra):
    merged = copy.deepcopy(base)
    for key, value in (extra or {}).items():
        merged[key] = (_deep_merge(merged[key], value)
                       if isinstance(value, dict) and isinstance(merged.get(key), dict)
                       else copy.deepcopy(value))
    return merged


def load_config(repo, state_dir=None, overrides=None):
    cfg = copy.deepcopy(DEFAULT_CONFIG)
    repo_cfg = repo_toplevel(repo) / ".agents" / "git-workflow-queue.json"
    if repo_cfg.is_file():
        loaded = json.loads(repo_cfg.read_text(encoding="utf-8"))
        _reject_inline_secrets(loaded, repo_cfg.name)
        cfg = _deep_merge(cfg, loaded)
    state_cfg = resolve_state_dir(repo, cfg["base_branch"], state_dir) / "config.json"
    if state_cfg.is_file():
        loaded = json.loads(state_cfg.read_text(encoding="utf-8"))
        _reject_inline_secrets(loaded, "state_config")
        cfg = _deep_merge(cfg, loaded)
    if overrides:
        _reject_inline_secrets(overrides, "overrides")
        cfg = _deep_merge(cfg, overrides)
    for field, allowed in (("provider", PROVIDERS), ("merge_method", MERGE_METHODS),
                           ("queue_policy", QUEUE_POLICIES), ("default_sync_mode", SYNC_MODES)):
        if cfg[field] not in allowed:
            raise QueueError(f"unsupported {field}: {cfg[field]!r}")
    if not valid_branch(cfg["base_branch"]):
        raise QueueError(f"invalid base_branch: {cfg['base_branch']!r}")
    if cfg["conventional_title_pattern"]:
        re.compile(cfg["conventional_title_pattern"])
    return cfg


def validate_rel_path(path):
    if not isinstance(path, str) or not path or path.startswith("/") or "\\" in path or ".." in Path(path).parts:
        raise QueueError(f"expected clean repository-relative path, got {path!r}")
    return path


def _check_hex40(value, label):
    if value is not None and (not isinstance(value, str) or not HEX40.match(value)):
        raise QueueError(f"{label} must be a 40-char hex SHA: {value!r}")
    return value


def valid_branch(branch):
    return (isinstance(branch, str) and SAFE_REF.fullmatch(branch)
            and subprocess.run(["git", "check-ref-format", f"refs/heads/{branch}"],
                               capture_output=True).returncode == 0)


def validate_item_spec(spec, config, known_ids):
    if not isinstance(spec, dict):
        raise QueueError("queue item must be an object")
    branch = spec.get("branch")
    if not valid_branch(branch) or branch.startswith("-"):
        raise QueueError(f"invalid branch name: {branch!r}")
    if branch == config["base_branch"]:
        raise QueueError("cannot enqueue base_branch into itself")
    sync_mode = spec.get("sync_mode") or config["default_sync_mode"]
    if sync_mode not in SYNC_MODES:
        raise QueueError(f"invalid sync_mode: {sync_mode!r}")
    title = spec.get("title")
    if title is not None:
        if not isinstance(title, str) or not title.strip() or "\n" in title:
            raise QueueError("title must be a single non-empty line")
        if config.get("max_title_length") and len(title) > config["max_title_length"]:
            raise QueueError(f"title exceeds {config['max_title_length']} chars ({len(title)}): {title!r}")
        if config.get("conventional_title_pattern") and not re.match(config["conventional_title_pattern"], title):
            raise QueueError(f"title does not match required pattern: {title!r}")
    pr_number = spec.get("pr_number")
    if pr_number is not None and (type(pr_number) is not int or pr_number < 1):
        raise QueueError(f"invalid pr_number: {pr_number!r}")
    pred_tip = _check_hex40(spec.get("predecessor_tip"), "predecessor_tip")
    exp_tree = _check_hex40(spec.get("expected_tree"), "expected_tree")
    source_sha = _check_hex40(spec.get("source_sha"), "source_sha")
    if sync_mode == "bridge" and (not pred_tip or not exp_tree):
        raise QueueError("bridge sync_mode requires both predecessor_tip and expected_tree")
    depends_on = spec.get("depends_on")
    if depends_on is not None and depends_on not in known_ids:
        raise QueueError(f"unknown depends_on item id: {depends_on!r}")
    binaries = {validate_rel_path(k): _check_hex40(v, f"accepted_binaries[{k!r}]") or ""
                for k, v in (spec.get("accepted_binaries") or {}).items()}
    if any(not v for v in binaries.values()):
        raise QueueError("accepted_binaries values must be 40-char blob SHAs")
    size_exc = spec.get("size_exception")
    if size_exc is not None and (not isinstance(size_exc, str) or not size_exc.strip()):
        raise QueueError("size_exception must be a non-empty justification string")
    return {
        "branch": branch, "pr_number": pr_number, "title": title,
        "requested_title": spec.get("requested_title", title),
        "body": spec.get("body"), "body_file": spec.get("body_file"),
        "sync_mode": sync_mode, "depends_on": depends_on, "source_sha": source_sha,
        "predecessor_tip": pred_tip, "expected_tree": exp_tree,
        "local_tip": _check_hex40(spec.get("local_tip"), "local_tip"),
        "remote_tip": _check_hex40(spec.get("remote_tip"), "remote_tip"),
        "mechanical_paths": sorted({validate_rel_path(p) for p in spec.get("mechanical_paths") or []}),
        "accepted_binaries": binaries, "size_exception": size_exc.strip() if size_exc else None,
    }


def validate_delivery_profile(config):
    """Reject profiles unable to prove PR checks and exact post-merge qualification."""
    def names(values):
        return isinstance(values, list) and bool(values) and all(isinstance(v, str) and v.strip() for v in values)
    if config['provider'] == 'gitea':
        gitea, wp = config.get('gitea', {}), config.get('woodpecker', {})
        if not names(gitea.get('required_contexts')):
            raise QueueError('Gitea delivery requires nonempty status contexts')
        if not names(wp.get('post_merge_base_steps')):
            raise QueueError('Gitea delivery requires nonempty base qualification steps')
        if type(wp.get('repo_id')) is not int or wp['repo_id'] < 1 or not str(wp.get('url', '')).startswith('https://'):
            raise QueueError('Gitea delivery requires a configured Woodpecker HTTPS repository')
    elif config['provider'] == 'github':
        required = config.get('github', {}).get('post_merge_workflow_ids')
        if not isinstance(required, list) or not required or any(type(n) is not int or n < 1 for n in required):
            raise QueueError('GitHub delivery requires nonempty base workflow IDs')


def publication_fields(item, existing, config):
    """Only explicitly requested fields are editable on an existing PR."""
    fields = {}
    title = item.get('requested_title')
    if existing is None or title is not None:
        title = title if title is not None else item['title']
        if config['provider'] == 'gitea' and config.get('gitea', {}).get('stage_as_wip'):
            title = title if title.startswith('WIP: ') else f'WIP: {title}'
        fields['title'] = title
    if existing is None or item.get('body') is not None:
        fields['body'] = item.get('body') or ''
    return fields


class PublicationConflict(QueueError):
    """A publication precondition changed before any mutation was attempted."""


def validate_publication_target(target, existing, head_sha):
    if target is None:
        return  # Direct adapter callers choose their operation in their single lookup.
    if target.get('head') != head_sha:
        raise PublicationConflict('publication head no longer matches planned head')
    if target.get('kind') == 'create':
        if existing is not None or target.get('number') is not None:
            raise PublicationConflict('planned PR creation now has an existing PR')
    elif target.get('kind') == 'edit':
        if (not existing or existing['number'] != target.get('number')
                or existing['head_sha'] != head_sha or existing['state'] != 'open' or existing['merged']):
            raise PublicationConflict('planned PR edit target changed')
    else:
        raise PublicationConflict('unknown publication operation kind')
