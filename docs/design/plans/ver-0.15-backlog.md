# Ver. 0.15 — Infrastructure backlog fulfillment

## Status and scope

Documented 2026-12-04; implementation deferred by the owner. This is an
infrastructure work package, not game version 0.15. Completing this document
never satisfies the implementation acceptance criteria below.

Source of scope: [approved execution plan](2026-12-04-local-workflow.md).
All entries are unassigned to an execution date. Fulfill prerequisites and review
the concrete change before activation; preserve existing releases and gameplay.

Required live qualification stays with [Ver. 0.9–0.14](2026-12-04-local-workflow.md).
It includes protected merges, scoped clone and Harbor access, nightly artifact
retrieval, and the prerelease rehearsal with native amd64 and isolated ARM64 evidence.
The dedicated Renovate pull-only credential and bounded repository scan were
verified on 2026-12-04. The final-main refresh and exact-head CI and DCO
checks for PR 24 follow documentation delivery and remain required in
Ver. 0.10 and Ver. 0.14. The documentation delivery PR records the
outcome after the checks run.
[Local forge and Renovate evidence](../2026-12-04-local-stack-qualification.md#local-forge-and-renovate)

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

## B06 — Atomic publication of ARM64 smoke evidence

- **Status and priority.** Deferred to a follow-up after local release
  qualification. Review before relying on the helper for repeated rehearsals.
- **Source.** The 2026-12-04 ARM64 smoke review for
  [foundation release tooling](2026-11-28-v0.0-foundation.md#task-12-release-tooling-release-gate-and-release-pipelines).
  The write is in `tools/ci/arm64_smoke.py` at source commit `60a79ed`,
  which contains the approved emulator provenance fix.
- **Reason.** Interruption or a full filesystem during the current exclusive
  write can leave truncated JSON at the final path. Its existence blocks a
  retry even when the emulated runs succeeded.
- **Prerequisites.** Verify the destination filesystem supports atomic
  publication that preserves an existing path. Keep the current JSON schema
  and add a local fixture that can fail a write before publication.
- **Outcome.** A successful invocation makes the complete, validated JSON
  visible in one operation. The operator can retry after an interrupted or
  failed write, and existing evidence remains intact.
- **Acceptance.** Force a write failure or interruption before publication,
  then retry successfully at the same destination. Verify that an occupied
  destination remains byte-identical and two concurrent publishers yield one
  complete JSON record. Check that the published schema and parity evidence
  match the current contract.

## B07 — Dedicated pull-only Harbor credential for the clone extension

- **Status and priority.** Deferred until the owner authorizes a dedicated
  credential. Qualify the replacement before removing the extension's
  reference to the current pull Secret.
- **Source.** The 2026-12-04 clone-extension activation decision for
  [Ver. 0.14](2026-11-28-v0.0-foundation.md#task-14-forge-and-homelab-wiring-and-the-first-release-owner-confirms-each-step).
- **Reason.** The authorized implementation reuses the existing Noumena CI
  publisher credential through the kubelet's `imagePullSecrets` mechanism.
  The extension process receives no publisher credential mount or Kubernetes
  API access.
  A dedicated pull-only identity reduces the privileges of the pull credential.
- **Prerequisites.** Approve a dedicated Harbor robot scoped to repository
  pulls in the `noumena` project. Confirm its only grant is repository pull
  and record the exact image digest for the change.
- **Outcome.** The kubelet pulls the pinned clone-extension image using the
  dedicated robot through a strict-scope SealedSecret bound to its exact name
  and the `apps` namespace. CI publishing retains its existing identity.
- **Acceptance.** Verify an authenticated pull of the pinned
  `noumena/clone-secret` image with the new credential. Inspect the live Pod
  template and account to confirm the publisher pull Secret is no longer
  referenced by the extension, its credential remains absent from process
  mounts and environment, and the process has no Kubernetes API access.
  Verify existing CI publishing still works. Handle any publisher credential
  rotation or revocation as a separate change after both proofs succeed.

## B08 — Reciprocal cancellation during concurrent Woodpecker PR starts

- **Status and priority.** Deferred for a shared CI upgrade or reviewed upstream
  patch. The protected queue canary and its live qualification remain required
  for [Ver. 0.14](2026-12-04-local-workflow.md).
- **Source.** On 2026-12-04, two runs for the same
  [Noumena PR 26](https://git.obaven.org/jdean/Noumena/pulls/26) head
  `8e5726271578af0ed9ea49ec766fe2079d44d18a` never started. Each run listed
  the other under `cancel_info.superseded_by`. [Run 128](https://ci.obaven.org/repos/6/pipeline/128),
  [run 129](https://ci.obaven.org/repos/6/pipeline/129).
- **Reason.** Woodpecker 3.15.0 checks active PR runs for the same event and
  refspec. It skips its own pipeline ID and has no age check, so overlapping
  starts can each cancel the other. [Pinned cancellation code](https://github.com/woodpecker-ci/woodpecker/blob/v3.15.0/server/pipeline/cancel.go#L108-L149)
- **Current workaround.** After rechecking the exact PR head and base and
  confirming there was no active matching or newer PR run, the operator
  requested one rerun of 129. The child remains subject to the normal CI and
  protection gates. [Rerun 131](https://ci.obaven.org/repos/6/pipeline/131)
- **Prerequisites.** Review the shared CI upgrade or upstream patch and
  reproduce the overlapping starts against isolated test state with the
  repository's PR auto-cancellation setting enabled.
- **Outcome.** The newest matching PR run survives an overlapping start and
  proceeds to checks while superseded work is canceled.
- **Acceptance.** Exercise both scheduling orders for two concurrent starts
  on the same PR event and refspec. The newest run must survive and reach its
  checks, the older run must record the newest run as superseder, and active
  runs on unrelated refs or events must remain untouched.

## Intake and traceability

New infrastructure deferrals from implementation/review must be added here with:
source, status, reason, priority, prerequisites, outcome and observable acceptance.
Use one canonical entry per outcome and link it from the originating instruction.
Resolve completed entries with evidence rather than deleting their history.

Excluded: gameplay deferrals (water levelling, post-1.0 systems), unfinished
v0.3 work, migration of the homelab Flux source, and unrelated storage/recovery
projects. These retain their own scope and are not silently added to Ver. 0.15.
