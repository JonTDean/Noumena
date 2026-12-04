# Merge queue operators

Use `scripts/merge_queue.py` to serialize authorized integration from independent
agent worktrees or ordered slices. Enqueue is an ownership declaration for the
feature branch and authorizes its configured synchronization when `step`/`run`
is invoked. It does not replace review or authorize merging by itself: run only
within the user's existing merge authorization. The queue never changes the
agent's branch, index, or checkout; it prepares detached commits in a separate
worktree. It preserves feature branches after merge.

## Commands and states

Run from the repository (or append `--repo /path/to/repository`):

```sh
python3 -B .agents/skills/git-workflow/scripts/merge_queue.py config
python3 -B .agents/skills/git-workflow/scripts/merge_queue.py enqueue \
  --branch feat/example --title 'feat: example'
python3 -B .agents/skills/git-workflow/scripts/merge_queue.py enqueue-manifest \
  --manifest /path/to/slices.json
python3 -B .agents/skills/git-workflow/scripts/merge_queue.py status
python3 -B .agents/skills/git-workflow/scripts/merge_queue.py step
python3 -B .agents/skills/git-workflow/scripts/merge_queue.py run \
  --through mq-0002 --max-steps 100 --max-seconds 3600 --poll-seconds 45
python3 -B .agents/skills/git-workflow/scripts/merge_queue.py unblock --id mq-0002
python3 -B .agents/skills/git-workflow/scripts/merge_queue.py cancel --id mq-0002
```

`config` validates local identity and prints fingerprints without secrets; it
explicitly reports that connectivity was not queried. `status` is read-only.
`enqueue` pins the local/remote feature tips (fetching an existing remote feature
ref); it does not publish. `step` performs one non-sleeping transition, including
its bounded Git/API operations (120 seconds per Git/gh call, 60 seconds per
HTTPS request, 900 seconds per local check). A run deadline is checked between
transitions, so an in-progress transition may exceed that deadline. Timed-out
local-check descendants require operator inspection before resume. `run` holds the exclusive runner lock throughout
its bounded loop and prints JSONL only when results change. Stop with Ctrl-C;
checkpoints survive. `--through` restricts eligibility to that item and its
predecessors; unrelated later items cannot publish. Strict serial stops at every
unsatisfied earlier dependency. No queue command deletes a remote branch.

States distinguish `queued`, `preparing`, `waiting-ci`, `ready-to-merge`,
`merging`, `queued-native`, `waiting-base-ci`, `merged`, `blocked`, and `canceled`.
Only `merged` means the forge confirmed the exact merge and the configured base
qualification succeeded. Native enrollment is not a merge. Canceling an item
does not close its PR or cancel CI. Native items, merged items and unresolved
remote mutations cannot be canceled locally.

Exit codes: 0 = command/step completed (possibly still waiting), 1 = input,
configuration or transport error, 2 = concrete queue blocker, 3 = runner already
active, 4 = bounded run stopped with work remaining. Always inspect item state;
a successful `step` does not mean integration is complete.

## Configuration and identity

The checked-in `.agents/git-workflow-queue.json` supplies repository policy.
An optional `<git-common-dir>/merge-queue/<base-slug>/config.json` overlays it;
keep this credential-free and identical for every linked worktree. The effective
config, canonical Git common directory, remote destination and target branch
are bound into the ledger. Fetch and push must resolve to the same single remote
URL, whose repository must match the forge. Config drift or differing worktree
profiles stop execution. The resolved destination is pinned for Git reads, writes
and reconciliation; changing its remote alias during a running process blocks
new transitions, and a concurrent alias change cannot redirect a checkpointed
push. Git `url.*.insteadOf` and `pushInsteadOf` rules are unsupported: binding and every transport operation
reject them before Git can rewrite an already-resolved destination a second
time. Bases with colliding filesystem slugs fail identity validation rather than
sharing a queue silently.

Choose `queue_policy` **before intake**: `strict-serial` is default;
`quarantine-independent` may continue unrelated items after branch conflicts or
failed PR checks. Dependents still wait. A failed post-merge base qualification
or ambiguous merge/native mutation blocks the entire queue under either policy.
There is deliberately no mid-run policy override.

Core settings: `provider` (`gitea` or `github`), `remote`, `base_branch`,
`merge_method` (`squash`, `merge`, `rebase`), `default_sync_mode`, `require_signoff`,
`conventional_title_pattern`, `max_title_length`, `max_lines`, `max_files`, and
`local_checks` (argument arrays, or explicitly trusted shell command strings).
Local checks run in the detached queue worktree. Rebases explicitly disable `rebase.updateRefs`, including
for unchecked-out owner branches. Failed checks expose only their
index and exit code; outputs are never copied into the ledger. Dirty files and
changed HEAD are retained for inspection. Size exceptions require a written
item justification; binary acceptance requires exact path and blob OID.

Gitea settings: `host`, `repo` (`OWNER/REPO`), `required_contexts`,
`stage_as_wip`, `token_env`. Gitea delivery requires nonempty status contexts, a
configured Woodpecker HTTPS repository, and nonempty base qualification steps;
invalid effective profiles block before any remote mutation. Woodpecker: `url`, `repo_id`, `token_env`,
`post_merge_base_steps`, `restart_expired_clone_once`, and
`cancel_duplicate_push_workflows`. Credentials come from `GITEA_TOKEN` or
`GITEA_TOKEN_FILE`, and `WOODPECKER_TOKEN` or `WOODPECKER_TOKEN_FILE` (one of each).
Custom TLS trust uses `SSL_CERT_FILE` or `REQUESTS_CA_BUNDLE`. No inline tokens,
credential-bearing remote URLs, raw API bodies or subprocess output are printed.

