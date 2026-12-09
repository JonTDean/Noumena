# v0.11 acceptance and evidence

Status: future tests specified; none are claimed to have run by this document.

| ID | Given / When | Required observation |
|---|---|---|
| CS-A01 | Existing roster; reorder, control-switch, travel, reconnect | Same selected ID and person state |
| CS-A02 | Iron, copper, coal, stone deposits; mine each | Correct definition-specific yields and terrain depletion |
| CS-A03 | One lot; pick up, split, deliver, drop, casualty | Exactly one custody per live lot; reconciled totals |
| CS-A04 | Recipe with inputs and partial work; interrupt and retry | No free output; unused escrow returned once; spent costs retained |
| CS-A05 | Blueprint lacking one required material; work reaches target | Remains incomplete with material reason |
| CS-A06 | Aid witnessed by one pawn but not another | Scoped fact affects permitted memories only |
| CS-A07 | Actual resident wounded in raid; assign care | Same ID wounded, treated, and returned to work |
| CS-A08 | Reserved offer changed concurrently; accept | Atomic success or stale rejection, never partial payment |
| CS-A09 | Gate departure; disconnect and repeat request | One traveller and one cargo manifest; no duplicate arrival |
| CS-A10 | Boundary age; pause, change speed, save/reload | Correct calendar age and one life-stage event |
| CS-A11 | Legacy fixtures; migrate twice | Source preserved, second migration inert, explicit ambiguous-data report |
| CS-A12 | Two colonies and concurrent query edits | Permission-safe bounded pages; explicit expired snapshot |

## Whole scenario

`connected-colony-12` executes the workflows through public server commands and normal tick phases.
The client evidence follows the same objects. Setup declares initial resources once; it cannot seed
replacement materials after a failure. Record hashes at fixed checkpoints and compare uninterrupted
against save/load/resume runs with the same input and detail schedule.

## Failure injection matrix

| Boundary | Injection | Invariant |
|---|---|---|
| Before reservation | Source removed | No lease or consumption |
| After reservation | Actor incapacitated | Unused claim released; physical goods retained |
| Before commit | Destination revision changes | Whole transaction rejected |
| After commit before acknowledgement | Connection lost | Replay returns original receipt |
| During output blocking | Save/reload | Work and costs preserved; no repeated consumption |
| During transit | Destination blocked | Manifest owns cargo until explicit resolution |
| During legacy write | Conflicting modern write | Deterministic ordering and revision rejection |

## Proposed performance targets

Integrated normal reference workload: at least 180 TPS; 100-raider stress: at least 60 TPS.
Eight-client workload: at least 120 TPS within the existing bandwidth budget.
Use the shared expanded workload, not just an empty settlement engine.
Report completed jobs, consumed/produced goods, processed facts, active residents, transfer receipts,
queue lengths, oldest queue age, and subsystem elapsed time. Sustained backlog growth fails.

## Future check commands

Run owning package tests first, then `moon run :ci`, the relevant performance scenario,
and a recorded client workflow. These commands are implementation obligations, not results here.
Documentation validation checks links, required version headings, fenced blocks, diagram syntax,
requirement references, and that release checkboxes remain unchecked.

## Pinned accounting fixture CS-F01

The proposed acceptance package declares a test-only `fixture:smelt` recipe: two iron ore plus one
coal produce one ingot plus one slag, require four work units, and spend one energy unit per work unit.
A `fixture:tool` recipe consumes one ingot and one plank to produce one tool in two work units.
These values pin accounting tests without pretending they are final campaign balance.
Initial stocks are four ore, two coal, two planks, zero ingots, zero slag, zero tools, and 100 energy.
Complete two smelts and two tools. Expected final stocks: zero ore/coal/planks/ingots, two slag,
two tools, and 92 energy; the tool fixture declares zero operating energy. No other source is admitted.
Move one tool ground → carried → storage → manifest → destination. The total remains two tools.

Cancellation subcase: reserve one smelt and consume two energy units while work is incomplete;
this fixture consumes material inputs only at final commitment. Cancel and recover two ore/one coal,
retain the two spent energy units, and produce no ingot or slag. Resend cancellation after save/rejoin;
all totals and the original receipt remain unchanged.

Blueprint subcase: requirement three stone, delivered two. Even if work progress reaches its target,
the structure remains incomplete. Deliver the third actual stone, complete once, and verify one building.
