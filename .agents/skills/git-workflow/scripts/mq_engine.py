#!/usr/bin/env python3
"""Serial queue transitions with write-ahead mutation checkpoints."""
from contextlib import nullcontext

from mq_config import QueueError, make_blocker, HEX40, validate_delivery_profile, publication_fields, PublicationConflict
from mq_git import (ensure_queue_worktree, fetch_base, is_ancestor, push_synced_head,
                    remote_branch_head, resolve_commit, run_git, sync_in_worktree, verify_local_gates)
from mq_store import next_actionable_item


class QueueEngine:
    def __init__(self, context, provider):
        self.ctx, self.provider = context, provider
        self.store, self.cfg = context.store, context.config
        self.wt = context.worktree

    def save(self):
        self.store.save_ledger(self.ledger)

    def block(self, item, blocker):
        item.update(blocked_from=item['state'], state='blocked', blocker=blocker)

    def identity_ok(self, item, pr):
        return (pr and pr['head_sha'] == item['head_sha'] and pr['head_ref'] == item['branch']
                and pr['base_ref'] == self.cfg['base_branch']
                and pr.get('head_repo') == (self.cfg.get(self.cfg['provider']) or {}).get('repo', 'local'))

    def accept_merge(self, item, pr):
        sha = pr.get('merge_commit_sha')
        if not sha or not HEX40.fullmatch(sha):
            raise QueueError('merge result has no exact commit')
        base = fetch_base(self.ctx.repo, self.ctx.destination, self.cfg['base_branch'])
        if not is_ancestor(self.ctx.repo, sha, base):
            raise QueueError('merge commit is not contained in live target')
        item.update(merge_commit_sha=sha, state='waiting-base-ci')

    def checkpoint(self, item, action, **details):
        self.ctx.check_destination()
        validate_delivery_profile(self.cfg)
        item['pending'] = {'action': action, 'resume_state': item['state'],
                           'identity': self.ctx.identity, 'head': item['head_sha'],
                           'base': item['base_sha'], **details}
        self.save()
        self.store.save_checkpoint(item['id'], item['pending'])

    def finish_action(self, item):
        item.pop('pending', None)
        self.save()
        self.store.clear_checkpoint(item['id'])

    def recover(self, item):
        pending = item['pending']
        if (pending['identity'] != self.ctx.identity or pending['head'] != item['head_sha']
                or pending['base'] != item['base_sha']):
            raise QueueError('checkpoint identity/head/base mismatch')
        action = pending['action']
        if action == 'push':
            if remote_branch_head(self.ctx.repo, self.ctx.destination, item['branch']) != item['head_sha']:
                self.block(item, make_blocker('ambiguous-state', 'push not confirmed; never replay automatically'))
                return
            item['phase'] = 'publish'
        elif action in ('publish', 'merge', 'native'):
            target = pending.get('target') if action == 'publish' else None
            number = target['number'] if target and target['kind'] == 'edit' else item.get('pr_number')
            pr = self.provider.find_pr(item['branch'], number)
            if (not self.identity_ok(item, pr) or (target and target['kind'] == 'edit'
                    and pr['number'] != target['number'])):
                self.block(item, make_blocker('ambiguous-state', 'remote mutation result cannot be proven'))
                return
            if action == 'publish' and pr['state'] == 'open' and not pr['merged']:
                if any(pr.get(key) != value for key, value in pending['metadata'].items()):
                    self.block(item, make_blocker('ambiguous-state', 'requested PR metadata is not confirmed'))
                    return
                item.update(pr_number=pr['number'], title=pr['title'], state='waiting-ci')
            elif action in ('merge', 'native') and pr['merged']:
                self.accept_merge(item, pr)
            elif action == 'native':
                probe = dict(item, state='queued-native')
                result = self.provider.inspect_ci_and_gates(probe, pr['number'], item['head_sha'], item['base_sha'])
                if result['outcome'] != 'queued-native':
                    self.block(item, make_blocker('ambiguous-state', 'native enrollment not confirmed; inspect auto-merge state'))
                    return
                item.update(state='queued-native', native_owned=True)
            else:
                self.block(item, make_blocker('ambiguous-state', 'merge not confirmed; never replay automatically'))
                return
        elif action not in ('restart', 'cancel-duplicate'):
            raise QueueError('unknown checkpoint action')
        # Retry/cancel budget was consumed before the call; inspection resumes without repeating it.
        self.finish_action(item)

    def current_refs(self, item):
        local = run_git(self.ctx.repo, 'rev-parse', '--verify', '--quiet',
                        f"refs/heads/{item['branch']}", check=False)
        tip = local.stdout.strip() if local.returncode == 0 else None
        remote = remote_branch_head(self.ctx.repo, self.ctx.destination, item['branch'])
        expected = item.get('head_sha') if item.get('phase') == 'publish' or item['state'] != 'preparing' else item['remote_tip']
        if tip != item['local_tip'] or remote != expected:
            self.block(item, make_blocker('concurrent-modification', 'feature branch changed since pinned intake/publication'))
            return False
        return True

    def base_current(self, item):
        base = fetch_base(self.ctx.repo, self.ctx.destination, self.cfg['base_branch'])
        if base != self.provider.live_base_sha():
            raise QueueError('Git and forge target tips disagree')
        if base != item['base_sha']:
            item.update(state='queued', source_sha=item['head_sha'], predecessor_tip=None,
                        remote_tip=item['head_sha'], phase=None)
            return False
        return True

    def prepare(self, item):
        if not self.current_refs(item):
            return
        if item.get('phase') == 'publish':
            existing = self.provider.find_pr(item['branch'], item.get('pr_number'))
            if existing and (not self.identity_ok(item, existing) or existing['state'] != 'open' or existing['merged']):
                raise QueueError('existing PR identity/state differs')
            item['publication'] = publication_fields(item, existing, self.cfg)
            item['publication_target'] = {'kind': 'edit' if existing else 'create',
                                          'number': existing['number'] if existing else None, 'head': item['head_sha']}
            self.checkpoint(item, 'publish', metadata=item['publication'], target=item['publication_target'])
            self.provider.ensure_pr(item, item['head_sha'], item['base_sha'], item.get('requested_title'), item.get('body'))
            self.recover(item)
            return
        ensure_queue_worktree(self.ctx.repo, self.wt, item['source_sha'])
        base = fetch_base(self.wt, self.ctx.destination, self.cfg['base_branch'])
        if base != self.provider.live_base_sha():
            raise QueueError('Git/forge base mismatch')
        item['base_sha'] = base
        head, blocker = sync_in_worktree(self.wt, item, base, self.cfg)
        if blocker:
            self.block(item, blocker)
            return
        item['head_sha'] = head
        item['size'], blocker = verify_local_gates(self.wt, item, base, head, self.cfg)
        if blocker:
            self.block(item, blocker)
            return
        if resolve_commit(self.wt, 'HEAD') != head:
            raise QueueError('local checks changed HEAD')
        if not self.current_refs(item):
            return
        if (fetch_base(self.wt, self.ctx.destination, self.cfg['base_branch']) != base
                or self.provider.live_base_sha() != base):
            self.block(item, make_blocker('concurrent-modification', 'base moved during local checks'))
            return
        self.checkpoint(item, 'push')
        blocker = push_synced_head(self.wt, self.ctx.destination, item['branch'], head,
                                   item['remote_tip'], item['sync_mode'] == 'rebase')
        if blocker:
            self.block(item, blocker)
            return
        self.recover(item)

    def inspect(self, item):
        if item.get('native_owned') or item['state'] == 'queued-native':
            item['native_owned'] = True
            pr = self.provider.find_pr(item['branch'], item['pr_number'])
            if not self.identity_ok(item, pr):
                raise QueueError('owned native PR identity changed')
            if pr['merged']:
                self.accept_merge(item, pr)
                return
            # The numbered PR owns the integration; its source ref may be deleted.
        elif not self.current_refs(item) or not self.base_current(item):
            return
        result = self.provider.inspect_ci_and_gates(item, item['pr_number'], item['head_sha'], item['base_sha'])
        outcome = result['outcome']
        if outcome == 'blocked':
            if result['blocker']['kind'] == 'native-evicted':
                item['native_owned'] = False
            self.block(item, result['blocker'])
        elif outcome == 'merged':
            if item['state'] != 'queued-native':
                self.block(item, make_blocker('ambiguous-state', 'PR merged outside checkpoint; inspect provenance'))
            else:
                pr = self.provider.find_pr(item['branch'], item['pr_number'])
                if not self.identity_ok(item, pr):
                    raise QueueError('native merged PR identity changed')
                self.accept_merge(item, pr)
        elif outcome == 'restart':
            used = item.setdefault('restarted', [])
            if used:
                self.block(item, make_blocker('ci-failure', 'clone restart budget consumed'))
            else:
                used.append(result['pipeline'])
                self.checkpoint(item, 'restart', pipeline=result['pipeline'])
                self.provider.wp.restart_pipeline(result['pipeline'])
                self.finish_action(item)
        elif outcome in ('ready', 'native-ready'):
            item.update(state='ready-to-merge', native=outcome == 'native-ready')
        elif outcome == 'queued-native':
            item.update(state='queued-native', native_owned=True)
        elif outcome == 'outdated':
            raise QueueError('provider and Git disagree about current base')
        elif outcome == 'waiting' and getattr(self.provider, 'wp', None) and result.get('detail', {}).get('pipeline'):
            done = item.setdefault('canceled_duplicates', [])
            candidates = self.provider.wp.duplicate_push_candidates(item['branch'], item['head_sha'])
            candidate = next((n for n in candidates if n not in done), None)
            if candidate:
                done.append(candidate)
                self.checkpoint(item, 'cancel-duplicate', pipeline=candidate)
                self.provider.wp.cancel_duplicate(candidate, item['branch'], item['head_sha'])
                self.finish_action(item)

    def merge(self, item):
        if not self.current_refs(item) or not self.base_current(item):
            return
        result = self.provider.inspect_ci_and_gates(item, item['pr_number'], item['head_sha'], item['base_sha'])
        expected = 'native-ready' if item.get('native') else 'ready'
        if result['outcome'] != expected:
            item['state'] = 'waiting-ci'
            return
        item['state'] = 'merging'
        self.checkpoint(item, 'native' if item.get('native') else 'merge')
        if item.get('native'):
            self.provider.enroll_native(item)
        else:
            name = run_git(self.ctx.repo, 'config', 'user.name').stdout.strip()
            email = run_git(self.ctx.repo, 'config', 'user.email').stdout.strip()
            self.provider.merge_pr(item, item['pr_number'], item['head_sha'], item['base_sha'],
                                   item['title'], f'Signed-off-by: {name} <{email}>')
        self.recover(item)

    def step(self, runner_owned=False, through=None):
        with (nullcontext() if runner_owned else self.store.runner_lock()), self.store.ledger_lock():
            self.ledger = self.store.load_ledger()
            item, blocked = next_actionable_item(self.ledger, self.cfg['queue_policy'], through)
            if not item:
                unfinished = any(i['state'] not in ('merged', 'canceled') for i in self.ledger['items'])
                return {'outcome': 'blocked' if blocked else ('waiting' if unfinished else 'idle'), 'item': blocked}
            try:
                self.ctx.check_destination()
                validate_delivery_profile(self.cfg)
                if item.get('pending'):
                    self.recover(item)
                elif item['state'] == 'queued':
                    item['title'] = item.get('title') or run_git(self.ctx.repo, 'log', '-1', '--format=%s', item['source_sha']).stdout.strip()
                    item['state'] = 'preparing'
                elif item['state'] == 'preparing':
                    self.prepare(item)
                elif item['state'] in ('waiting-ci', 'queued-native'):
                    self.inspect(item)
                elif item['state'] == 'ready-to-merge':
                    self.merge(item)
                elif item['state'] == 'waiting-base-ci':
                    result = self.provider.inspect_post_merge_base(item['merge_commit_sha'])
                    if result['outcome'] == 'ready':
                        item.update(state='merged', native_owned=False)
                    elif result['outcome'] == 'blocked':
                        self.block(item, result['blocker'])
            except PublicationConflict:
                self.block(item, make_blocker('concurrent-modification', 'publication target changed before mutation'))
                if item.get('pending'):
                    self.finish_action(item)
            except (QueueError, OSError, ValueError, KeyError) as exc:
                # No command output, response body, or credentials enter the durable ledger.
                if not item.get('pending'):
                    self.block(item, make_blocker('inspection-error', f'{type(exc).__name__}; inspect locally'))
                else:
                    item['last_error'] = type(exc).__name__
            self.save()
            return {'outcome': 'blocked' if item['state'] == 'blocked' else 'progress', 'item': item}
