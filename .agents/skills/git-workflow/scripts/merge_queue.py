#!/usr/bin/env python3
"""Explicit, bounded merge queue CLI. Only step/run mutate Git remotes or forges."""
import argparse
import json
from pathlib import Path
import sys
import time

sys.dont_write_bytecode = True

from mq_config import QueueError, RunnerActiveError, load_config, validate_delivery_profile
from mq_context import QueueContext, digest, remote_identity
from mq_engine import QueueEngine
from mq_store import next_actionable_item


def emit(value):
    print(json.dumps(value, sort_keys=True), flush=True)


def run_bounded(engine, max_steps=100, poll_seconds=45, max_seconds=3600, through=None):
    deadline = time.monotonic() + max_seconds
    last = None
    with engine.store.runner_lock():
        for _ in range(max_steps):
            if time.monotonic() >= deadline:
                break
            rows = engine.ctx.status()['items']
            if through:
                target = next((i for i in rows if i['id'] == through), None)
                if target is None:
                    raise QueueError('unknown --through ID')
                if target['state'] in ('merged', 'canceled'):
                    return 0
            result = engine.step(runner_owned=True, through=through)
            encoded = json.dumps(result, sort_keys=True)
            if encoded != last:
                emit(result)
            if result['outcome'] == 'blocked':
                actionable, _ = next_actionable_item(engine.ctx.status(), engine.cfg['queue_policy'], through)
                if actionable is None:
                    return 2
            if result['outcome'] == 'idle':
                return 0
            if through and result.get('item', {}) and result['item']['id'] == through and result['item']['state'] in ('merged', 'canceled'):
                return 0
            if encoded == last:
                time.sleep(min(poll_seconds, max(0, deadline - time.monotonic())))
            last = encoded
    emit({'outcome': 'bounded-incomplete'})
    return 4


def parser():
    root = argparse.ArgumentParser(description=__doc__)
    common = argparse.ArgumentParser(add_help=False)
    common.add_argument('--repo', default='.')
    sub = root.add_subparsers(dest='command', required=True)
    for name in ('config', 'status', 'step'):
        sub.add_parser(name, parents=[common])
    enqueue = sub.add_parser('enqueue', parents=[common])
    enqueue.add_argument('--branch', required=True)
    enqueue.add_argument('--title')
    enqueue.add_argument('--body-file')
    enqueue.add_argument('--pr-number', type=int)
    enqueue.add_argument('--sync-mode', choices=('rebase', 'bridge', 'merge', 'none'))
    enqueue.add_argument('--depends-on')
    enqueue.add_argument('--predecessor-tip')
    enqueue.add_argument('--expected-tree')
    enqueue.add_argument('--mechanical', action='append', default=[])
    enqueue.add_argument('--size-exception')
    manifest = sub.add_parser('enqueue-manifest', parents=[common])
    manifest.add_argument('--manifest', required=True)
    for name in ('unblock', 'cancel'):
        command = sub.add_parser(name, parents=[common])
        command.add_argument('--id', required=True)
    run = sub.add_parser('run', parents=[common])
    run.add_argument('--through')
    run.add_argument('--max-steps', type=int, default=100)
    run.add_argument('--max-seconds', type=float, default=3600)
    run.add_argument('--poll-seconds', type=float, default=45)
    return root


def main(argv=None):
    args = parser().parse_args(argv)
    try:
        cfg = load_config(args.repo)
        if args.command == 'config':
            validate_delivery_profile(cfg)
            identity = remote_identity(args.repo, cfg)
            emit({'provider': cfg['provider'], 'remote': cfg['remote'], 'base_branch': cfg['base_branch'],
                  'config_digest': digest(cfg), 'destination_digest': identity,
                  'queue_policy': cfg['queue_policy'], 'connectivity': 'not-queried'})
            return 0
        context = QueueContext(args.repo, cfg, readonly=args.command == 'status')
        if args.command == 'enqueue':
            spec = {k: v for k, v in vars(args).items() if k not in ('repo', 'command', 'mechanical') and v is not None}
            spec['mechanical_paths'] = args.mechanical
            emit(context.enqueue(spec))
        elif args.command == 'enqueue-manifest':
            emit(context.enqueue_manifest(json.loads(Path(args.manifest).read_text())))
        elif args.command == 'status':
            emit(context.status())
        elif args.command in ('cancel', 'unblock'):
            emit(context.manage(args.id, args.command))
        else:
            if cfg['provider'] == 'gitea':
                from mq_gitea import GiteaProvider
                provider = GiteaProvider(cfg)
            elif cfg['provider'] == 'github':
                from mq_github import GitHubProvider
                provider = GitHubProvider(cfg)
            else:
                raise QueueError('local provider is for injected offline test transports only')
            engine = QueueEngine(context, provider)
            if args.command == 'run':
                if args.max_steps < 1 or not 0 < args.max_seconds <= 86400 or not 0 <= args.poll_seconds <= 60:
                    raise QueueError('invalid run bounds (max 86400 seconds, poll 0..60)')
                return run_bounded(engine, args.max_steps, args.poll_seconds, args.max_seconds, args.through)
            result = engine.step()
            emit(result)
            return 2 if result['outcome'] == 'blocked' else 0
        return 0
    except RunnerActiveError:
        emit({'error': 'runner-active'})
        return 3
    except (QueueError, OSError, ValueError, KeyError, TypeError) as exc:
        # Never print subprocess output, API payloads or secret-bearing input values.
        emit({'error': type(exc).__name__, 'message': 'operation failed; inspect configuration and queue state locally'})
        return 1


if __name__ == '__main__':
    sys.exit(main())
