# Baseline and evidence audit

Read-only inspection: 2026-12-09. Worktree: `.worktrees/noumena-v04-pawns`, branch
`feat/v0.10-stabilisation`, HEAD `47192576f9fa71c11d211e580175b52c82b87afd`.
This is an observation, not a qualified immutable implementation base. Another agent is active.

Existing dirty files at documentation start: Cargo.lock; network transport tests; server multiplayer
desync test; simulation ecology lifecycle test; simulation modding package test. They belong to the
existing work and must not be staged, overwritten or interpreted as this packet's changes.

## Evidence categories

| Category | Meaning | What it does not establish |
|---|---|---|
| Observed source | A specific implementation was read | Playable reachability or correct behaviour |
| Model coverage | Tests call a model directly | Server/public command integration |
| Historical qualification | Existing docs name results | New expanded workload acceptance |
| Proposed | This packet defines future behaviour | Implementation or measured performance |

## Findings and reconciliation requirements

| Evidence location (repository relative) | Observation | Planning consequence |
|---|---|---|
| `content/base/rules/src/rules/settlement/mod.rs` | `run_settlement` returns immediately; separate engine has its own state | v0.11 must bind actual runtime and shared authority |
| `content/base/rules/src/rules/settlement/dispatch.rs` | Wildcard command arm returns success | Inventory command variants; implement or explicitly reject each |
| `content/base/rules/src/pawns/jobs/work.rs` | Mining emits stone; harvest grants rations/timber; craft increments inventory | Connect source-specific yields and conserved recipe accounting |
| `content/base/rules/src/rules/settlement/people/decisions.rs` | Scheduled decision stepping updates counters; explicit evaluation separate | Require actual selection and execution evidence |
| `content/base/rules/src/rules/realm/factions/combat.rs` | Raid dispatch creates separate defender records | Use real colony residents; preserve provenance in migration |
| `content/base/rules/src/rules/settlement/people/mod.rs` | Base resident adult age initialized to 18 days | Correct units with stage-preserving schema migration |
| `crates/noumena_mod_sdk/src/schema/realm/worlds.rs` | Travel manifest carries counts, not individual identities | Introduce identity-preserving travel and custody |
| `crates/noumena_server/tests/scenarios/command/settlement/people/s01.rs` | Test constructs SettlementEngine directly | Keep model coverage; add actual host/server/client acceptance |
| `crates/noumena_world/src/worldgen/continent/mod.rs` | Seven biome variants exist | Deepen consequences before claiming biomes are absent |
| `content/base/data/materials.toml` | Coal, iron and copper ore materials exist | Connect deposits to yields and uses |
| `content/base/rules/src/rules/settlement/economy/recipes/catalog.rs` | Eight canonical recipes | Expand obtainable chains, not only enum/catalog entries |
| `content/base/rules/src/rules/settlement/people/learning.rs` | Base research contains metallurgy and mechanization | Author complete progression with obtainable prerequisites |

Existing ecology, events, multiplayer, worlds and faction implementations remain valuable. This
packet does not request a rewrite from an older v0.4 checkout. Reconcile each finding at the actual
future base and close resolved items with evidence rather than repairing them twice.

## Historical acceptance versus future obligations

Existing v0.5–v0.10 documents contain release labels and benchmark measurements. Preserve those
historical records. They do not certify this packet's integrated population, water, society, transport,
compatibility or campaign outcomes. Do not copy historical TPS into a new version's measured column.

The current API policy promises API 1.0 compatibility and a frozen Save v8 container. Future work
must preserve legacy reads/writes through adapters and version individual component schemas. Changed
rules may change hashes across versions; compare migrated semantic state and same-version continued
execution rather than promising an unchanged historical hash after behaviour changes.

## Future baseline capture checklist

- [ ] Record exact SHA, dirty status and active owner handoff.
- [ ] Record game/API/save/protocol/package schema versions independently.
- [ ] Capture legacy saves containing carried goods, active jobs, residents and remote worlds.
- [ ] Capture command routes, exposed UI controls and actual host invocations.
- [ ] Inventory duplicate identity and quantity representations with provenance.
- [ ] Preserve current mod samples and write-adapter fixtures.
- [ ] Reproduce actual source-specific checks and label their scope.
- [ ] Record reference hardware and runtime-active counters.

All checkboxes describe future implementation preparation. Documentation authoring does not satisfy them.
