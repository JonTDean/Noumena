# v0.5 agent handoff and ownership

> **2026-12-08 integration:** Read the [active-worktree transition note](integration-2026-12-08.md) before implementation.
> It supersedes the older v0.4-only baseline/API and absent-networking assumptions below.

## Start here

The owner requested a detailed **specification and workplan**, not gameplay changes in this turn.
Antigravity Gemini neon-4 is finishing v0.4. Do not message that agent through external services,
modify its worktree, stage its files, stop its builds, or assume its uncommitted state is qualified.
The owner expects other agents to implement v0.5 while this assistant is occupied with Myisha.
No Myisha work or cross-project changes belong to this packet.

Read [spec](../2026-12-07-v0.5-living-settlements.md), [contracts](contracts.md),
[workplan](../plans/2026-12-07-v0.5-living-settlements.md), then [validation](validation.md).
Current milestone authority is [roadmap](../../roadmap.md) and [v0.5](../../versions/v0.5.md).

## Prerequisite packet from v0.4

Obtain/reconstruct from repository evidence without disturbing active work:
- Exact final commit, branch, base, dirty status, task ledger and known limitations.
- CI/local check commands and results attributable to that exact commit.
- Mod API version, save format integer, package schema revisions, native/WASM backend choice.
- Save fixtures with populated charter, moving/working pawns, carried goods, blueprints and custom mod.
- Totals for ground/carried/inventory goods and IDs; expected continuation hashes at fixed ticks.
- Actual job/reservation semantics, final furniture representation and authoritative roster identity.
- Performance configuration, raw samples, active subsystem counters and reference hardware.
- A playable build or repeatable launch command and any current UI issues.

The latest inspected source is documented in spec §2. Recheck every item; do not demand another agent
reimplement v0.4 to match this observation. If the final base removes a gap, mark that reconciliation
item resolved and retain the relevant v0.5 regression requirement.

## Baseline and isolation

T00 cannot be signed off until a coherent v0.4 handoff exists. Documentation, fixture design and
read-only review can proceed meanwhile. Create the v0.5 implementation worktree from that exact
qualified commit, using the repository git/worktree skills. Bring this documentation packet as a
reviewable docs change; do not merge the old v0.1 checkout wholesale into the new base.
Do not replace the expanded v0.4 milestone document with the older checkout's shorter version:
apply only its two milestone-reference shifts (Events→0.6; combat→0.9).

Before cherry-picking the packet, compare final upstream docs. Preserve its newly released status,
expanded Avatar/Colony scope, art and package work. Adapt links and paths in T01 if the final v0.4
has mechanically reorganized them, and record old→new paths in the ledger. API changes need one shared
contract amendment before dependent agents continue, not independent interpretations.

## Ownership lanes

| Lane | Exclusive responsibilities | Dependency |
|---|---|---|
| Integrator | T00–T03; SDK schemas/codecs; host atomicity; root modules/manifests; scheduler; final migration/qualification | v0.4 handoff |
| Places | T04–T06, T16, T18; buildings, rooms, housing, environment and place UI | shared contract freeze |
| People | T10–T15, T17; identity, memories, relations, faith, care, population, education and people UI | shared contract freeze; places/goods for care |
| Economy | T07–T09, T19–T26; goods, recipes, machines, power, road/rail and economy UI | shared contract freeze; buildings |
| Reviewer/qualification | T27–T31 evidence and independent review; cannot silently alter shared contracts | stage delivery |

These are responsibility lanes, not a requirement for five concurrent agents. With four slots, use
an integrator plus three domain agents; rotate a completed domain slot into independent review.
The integrator owns shared files even when another agent requests a new registration. Agents are not
alone in the codebase: never revert other agents' edits; accommodate them through agreed interfaces.
Each worker gets a scoped task and exact owned paths from the workplan, not the entire milestone.

## Execution and review protocol

1. Record claimed task, owner, base SHA and owned paths in a progress ledger before editing.
2. Read the task dependencies and actual interfaces; do not implement against absent imagined APIs.
3. Add meaningful failing tests, implement, verify targeted tests and compatibility, then request review.
4. Include evidence: before failure, after success, commands, commit, fixtures and known limitations.
5. Integrator validates cross-domain changes and deterministic continuation before opening next stage.
6. Update ledger with review disposition and exact commit. Never equate code presence with acceptance.
7. Use small commits and local-first forge/CI conventions. Push/PR/merge/release only within the owner's
   current authorization; this planning request does not publish anything.

Suggested ledger columns: task, state (unclaimed/active/review/blocked/done), owner, dependency SHAs,
commit, test command/result, artifact path, review result, remaining issue, next action.
A task is blocked only for its real prerequisite, not because another independent lane is busy.

## Internal stage gates

- A: T00–T03, data/command/accounting truth established.
- B: T04–T09, T16, T18–T19; small colony has actual homes and production.
- C: T10–T15, T17; people and institutions influence that colony.
- D: T20–T21 plus relevant T26 UI; functioning industry.
- E: T22–T26; physically coherent cargo/passenger road and rail.
- F: T27–T31; full save/mod/performance/playtest qualification.

Stage B includes environmental task T16 despite its numeric position; tasks are topologically sorted
by dependencies, not blindly run by number. Stages may overlap in independent lanes but cannot be
reported complete with incomplete dependencies. UI accompanies each stage, not a deferred polish pass.

## Escalate vs resolve

Implementers may choose private helper names, equivalent data layouts and visual spacing within the
existing UI design. They may not change player authority, drop advanced transport/society from v0.5,
move v1.0, guess legacy goods ownership, disable social processing at scale, or lower release budgets
without a documented review and owner scope decision. Missing external assets can use labeled alpha
placeholders, but final visual readiness remains a gate.

## Review resolutions

The builder review resolved cancellation operating costs, discrete rail stopping, real health causes
and unrecoverable legacy furniture identity in spec §17. The cross-document check additionally fixed
live pagination (bounded pinned projections), early furnishing rendering (T04/T18), research UI
ownership (T17) and transaction-test dependency (T02 independent of T03 request caching).

## Planning deliverable state

The packet does not report v0.4 or v0.5 as released. It records source inspection and a builder review.
Gameplay checks below are future implementation obligations. Documentation validation results are
reported by the assistant separately; do not copy them as evidence of working gameplay.
