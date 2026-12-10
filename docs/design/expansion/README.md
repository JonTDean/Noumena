# Noumena expansion planning library — v0.11–v0.15

Date: 2026-12-09. Status: **documentation only; all five milestones planned**.
This packet defines future gameplay and delivery expectations. It changes no executable versions,
publication state, saves, game rules or runtime configuration. Read the evidence distinctions in
[baseline](baseline.md) before interpreting historical release claims.

## Reading routes

- Product review: this guide → [principles](principles.md) → each version's specification and workflows.
- Engineering: [baseline](baseline.md) → [contracts](contracts.md) → version architecture/interfaces → delivery/workplan.
- Content design: [progression](progression.md) → version content/UI → interactions and validation.
- Qualification: [decisions](decisions.md) → version validation → future workplan evidence requirements.

| Version | Dossier | Future workplan | Release expectations | Core result |
|---|---|---|---|---|
| 0.11 | [Connected Simulation](../v0.11/README.md) | [Tasks](../plans/2026-12-09-v0.11.md) | [Milestone](../../versions/v0.11.md) | One authoritative playable world |
| 0.12 | [Settlement & Survival](../v0.12/README.md) | [Tasks](../plans/2026-12-09-v0.12.md) | [Milestone](../../versions/v0.12.md) | Resources, shelter, water and health sustain colonies |
| 0.13 | [People & Society](../v0.13/README.md) | [Tasks](../plans/2026-12-09-v0.13.md) | [Milestone](../../versions/v0.13.md) | Distinct lives and institutions have consequences |
| 0.14 | [Industry & World Networks](../v0.14/README.md) | [Tasks](../plans/2026-12-09-v0.14.md) | [Milestone](../../versions/v0.14.md) | Physical production and transport connect living worlds |
| 0.15 | [A Complete Campaign](../v0.15/README.md) | [Tasks](../plans/2026-12-09-v0.15.md) | [Milestone](../../versions/v0.15.md) | Coherent progression, content, authoring and qualification |

## Roadmap and prerequisites

```mermaid
flowchart TD
    Old[Audited existing baseline] --> I[v0.11 Identity goods commands time]
    I --> S[v0.12 Settlement survival water]
    I --> P[v0.13 Individual and shared lives]
    S --> P
    S --> N[v0.14 Industry transport worlds]
    P --> N
    I --> C[v0.15 Campaign and authoring]
    S --> C
    P --> C
    N --> C
    C --> R[v1.0 Release qualification]
```

Identity/accounting precede every system that moves a person or possession. Physical needs and
places precede their richer social meanings. Water topology precedes navigable canals and boats.
Manual production makes medicine, genetics and abilities obtainable before automation. Campaign
qualification exercises all systems together. Parallel authorship does not remove these dependencies.

Each version delivers its own usable UI, mod surfaces, persistence, multiplayer ownership and
acceptance scenarios. v0.15 refines these surfaces; it is not permission to postpone them.

## Dossier map

Every dossier contains README, specification, architecture, interactions, workflows, lifecycles,
interfaces, content, UI, compatibility, validation and delivery documents. A feature's requirement
identifier links its rules to workflows and future tests. The release expectation is deliberately
shorter than the engineering specification; its checklist cannot substitute for the detailed gates.

## Scope boundaries

Science fantasy is the setting. Any eligible pawn may learn powers or receive adaptations and
augmentations. Eligibility depends on authored capabilities and access, not avatar-only privilege.
Faith has social reality without every doctrine becoming physically true. Player orders prevail.

Full water engineering is planned for v0.12, including connected-body levelling, dams, canals,
reservoirs, flood control and utilities; navigable boat service follows in v0.14. Space, orbital
stations, spacecraft and orbital combat remain deferred beyond these five milestones. Existing
infrastructure work-package labels Ver. 0.9–0.15 are unrelated to these gameplay versions.

## Evidence and review protocol

Future task completion requires: reviewed source, actual host execution, observable client result,
interruption/resume coverage, ownership checks, mod access and active-work performance evidence.
A proposed test name is an obligation, not a passing test. A simulation model is not proof its rule
runs in a playable colony. Numbers labelled targets/defaults are design choices, not measurements.

Review in this order: player outcome → rules and interfaces → cross-system dependencies → failure
recovery → acceptance evidence → delivery ownership. Resolve contradictions in the shared contracts
before independent agents implement competing interpretations. Historical records remain intact.

No release dates are promised. Internal alpha stages permit inspection without claiming a whole
milestone is finished. Space is not a hidden prerequisite for any ambition or transport chain.

## Documentation verification — 2026-12-09

This delivery contains 76 new planning documents across the shared library, five dossiers,
five milestone expectations and five future workplans. Roadmap, v1.0 expectations, the water ADR
assignment and compatibility addendum were updated as documentation only.

- Local Markdown link targets and fenced blocks checked across the complete packet: no errors.
- All 46 Mermaid diagrams rendered successfully with the installed Mermaid CLI and an isolated
  temporary Chromium profile; generated validation images remain outside the repository.
- `target/debug/noumena-release lint-docs docs/versions`: `docs-check: ok (18 docs)`.
- `git diff --check -- docs`: passed.
- Independent reviews resolved manifest custody after blocked arrivals, normal lock interlocks
  versus deliberate emergency breach, and reservation versus physical escrow movement.
- Every new milestone remains planned with unchecked gameplay/release exit criteria.

The active agent advanced the worktree from the baseline snapshot to `bad1a0a` during authorship.
The original source audit remains explicitly time-scoped; future implementers must re-pin their base.
No gameplay tests, performance benchmarks, save migrations or releases were performed by this
planning task. Documentation validation is not evidence of implemented gameplay.