GitHub settings: `repo`, `native_queue` (`auto`, `require`, `off`), and required
`post_merge_workflow_ids` (nonempty positive numeric GitHub Actions workflow IDs).
Exact merge-SHA `push` runs on the configured base must complete successfully for
every configured workflow before qualification. Missing evidence waits; failures,
identity mismatches or truncated history block. Authenticate
`gh` separately. Serialized fallback requires a strict branch protection rule,
complete current-head required status checks, resolved review threads and clean
merge state. The adapter fails closed for ruleset-only policies, missing check
contexts or more than 100 check/review-thread records. Native enrollment requires
ready checks and approved reviews; the native queue supplies base freshness, so
its protection need not enable strict head-update checks. See [GitHub merge queue
semantics](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-a-merge-queue).
Subsequent polling detects eviction without re-enrolling. Native ownership
survives errors and deleted source refs until verified eviction or successful
qualification of a confirmed merge. An existing native/merge/base-CI owner takes
priority over earlier rows unblocked from quarantine. A prefix excluding that
owner stops instead of selecting another integration. A delayed entry/auto-merge
response can conservatively block for inspection. The `local`
provider exists solely for injected offline test transports; CLI runners reject it.

## Independent and stacked intake

```json
{
  "chain": true,
  "items": [
    {"branch": "feat/slice-one", "title": "feat: slice one"},
    {"branch": "feat/slice-two", "title": "feat: slice two"}
  ]
}
```

All rows are pinned/validated before any ledger insertion. Chained manifests
record dependencies and the original predecessor tip automatically, so squash
integration of slice one transplants only slice two with `rebase --onto`. For
separate enqueue calls, supply `--depends-on` and `--predecessor-tip` explicitly
when the second branch contains the first. `chain: false` allows independent
rows. Omitted title/body preserve existing authored PR fields; explicit empty
body requests clearing it. Publication checkpoints record precisely the requested
fields, operation kind and expected PR number/head. Rediscovery cannot turn a
planned create into an edit or retarget an edit; a changed precondition blocks
before mutation. Recovery checks the original target and requested fields before
advancing. Item options include `source_sha`, `pr_number`, `body`/`body_file`,
`mechanical_paths`, `size_exception`, `accepted_binaries`, and sync metadata.

Synchronization modes:

- `rebase`: independent rebase or predecessor-aware `--onto`; an owned published
  branch may be rewritten only with an explicit exact-tip lease.
- `merge`: signed integration merge, preserving published history.
- `none`: require the current target to be an ancestor already.
- `bridge`: require `predecessor_tip` and `expected_tree`, verify identical
  predecessor/base trees, then link history and verify the resulting tree.

The queue captures the feature tips at intake. Any subsequent agent/remote
feature edit blocks publication/merge; cancel and enqueue a freshly reviewed
item rather than substituting a new SHA. Base advancement triggers preparation
and fresh current-head checks before any protected merge. No remote force push
is performed without the exact captured lease. Local branches remain unchanged.

## Recovery and CI preservation

Shared storage is `<git-common-dir>/merge-queue/<base-slug>/` with `queue.lock`,
`runner.lock`, atomic/fsynced `ledger.json`, diagnostic `checkpoints/`, and a
queue-owned `worktree/`. The ledger is authoritative. Every external mutation
has durable intent before execution; retry consumption is saved before restart.
After a crash, invoke `step` to reconcile the exact pushed ref, discovered PR,
confirmed merge, or native membership. A stale checkpoint file alone cannot
cause replay. An absent or inconsistent result blocks; the queue never retries
an ambiguous push, PR create, merge or enrollment blindly.

Use `unblock` after fixing the external cause without changing pinned identity.
Unblocking a pending operation only repeats **read-only reconciliation**, not
the mutation. Post-merge unblock resumes base qualification. A dirty queue
worktree must be inspected and preserved/repaired by its operator before resume.
For a changed feature, title, size exception or policy, cancel a resolvable item
and re-enqueue under the reviewed configuration. Config changes require restoring
the original profile to finish/cancel old items first. If a mutation remains
ambiguous, stop and resolve its forge/Git evidence; do not delete checkpoints,
clear a pending field or edit the ledger to force progress. Archiving/migrating
an old queue is a separate manual recovery after all external effects are known.

Optional cleanup only cancels active exact-ref/exact-SHA feature **push** runs,
after the authoritative PR pipeline is registered, with complete allowlisted
check-only workflow/step names. Main, configured target, release branches, tags,
PR runs, publishers and unknown steps are preserved. Allowed workflow names are
`ci` and `branch-dco`; child names must be `fetch-main`, `clone`, `ci`, or `dco`.
Only an exact first-attempt clone-token-expiry signature may request one durable
restart per item. Base/release/publisher runs are never restarted or canceled.
A missing base pipeline remains waiting; a failed base pipeline stops delivery.

## Verification and scope

`moon run root:skill-test` runs Python unittest coverage with real temporary Git
repositories, local bare remotes, process locks and mocked forge/CI transports.
It never mutates a live forge. Tests cover stacked squash delivery, owner/base
ref races, conflicts, local evidence preservation, retry consumption and dropped
write responses. Passing these tests is local implementation evidence; verify
live branch protection, required contexts, credentials and actual pipelines
separately before production delivery. Existing GitHub releases and publishers
are outside queue cleanup scope.
