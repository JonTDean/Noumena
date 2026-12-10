# v0.14 validation and future qualification

Status: planned tests and budgets. No gameplay qualification is claimed by this documentation.

## Scenario registry

| ID | Setup and action | Required assertions |
|---|---|---|
| N14-PRODUCTION | Supply ore, fuel and power; produce ingots | Exact inputs consumed; outputs once; no work without grant |
| N14-CANCEL | Cancel partial work and retry | Unspent inputs returned; operating costs retained; duplicate cancel inert |
| N14-ENERGY | Exhaust fuel under priority load | Allocation deterministic; battery bounded; low-priority work pauses |
| N14-HYDRO | Close intake then reopen | No generation without flow/head; water and energy accounting reconcile |
| N14-LOGISTICS | Two inserters target one nearly full container | No overfill; one retains/waits safely; no duplicated reservation |
| N14-CIRCUIT | Feedback loop and arithmetic overflow | Bounded step; visible fault; manual override usable |
| N14-BLUEPRINT | Place copy with missing resources | Ghosts only; no copied goods or identities; normal build chain |
| N14-ROAD | Injure driver and obstruct route | Safe stop; actual cargo retained; replacement/recovery possible |
| N14-RAIL | Opposed trains at junction and occupied-track removal | No conflicting occupancy; removal rejected; tail release correct |
| N14-WATERWAY | Boat in lock during power failure and drought | Water conserved; chamber reserved; cargo and people recoverable |
| N14-CARGO | Destroy loaded vehicle and recover salvage | Loss/recovery quantities explain original total |
| N14-GATE | Disconnect at departure/arrival commits; revoke access after departure; retry or return | One custody location; source unchanged only before departure; Held manifest afterward; each receipt once |
| N14-LOCK-EMERGENCY | Attempt unsafe normal gate opening, then authorised emergency breach | Normal command rejected; override changes real water; occupants/cargo persist through consequences |
| N14-TRADE | Partial delivery, expiry and repeated settlement | Terms enforced; payments once; quantities bounded |
| N14-DIPLOMACY | Treaty expiry while convoy inside territory | New access denied; defined withdrawal applied; no teleport |
| N14-CONFLICT | Fight with roster residents and limited ammunition | No phantom units; real injuries and resource use; recoverable survivors |
| N14-SITE | Investigate, save, reload and revisit | Clues persist; reward cannot regenerate |
| N14-ANOMALY | Contain, lose power, recover | Escalation tied to actual state; counter obtainable |
| N14-BACKGROUND | Toggle focus around production and event deadlines | No extra output or skipped consequences; exact identity preserved |
| N14-MOD | Add kiln/barge/contract/anomaly content | No engine source edits; works in saves and ordinary UI |
| N14-NETWORK | Three worlds, 100 residents, rail/boat/gate chain | Useful final goods, contract settlement and disruption recovery |

## Integrated campaign fixture

Seed a valid campaign through normal scenario creation with known starting resources. Establish ore district, industrial settlement and agricultural settlement across three worlds. Produce a clinical or containment instrument from obtainable inputs. Transport at least one shipment through rail, boat and gate legs. Interrupt power, block rail, breach a canal, revoke access, wound a driver and revisit a site.

Every interruption must have a player-visible reason and a normal recovery workflow. Starting stock is explicitly declared and finite; ongoing runtime may not inject free goods to sustain the demonstration. Test setup can create the initial world, but subsequent acceptance actions use public commands and real host ticks.

## Negative and adversarial cases

- Unauthorised player attempts to reroute another colony's train.
- Contract claims more goods than source holds.
- Destination capacity disappears after reservation.
- Repeated transfer request arrives after reconnect.
- Circuit graph exceeds admitted quota.
- Required mod definition disappears from a save.
- Track or canal topology changes during path planning.
- Two services attempt the same lock or rail conflict zone.
- Price arithmetic overflows with extreme mod values.
- A background event becomes due during a large production batch.

Each must yield a defined refusal or accounted recovery, never a partial silent transaction.

## Performance workload

Use the shared reference workload: 1,000 pawns, 10,000 animals, 50,000 plants, 200 active events, four background worlds, 250 households, 500 rooms, 100 workshops, 50 operating machines, 30 operating vehicles, 10,000 lots and 20,000 social edges. Add 2,000 logistics segments, 256 circuit nodes, 64 operating water devices and a 256×256-cell water fixture.

Proposed targets: 180 TPS normal reference workload; 60 TPS during 100-attacker combat stress; eight-client workload 120 TPS and existing 256 kbit/s/client target. These are future qualification gates, not current measurements. Retain existing minimum-spec, startup/load and memory constraints unless an explicit later scope decision changes them.

Record completed jobs, energy granted/used, lots transferred, arrivals, contracts settled, circuit evaluations, water convergence, oldest pending job and per-domain backlog. Stable TPS with growing backlog fails.

## Evidence bundle

Record exact commit, package set, seed, hardware, profile, command line, scenario version, input actions, timing samples, state hashes, conservation ledgers, activity counters and UI capture. Native/WASM equivalence and save/reconnect results must refer to the same tested source.

## Documentation completion versus gameplay completion

The dossier is complete when rules, workflows, contracts and test expectations agree. Gameplay remains planned until the above future evidence exists. Do not check the version exit checklist because these Markdown files pass link checks.
