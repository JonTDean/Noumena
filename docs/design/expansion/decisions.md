# Decisions, assumptions and traceability

Status: planning authority register, 2026-12-09. This distinguishes explicit owner decisions from
technical defaults chosen for the proposed design. Neither category is implementation evidence.

## Confirmed owner decisions

| ID | Decision | Consequence |
|---|---|---|
| D01 | Five versions v0.11–v0.15 before v1.0 | Preserve historical numbering; expand v1.0 prerequisites |
| D02 | Documentation only, extremely detailed | No gameplay, schema, runtime budget or executable version changes in this task |
| D03 | Science fantasy | Technology, biological adaptation and supernatural phenomena coexist |
| D04 | Expansion-scale depth | Genetics, advanced augmentation, powers and institutions belong in the packet |
| D05 | Space/orbit deferred | No station, spacecraft or orbital prerequisite in these versions |
| D06 | Any eligible pawn may develop capabilities | Shared NPC/colonist/avatar rules; no hero-only implementation shortcut |
| D07 | Aging tied to simulation/calendar | Pause/speed and background time remain coherent |
| D08 | Natural aging with optional acceleration | Explicit persisted setting; no hidden accelerated childhood |
| D09 | Full water engineering | Levelling, dams, flood control, canals and water transport included |
| D10 | Sandbox with optional ambitions | Multiple goals and continued play after accomplishment |
| D11 | Player orders prevail | Personal beliefs and institutional requests do not silently override commands |

## Proposed technical defaults

| ID | Default | Rationale and amendment rule |
|---|---|---|
| A01 | Preserve 60 TPS, 72,000 ticks/day, 120 days/year | Existing calendar contract; human adult threshold 2,160 days |
| A02 | Optional biological rates 1×/4×/12× | Visible generation pacing; pregnancy and illness remain calendar based |
| A03 | One canonical authority with legacy adapters | Avoid duplicate actors/goods while retaining old mod reads and writes |
| A04 | Component/schema evolution within extensible save container | Avoid arbitrary save-number changes; preserve import evidence |
| A05 | Real-person detail for consequential background events | Keep scale without fabricating casualties or lineage |
| A06 | Deterministic basin/portal water planning | Bounded work and persistent progress; prove convergence on finite fixtures |
| A07 | Manual v0.13 advanced supply chains | Do not require machinery introduced in v0.14 |
| A08 | Existing Rust/mod/client architecture | Extend established foundations rather than introducing a competing engine |
| A09 | Data-driven decisions and narration | No cloud or language-model requirement for the game loop |
| A10 | Content floors in progression map | Coverage obligations, not substitutes for balance/playability |

Defaults may be revised by a documented contract amendment with affected consumers, migration and
acceptance changes. Do not silently change a shared default in one version dossier. Preserve owner
decisions unless the owner explicitly changes scope.

## Alternatives considered

- Ship v1.0 before these milestones: rejected by the selected pre-1.0 numbering.
- Reopen and renumber historical v0.10: rejected; retain history and insert new milestones.
- Full spacecraft simulation: deferred explicitly by the owner, not a missing dependency.
- Purely grounded science fiction: not the selected setting.
- Hero-exclusive powers: not selected; capabilities are shared systems.
- Default accelerated generations: not selected; natural calendar is default.
- Utility pipes without water engineering: not selected; connected-body behaviour and navigation matter.
- Separate writable settlement and old pawn engines: rejected because identity and resource truth diverge.
- Count-only off-screen residents/cargo: inadequate for durable identity, ownership and social history.
- New editor/game framework: unnecessary; authoring emits ordinary packages using existing surfaces.

## Traceability and review rules

Each dossier uses local feature/workflow/test IDs. A requirement links to its interface, state machine,
future work package and acceptance scenario. A dependency names the producing milestone and capability;
no task may depend on an absent later-version machine or rule without an earlier manual path.

| Shared rule | Owning document | Required consumer coverage |
|---|---|---|
| Player authority | principles P-01 | All commands, society, emergencies, combat |
| Resource custody | contracts C-03 | Extraction, jobs, machines, trade, travel, salvage |
| Calendar | principles P-03 | Age, pregnancy, illness, crops, backgrounds |
| Knowledge | contracts C-04 | Memories, diplomacy, discoveries, anomalies |
| Water | contracts C-05 | Utilities, farming, boats, pollution, housing |
| Travel | contracts C-06 | Residents, goods, vehicles, save/resume |
| Legacy compatibility | contracts C-08 | Schemas, adapters, migration, mod fixtures |
| Active-work performance | contracts C-09 | Every version validation and release expectation |

## Documentation quality gate

- Every dossier contains rules, workflows, lifecycles, interfaces, interactions, content, UI,
  compatibility, validation and delivery planning.
- Links resolve; Mermaid diagrams parse; version docs retain all template headings.
- Tests and APIs that do not exist are labelled proposed.
- No new milestone has a checked implementation/release exit box.
- Historical performance claims are never copied as new measured results.
- A review covers unreachable prerequisites, contradictory ownership, missing recovery, time-unit
  mismatches, unbounded background work and unobservable player feedback.
- Source and other agents' dirty files remain untouched by documentation production.

## Deferred work

Space/orbit; compressible fluid/wave simulation and magma; very large many-player servers;
new scripting-language runtimes. Existing legal/distribution obligations remain v1.0 gates, not
claims that writing this packet satisfies them. Numerical content balance is playtest-calibrated
against explicit starting defaults; unknown evidence is recorded honestly rather than marked passed.
