#!/usr/bin/env python3
"""Bound queue identity and immutable intake; no forge mutations."""
import copy
from contextlib import nullcontext
import hashlib
import json
from pathlib import Path
import re
from urllib.parse import urlsplit

from mq_config import QueueError, git_common_dir, resolve_state_dir, validate_item_spec
from mq_git import ensure_no_url_rewrites, remote_branch_head, resolve_commit, run_git
from mq_store import QueueStore


def digest(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True).encode()).hexdigest()


def resolve_destination(repo, config):
    ensure_no_url_rewrites(repo)
    remote = config['remote']
    if remote == 'local' or not re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9._-]*', remote):
        raise QueueError('remote must be a configured Git remote name')
    fetch = run_git(repo, 'remote', 'get-url', '--all', remote).stdout.splitlines()
    push = run_git(repo, 'remote', 'get-url', '--push', '--all', remote).stdout.splitlines()
    if len(fetch) != 1 or push != fetch:
        raise QueueError('exactly one matching fetch/push destination required')
    url = fetch[0]
    if config['provider'] != 'local':
        parsed = urlsplit(url)
        if parsed.scheme:
            host, path = parsed.hostname, parsed.path
            if parsed.password or (parsed.scheme in ('https', 'http') and parsed.username):
                raise QueueError('credential-bearing remote URLs are forbidden')
        else:
            match = re.fullmatch(r'(?:[^@]+@)?([^:]+):(.+)', url)
            if not match:
                raise QueueError('forge queue requires HTTPS or SSH remote')
            host, path = match.groups()
        section = config[config['provider']]
        expected_host = section.get('host', 'github.com')
        if host != expected_host or path.strip('/').removesuffix('.git').casefold() != section['repo'].casefold():
            raise QueueError('Git remote and forge repository identity differ')
    return url


def remote_identity(repo, config):
    return digest([resolve_destination(repo, config)])


class QueueContext:
    def __init__(self, repo, config, readonly=False):
        self.repo = Path(repo).resolve()
        self.config = copy.deepcopy(config)
        self.destination = resolve_destination(repo, config)
        self.identity = {'common_dir': str(git_common_dir(repo)), 'config': digest(config),
                         'destination': digest([self.destination]), 'base': config['base_branch']}
        self.store = QueueStore(resolve_state_dir(repo, config['base_branch']), create=not readonly)
        self.worktree = self.store.state_dir / 'worktree'
        with (nullcontext() if readonly else self.store.ledger_lock()):
            ledger = self.store.load_ledger()
            if ledger.get('identity') and ledger['identity'] != self.identity:
                raise QueueError('queue identity changed; inspect old queue before using different config/destination')
            if not ledger.get('identity') and ledger['items']:
                raise QueueError('legacy queue has no identity; inspect before migration')
            ledger['identity'] = self.identity
            if not readonly:
                self.store.save_ledger(ledger)

    def check_destination(self):
        if remote_identity(self.repo, self.config) != self.identity['destination']:
            raise QueueError('Git destination changed since queue binding')

    def pin(self, spec):
        self.check_destination()
        spec = dict(spec)
        validate_item_spec(spec, self.config, {spec.get('depends_on')} if spec.get('depends_on') else set())
        branch = spec['branch']
        proc = run_git(self.repo, 'rev-parse', '--verify', '--quiet', f'refs/heads/{branch}', check=False)
        local = proc.stdout.strip() if proc.returncode == 0 else None
        remote = remote_branch_head(self.repo, self.destination, branch)
        if remote:
            run_git(self.repo, 'fetch', '--no-tags', self.destination, f'refs/heads/{branch}')
            if resolve_commit(self.repo, 'FETCH_HEAD') != remote:
                raise QueueError('feature ref moved during intake')
        source = spec.get('source_sha') or local or remote
        if not source:
            raise QueueError('feature branch does not exist')
        spec['source_sha'] = resolve_commit(self.repo, source)
        spec['requested_title'] = spec.get('title')
        spec['title'] = spec.get('title') or run_git(self.repo, 'log', '-1', '--format=%s', spec['source_sha']).stdout.strip()
        if remote:
            from mq_git import is_ancestor
            if not is_ancestor(self.repo, remote, spec['source_sha']):
                raise QueueError('source does not contain current remote feature tip')
        if spec.get('body_file'):
            if spec.get('body') is not None:
                raise QueueError('set only body or body_file')
            spec['body'] = Path(spec.pop('body_file')).read_text()
        spec['local_tip'], spec['remote_tip'] = local, remote
        return spec

    def enqueue(self, spec):
        return self.enqueue_manifest({'chain': False, 'items': [spec]})[0]

    def enqueue_manifest(self, manifest):
        rows = manifest.get('items') if isinstance(manifest, dict) else manifest
        if not isinstance(rows, list) or not rows:
            raise QueueError('manifest must contain nonempty items')
        pinned = [self.pin(row) for row in rows]
        chain = manifest.get('chain', True) if isinstance(manifest, dict) else True
        for previous, row in zip(pinned, pinned[1:]):
            if chain:
                row.setdefault('predecessor_tip', previous['source_sha'])
        # QueueStore atomically validates every row while allocating IDs under its lock.
        return self.store.enqueue_manifest({'items': pinned, 'chain': chain}, self.config)

    def status(self):
        ledger = self.store.load_ledger()  # Atomic replace gives a complete snapshot without a writer lock.
        return {**ledger, 'runner_active': self.store.is_runner_active()}

    def manage(self, item_id, action):
        with self.store.runner_lock(), self.store.ledger_lock():
            ledger = self.store.load_ledger()
            item = next((i for i in ledger['items'] if i['id'] == item_id), None)
            if not item:
                raise QueueError('unknown item ID')
            if action == 'cancel':
                if item.get('pending') or item.get('merge_commit_sha') or item.get('native_owned') or item['state'] == 'queued-native':
                    raise QueueError('cannot cancel unresolved remote operation or merged/native item')
                if item['state'] not in ('queued', 'blocked', 'waiting-ci', 'ready-to-merge'):
                    raise QueueError('item cannot be canceled in this state')
                item['state'] = 'canceled'
            else:
                if item['state'] != 'blocked':
                    raise QueueError('only blocked items can be unblocked')
                if item.get('pending'):
                    # Explicit recovery never repeats ambiguous external mutations.
                    item['state'] = item['pending']['resume_state']
                elif item.get('merge_commit_sha'):
                    item['state'] = 'waiting-base-ci'
                elif item.get('native_owned'):
                    item['state'] = 'queued-native'
                elif item.get('head_sha') and item.get('phase') == 'publish':
                    # A supplied PR number proves nothing about publication. Older
                    # blocked ledgers lack the interrupted state; rediscover the PR.
                    inspected = item.get('blocked_from') in ('waiting-ci', 'ready-to-merge', 'queued-native')
                    item['state'] = 'waiting-ci' if inspected else 'preparing'
                else:
                    item['state'] = 'queued'
                item.pop('blocked_from', None)
                item['blocker'] = None
            self.store.save_ledger(ledger)
            return item
