#!/usr/bin/env python3
"""Worktree-shared merge queue ledger, locking, and atomic checkpoints."""

from contextlib import contextmanager
import fcntl
import json
import os
from pathlib import Path
import sys
import time

sys.dont_write_bytecode = True

from mq_config import (  # noqa: E402,F401
    DEFAULT_CONFIG, HEX40, IN_FLIGHT_STATES, ITEM_STATES, MERGE_METHODS,
    PROVIDERS, QUEUE_POLICIES, QueueError, RunnerActiveError, SAFE_REF,
    SYNC_MODES, TERMINAL_STATES, git_common_dir, load_config, make_blocker,
    read_secret, repo_toplevel, resolve_state_dir, sanitize_slug, sanitize_url,
    validate_item_spec, validate_rel_path,
)


def atomic_write_json(path, payload):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_name(f".{path.name}.tmp.{os.getpid()}")
    fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    try:
        data = (json.dumps(payload, indent=2, ensure_ascii=True) + "\n").encode("utf-8")
        while data:
            data = data[os.write(fd, data):]
        os.fsync(fd)
    finally:
        os.close(fd)
    os.replace(tmp, path)
    directory = os.open(path.parent, os.O_RDONLY | os.O_DIRECTORY)
    try:
        os.fsync(directory)
    finally:
        os.close(directory)


class QueueStore:
    def __init__(self, state_dir, create=True):
        self.state_dir = Path(state_dir)
        self.checkpoints_dir = self.state_dir / "checkpoints"
        if create:
            self.state_dir.mkdir(parents=True, exist_ok=True)
            os.chmod(self.state_dir, 0o700)
            self.checkpoints_dir.mkdir(exist_ok=True)
        self.ledger_path = self.state_dir / "ledger.json"

    @contextmanager
    def ledger_lock(self, timeout=15.0):
        fd = os.open(self.state_dir / "queue.lock", os.O_RDWR | os.O_CREAT, 0o600)
        deadline = time.monotonic() + timeout
        while True:
            try:
                fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
                break
            except BlockingIOError:
                if time.monotonic() >= deadline:
                    os.close(fd)
                    raise QueueError("timed out waiting for merge queue ledger lock") from None
                time.sleep(0.05)
        try:
            yield
        finally:
            fcntl.flock(fd, fcntl.LOCK_UN)
            os.close(fd)

    @contextmanager
    def runner_lock(self):
        fd = os.open(self.state_dir / "runner.lock", os.O_RDWR | os.O_CREAT, 0o600)
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            os.close(fd)
            raise RunnerActiveError("another merge queue runner is already active") from None
        try:
            yield
        finally:
            fcntl.flock(fd, fcntl.LOCK_UN)
            os.close(fd)

    def is_runner_active(self):
        if not (self.state_dir / "runner.lock").exists():
            return False
        try:
            with self.runner_lock():
                return False
        except RunnerActiveError:
            return True

    def load_ledger(self):
        if not self.ledger_path.is_file():
            return {"version": 1, "next_seq": 1, "items": []}
        return json.loads(self.ledger_path.read_text(encoding="utf-8"))

    def save_ledger(self, ledger):
        atomic_write_json(self.ledger_path, ledger)

    def _record(self, item_id, clean):
        return {"id": item_id, **clean, "state": "queued", "head_sha": None,
                "base_sha": None, "merge_commit_sha": None, "size": None, "blocker": None}

    def enqueue_one(self, spec, config):
        with self.ledger_lock():
            ledger = self.load_ledger()
            active = {i["branch"] for i in ledger["items"] if i["state"] not in TERMINAL_STATES}
            clean = validate_item_spec(spec, config, {i["id"] for i in ledger["items"]})
            if clean["branch"] in active:
                raise QueueError(f"branch already active in queue: {clean['branch']}")
            record = self._record(f"mq-{ledger['next_seq']:04d}", clean)
            ledger["next_seq"] += 1
            ledger["items"].append(record)
            self.save_ledger(ledger)
            return record

    def enqueue_manifest(self, manifest, config):
        rows = manifest.get("items") if isinstance(manifest, dict) else manifest
        chain = manifest.get("chain", True) if isinstance(manifest, dict) else True
        if not isinstance(rows, list) or not rows:
            raise QueueError("manifest must contain a non-empty items list")
        with self.ledger_lock():
            ledger = self.load_ledger()
            seen = {i["branch"] for i in ledger["items"] if i["state"] not in TERMINAL_STATES}
            known = {i["id"] for i in ledger["items"]}
            seq, prev_id, staged = ledger["next_seq"], None, []
            for raw in rows:
                spec = dict(raw) if isinstance(raw, dict) else raw
                if isinstance(spec, dict) and chain and prev_id and "depends_on" not in spec:
                    spec["depends_on"] = prev_id
                clean = validate_item_spec(spec, config, known)
                if clean["branch"] in seen:
                    raise QueueError(f"duplicate or already-queued branch in manifest: {clean['branch']}")
                item_id = f"mq-{seq:04d}"
                seq += 1
                seen.add(clean["branch"])
                known.add(item_id)
                prev_id = item_id
                staged.append(self._record(item_id, clean))
            ledger["next_seq"] = seq
            ledger["items"].extend(staged)
            self.save_ledger(ledger)
            return staged

    def load_checkpoint(self, item_id):
        path = self.checkpoints_dir / f"{sanitize_slug(item_id)}.json"
        return json.loads(path.read_text(encoding="utf-8")) if path.is_file() else None

    def save_checkpoint(self, item_id, payload):
        atomic_write_json(self.checkpoints_dir / f"{sanitize_slug(item_id)}.json", payload)

    def clear_checkpoint(self, item_id):
        (self.checkpoints_dir / f"{sanitize_slug(item_id)}.json").unlink(missing_ok=True)


def next_actionable_item(ledger, policy="strict-serial", through=None):
    by_id = {i["id"]: i for i in ledger["items"]}
    eligible = ledger["items"]
    if through is not None:
        if through not in by_id:
            raise QueueError("unknown queue prefix boundary")
        boundary = next(n for n, i in enumerate(eligible) if i["id"] == through) + 1
        eligible = eligible[:boundary]
    owners = [item for item in ledger["items"] if item.get("native_owned") or (
        item["state"] not in TERMINAL_STATES and (
            item.get("merge_commit_sha") or item["state"] in ("queued-native", "merging", "waiting-base-ci")
            or (item.get("pending") or {}).get("action") in ("merge", "native")))]
    if owners:
        owner = owners[0]
        # An existing integration owns the base globally, even after an earlier unblock.
        if len(owners) != 1 or owner not in eligible or owner["state"] not in IN_FLIGHT_STATES:
            return None, owner
        return owner, None
    for item in eligible:
        if item["state"] in IN_FLIGHT_STATES:
            return item, None
    for item in eligible:
        if item["state"] in TERMINAL_STATES:
            continue
        if item["state"] == "blocked":
            if policy == "strict-serial" or item.get("merge_commit_sha"):
                return None, item
            continue
        dep_id = item.get("depends_on")
        if dep_id and by_id[dep_id]["state"] != "merged":
            if policy == "strict-serial":
                return None, by_id[dep_id] if by_id[dep_id]["state"] == "blocked" else None
            continue
        return item, None
    return None, next((i for i in eligible if i["state"] == "blocked"), None)
