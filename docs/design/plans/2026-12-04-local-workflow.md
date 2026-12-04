# Merge queue and local development: Ver. 0.9–0.15

Approved 2026-12-04. Infrastructure Ver. labels refer to foundation Tasks 9–14,
not game SemVer. Execute the queue and Ver. 0.9–0.14; document Ver. 0.15 only.

## Global constraints

Noumena development uses Gitea, Woodpecker and Harbor. GitHub integration is
optional. Homelab repository and Flux source stay on GitHub. Defer additional
caches and mirrors. Preserve unrelated edits, gameplay PRs, historic releases
and stable latest. Linux x86_64 client/server and ARM64 server are required;
ARM64 execution may use explicitly labelled isolated user-mode emulation.
Live activation, reviewed project merges and one prerelease rehearsal are
authorized. No stable release or gameplay milestone completion is implied.

## Task 1: Finish merge queue

Resume /tmp/noumena-git-workflow-mq at 45eef70, retaining existing adapters.
Complete config, enqueue, enqueue-manifest, status, step, bounded run, unblock,
and cancel. Shared locks and durable checkpoints bind repository/config/base/head.
Checkpoint before remote mutations; persist retry consumption. Reconcile dropped
push/create/merge responses; never blindly repeat ambiguous mutations. Default
strict serial, dependency ordering, optional independent quarantine. Require
current-head CI/DCO and protected merge, then post-merge main qualification.
Never cancel main, releases or publishers. Optional duplicate cleanup must prove
exact owned feature ref/SHA and allowlisted check-only steps. Optional GitHub
native handoff must distinguish enrollment, eviction and confirmed merge.
Add operator docs/config/Moon coverage. Tests cover real temporary Git repositories,
stacked squash merges, concurrency, conflicts, changed refs, crash recovery and
post-merge failure. Review before integration into v0.3; separately deliver only
reviewed tooling to canonical main, excluding unfinished gameplay.

## Task 2: Ver. 0.9–0.14 audit and completion

9: Verify Harbor images, Compose/Kubernetes, output parity, health, persistence
configuration and graceful shutdown.
10: Verify Gitea source/reviews and local Renovate. Diagnose Harbor lookup timeouts
and fix scoped egress/TLS/auth. Record unavailable GitHub metadata in backlog.
11: Verify rootless dedicated CI, existing limits, CI/DCO and nightly jobs. Resolve
clone expiry with a Noumena-scoped read-only clone credential, not global TTL.
12: Verify Linux archives, Gitea releases, Harbor multiarch images, checksums,
source manifests, immutable tags, draft recovery and stable-latest protection.
13: Reconcile current docs/ADRs/checklists with local-first rules; retain history.
14: Activate reviewed changes via existing GitOps, prove failing/passing protection,
queue recovery, Renovate PR, nightly artifact retrieval and a local prerelease.
Audit existing components before changing them. Preserve unrelated workloads.

## Task 3: Ver. 0.15 backlog documentation

Collect unresolved infrastructure deferrals from queue review, foundation and
migration records. Deduplicate; exclude completed work and gameplay. Record source,
reason, prerequisites, outcome, acceptance and status per item. Link originating
instructions to canonical entries. Documentation completion is not implementation.

Use the [Ver. 0.15 infrastructure backlog](ver-0.15-backlog.md) for deferred work, including
[atomic ARM64 evidence publication](ver-0.15-backlog.md#b06--atomic-publication-of-arm64-smoke-evidence) and the [clone extension's pull credential](ver-0.15-backlog.md#b07--dedicated-pull-only-harbor-credential-for-the-clone-extension).

## Verification and delivery

Run skill/backend/release tests, applicable full CI, lint and licensing. Record
commits, pipeline IDs, digests and actual outcomes. Prepare and merge a release
commit before tagging the next unused patch prerelease of canonical main (currently
v0.0.2-alpha.N). Download and verify both archives and image manifests. Prove amd64
native and ARM64 emulated smoke behavior. Do not move tags or stable latest.
