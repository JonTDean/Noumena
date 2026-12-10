# v0.13 delivery and agent handoff

This is a future implementation handoff. Writing this document does not execute its tasks.
The [workplan](../plans/2026-12-09-v0.13.md) supplies package dependencies and proposed file ownership.

## Prerequisite receipts

Require a qualified v0.11/v0.12 base containing canonical IDs, resource transactions, clock, household
places, health/anatomy basics, manual workshops, actual server integration, and supported migration.
Record exact SHA, package schemas, protocol/API versions, dirty status, and known limitations.
Do not implement against an old v0.4-only baseline or overwrite another agent's worktree.

The current source observations are a snapshot. Reconcile them at implementation start and retain
acceptance requirements even where upstream work has already repaired a gap.

## Staged outcomes

| Stage | Packages | Player outcome | Exit evidence |
|---|---|---|---|
| A: authority and explanations | P13-00 through P13-03 | Individual decisions and facts affect real actions | S13-01, S13-02 |
| B: households and generations | P13-04 through P13-06 | Families, learning and aging operate coherently | S13-03 through S13-05 |
| C: institutions and culture | P13-07, P13-08 | Groups act within mandates and traditions matter | S13-06, S13-07 |
| D: capabilities | P13-09 through P13-11 | Manual care, adaptations and abilities are obtainable | S13-08 through S13-10 |
| E: continuity | P13-12 through P13-14 | Estates, save/mod/network continuity and scale qualify | S13-11, S13-12 |

UI work accompanies each stage; StageE is not the first time these systems become operable.

## Ownership lanes

Integrator owns shared SDK shapes, phase registrations, host transactions, save migrations and root
modules. Agency/social owner owns motives, facts, relationships, beliefs and their dossier sections.
Life/community owner owns families, education, institutions, disputes and associated views.
Clinical/capability owner owns procedures, genetics, abilities and their views. Rotate a completed
lane into independent qualification rather than requiring five concurrent workers.

Workers are not alone in the codebase. They must not revert another lane's changes. Shared interfaces
change only through an amendment recording affected consumers and tests. Root/manifests remain the
integrator's responsibility even when a domain needs a new registration.

## Work package evidence

Every claim records task ID, owner, base/dependency SHAs, owned paths, interfaces consumed/produced,
meaningful failing test, implementation commit, passing command/output, scenario artifact, review,
and remaining limitations. A model-only test is labelled model-only.

An implementation package can be rejected independently when its invariants or UI behaviour fail.
Do not combine unrelated background, clinical, and social fixes into one unreviewable commit.

## Review focus

1. An order contrary to belief executes when valid; danger is not quietly treated as impossible.
2. A retry, reload or focus change does not duplicate children, effects, XP, supplies or estates.
3. An absent witness never acquires direct knowledge through an unrestricted projection.
4. A clinical interruption does not refund irreversible spent costs or erase injury.
5. Advanced content is reachable through the manual v0.13 economy.
6. Biological age changes only with simulation time and the explicit rate.
7. Legacy mod writes preserve fields they cannot represent.
8. Large populations keep processing social and lifecycle work with bounded backlog.

## Allowed implementation decisions

Private helper names, equivalent internal indexes, and visual spacing may be chosen within the
existing architecture. Interface semantics, player authority, age/calendar units, content scope,
resource custody, and release budgets require documented amendments rather than local reinterpretation.

Numeric content tuning may change after playtesting, but a changed cost or duration must update
catalogs, UI explanation, migration implications and pinned acceptance fixtures. Never describe a
newly selected balance value as measured until an actual playtest or benchmark supports it.

## Handoff to later versions

v0.14 consumes manual recipe definitions, institution demand, capability costs, clinical records,
and exact-person travel semantics. v0.15 consumes durable achievements and explanation hooks.
Supply those interfaces and sample definitions; do not tell later agents to recreate this milestone's
systems as new faction, anomaly, or campaign-specific implementations.

## Release boundary

All exit boxes remain unchecked until future evidence exists. Hosted CI, commit/merge, tagging and
publication are separate authorised lifecycle steps. This packet alone establishes no gameplay release.
