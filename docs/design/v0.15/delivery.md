# v0.15 delivery, review and handoff

This document plans future implementation. The approved current work is documentation only.

## Work lanes

| Lane | Ownership | Prerequisite |
|---|---|---|
| Integrator | Campaign interfaces, observation, persistence, shared definitions and roots | Qualified v0.14 |
| Progression/content | Research, ambitions, presets, catalog reachability and authored examples | Shared observer/definition contracts |
| Experience | Tutorials, codex, dashboards, explanations, accessibility and localisation | Domain queries and structured reasons |
| Authoring | Package editing, validation, isolated preview and export | Public package schemas and admission |
| Qualification | Campaign playthrough, compatibility, multiplayer, performance and handoff | Playable slices |

The integrator owns shared codecs and root registrations. Domain owners request changes through the common contract rather than defining incompatible local versions. Agents are not alone and must preserve other work.

## Dependency graph

```mermaid
flowchart TD
    A[T15-00 baseline and contracts] --> B[T15-01 progression audit]
    A --> C[T15-02 ambition observers]
    B --> D[T15-03 campaign starts]
    C --> D
    D --> E[T15-04 tutorials and codex]
    A --> F[T15-05 dashboards and forecasts]
    E --> G[T15-06 presentation accessibility localisation]
    F --> G
    B --> H[T15-07 authoring and sample packages]
    C --> H
    G --> I[T15-08 compatibility and long campaigns]
    H --> I
    I --> J[T15-09 whole-game qualification]
    J --> K[T15-10 v1.0 handoff]
```

## Review approach

Review the actual new-player flow, not only screenshots. Ask whether the player can locate a need, understand a cause, choose an action, see its cost, observe the result and recover from failure. Reviewers must also verify that dashboards and lessons use public authoritative paths rather than privileged shortcuts.

Content review traces every ambition back through obtainable prerequisites. Technical review verifies idempotent observers, bounded queries, permissions, stable IDs and migrations. Accessibility review exercises interactions, not only palette values.

## Work package evidence

Every task supplies owned paths, consumed and produced interfaces, acceptance IDs, commands and results, save fixtures, relevant UI captures, performance observations and unresolved limitations. A source diff without the promised player flow is incomplete.

## Final handoff

The v1.0 handoff includes exact source/package hashes, complete compatibility policy, accepted limitations, minimum-spec evidence, campaign walkthroughs, native/WASM sample-mod results, supported locale/asset coverage, distribution build provenance and remaining legal/publication gates. It does not create a release tag or claim publication.

## Scope protection

Do not turn optional ambitions into a forced campaign ending. Do not postpone all earlier UI to this milestone. Do not add orbital scope. Do not count unreachable recipes to meet the content floor. Do not mark old unsupported measurements as new integrated qualification.

Read the [future workplan](../plans/2026-12-09-v0.15.md) for task-level dependencies and test expectations.
