# Ver. 0.15 — Infrastructure backlog fulfillment

## Status and scope

Documented 2026-12-04; implementation deferred by the owner. This is an
infrastructure work package, not game version 0.15. Completing this document
never satisfies the implementation acceptance criteria below.

Source of scope: [approved execution plan](2026-12-04-local-workflow.md).
All entries are unassigned to an execution date. Fulfill prerequisites and review
the concrete change before activation; preserve existing releases and gameplay.

## B01 — Persistent Cargo/build caching

- Status: deferred; priority: after the uncached workflow qualifies.
- Source: local-first migration's optional cache proposal and Ver. 0.11.
- Reason: owner selected local workflow only for this pass.
- Existing candidate: application branch `chore/ci-cargo-cache`; infrastructure
  branch `chore/noumena-ci-cache`. Recheck both before reuse.
- Prerequisites: qualified storage/capacity, reviewed admission policy, bounded
  cleanup, exclusive command-tree locking and isolated unprivileged check steps.
- Outcome: reuse dependencies/build outputs without sharing publishing credentials.
- Acceptance: cold/warm checks agree; concurrent writers serialize; invalidation,
  low-space handling and cleanup preserve active jobs; measured time/storage benefit.

## B02 — Dependency, tool and image mirrors

- Status: deferred; priority: after B01 has measured remaining download costs.
- Source: Ver. 0.9–0.14 external-access decision.
- Reason: upstream downloads remain allowed; no airgap is promised.
- Prerequisites: inventory required upstream inputs, capacity/retention policy,
  source checksums, provenance, refresh ownership and licence obligations.
- Outcome: normal builds can use validated local copies of required inputs.
- Acceptance: reproduce a selected clean build with the relevant upstream blocked;
  stale/missing/tampered artifacts fail clearly; verify refresh and rollback.

## B03 — Optional GitHub integration qualification

- Status: deferred; priority: after local release qualification.
- Source: [optional GitHub path](../../ci.md#optional-github-path), ADR 0008,
  and queue provider compatibility.
- Reason: GitHub access/rate limits and costs must not gate local development.
- Prerequisites: available GitHub access and explicit selection of exported refs
  and hosted runs; budget approval where spending is required.
- Outcome: explicit reviewed-ref exports, hosted verification and versioned GHCR
  publication remain available without becoming an automatic fallback.
- Acceptance: reject divergent refs/moved tags; normal pushes trigger no hosted
  jobs; an explicitly selected export/dispatch preserves source and asset identity.
  Qualify native GitHub queue enrollment, eviction and merge recovery on a test
  repository. Retain historical GHCR aliases; alias updates need a separate choice.

## B04 — Native Windows/macOS delivery

- Status: deferred; priority: when platform runners are available.
- Source: Linux-first acceptance decision and the optional platform release paths.
- Reason: the current local release contract requires Linux only.
- Prerequisites: suitable licensed native hardware/runners, operating costs and
  platform-specific dependency/toolchain qualification. Signing requires its own
  identity/credential decision; do not imply signed distribution.
- Outcome: verified client archives for Windows x86_64 and macOS ARM64.
- Acceptance: native build/runtime tests, archive/checksum/source verification,
  startup/shutdown checks and downloadable platform artifacts; record unsigned
  status unless separately qualified signing is implemented.

## B05 — Unavailable GitHub-dependent update metadata

- Status: deferred where upstream access is unavailable; priority: restore once
  access permits. This does not defer Gitea or Harbor connectivity repairs.
- Source: local Renovate logs and Ver. 0.10.
- Reason: GitHub token/rate availability must not stop unrelated local updates.
- Prerequisites: inventory affected dependencies and approved scoped access or a
  qualified alternative metadata source.
- Outcome: restore affected update checks without adding a hosted CI dependency.
- Acceptance: affected dependency lookups and representative update PRs succeed;
  unrelated registries continue operating during a simulated GitHub outage;
  missing coverage stays visible rather than being reported as fully checked.

## Intake and traceability

New infrastructure deferrals from implementation/review must be added here with:
source, status, reason, priority, prerequisites, outcome and observable acceptance.
Use one canonical entry per outcome and link it from the originating instruction.
Resolve completed entries with evidence rather than deleting their history.

Excluded: gameplay deferrals (water levelling, post-1.0 systems), unfinished
v0.3 work, migration of the homelab Flux source, and unrelated storage/recovery
projects. These retain their own scope and are not silently added to Ver. 0.15.
