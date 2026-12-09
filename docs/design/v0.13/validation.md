# v0.13 acceptance and future qualification

**No gameplay tests in this document have been executed by writing this packet.** Names below are
proposed acceptance scenarios. Existing model tests remain useful regressions but cannot certify
host integration, UI use, physical resources, or multiplayer authority.

## Fixture and evidence contract

Use the real server, admitted base package, canonical residents, public commands, and normal host ticks.
Starting fixtures may place a documented settlement and supplies; each scenario then uses real work.
Record every initial lot and any authored source/sink. Do not create intervention supplies mid-test
through a hidden helper to bypass a missing production chain.

Evidence includes exact commit/package hashes, seed, commands, timestamps, relevant records,
resource receipts, event IDs, queue metrics, and resulting hashes. Missing evidence is a failure,
not a default zero interpreted as success. Screenshots prove presentation, not authoritative state.

## S13-01 — Explainable agency and player authority

Given two feasible jobs and residents with different values and commitments, when they choose
autonomously, then the selected candidates and contribution breakdowns are inspectable and stable
under replay. The scenario must produce at least two distinct reasonable choices.

When the player issues a feasible order contrary to a resident's belief, it executes and produces
the appropriate consequence. When the target is physically unreachable, the order fails with that
reason and releases its own leases. Danger alone is not an invalidity reason.

Repeat while hungry, during a scheduled practice, and after switching Avatar/Colony modes.

## S13-02 — Observation, memory and directed relationships

Given a rescue witnessed by one resident and hidden from another, when it commits, only authorised
participants/witnesses acquire direct knowledge. The absent resident can later learn a sourced claim.
Affection/trust changes are directed and can differ between observers.

Replay the same fact twice: no duplicate appraisal. Exceed ordinary memory/edge caps: family and
partnership references remain intact. A failed rescue must not award a successful-rescue memory.

## S13-03 — Partnership and household accounting

Given two eligible adults and available housing, both required responses establish one partnership.
A single response remains pending; an ineligible participant fails without partial mutation.
Moving household goods preserves lot quantities and ownership. Partnership formation alone transfers
no private goods. Separation preserves children, kinship and unresolved shared property.

Destroy a room during moving: membership remains coherent and the blocked activity is visible.

## S13-04 — Calendar and family lifecycle

At rate 1x, 120 calendar days advance one biological year. Human adulthood occurs at 2,160 biological
days: assert not-adult at 2,159 days and adult at 2,160 days, with one transition notice. Pause advances neither age. Simulating the same tick count at different speed settings gives
identical age. Rate changes alter only future increments and preserve fractional remainder.

At 4x and 12x, biological age changes accordingly while a 90-calendar-day base pregnancy retains the
same gestational duration. Save immediately before and during delivery: exactly the recorded number
of children exists afterward, with one canonical identity each and durable parentage.

Move the pregnant parent between worlds and trigger a live background delivery. No duplicate child
appears in the departure world. Stop/restart the server: no wall-time pregnancy advancement.

## S13-05 — Education and elder care

A supplied school with instructor and attending students grants recorded experience through work.
Absent students, missing materials, or an inaccessible room grant none. An explicit work order takes
priority and records a missed lesson rather than secretly completing both activities.

An elder with a functioning mobility aid reaches a classroom and teaches. A failed aid lowers relevant
capability without erasing expertise. Child autonomous candidates exclude hazardous assignments.

## S13-06 — Institutions, budgets and disputes

A guild spends only its accepted delegated budget and accessible goods. A role without authority
cannot approve a new expenditure. A player-controlled council presents policy proposals for approval.

A reported claim remains an allegation until the defined resolution commits. Restitution transfers
actual goods once. Insufficient stock leaves a pending failure; detention requires real custody and
care. Institutional policy disagreement does not override a valid player order.

## S13-07 — Faith and practice

A festival consumes real served meals and records actual attendance. Cancel preparation: unused
supplies return. Cancel after serving: spent meals stay spent. Absent residents receive no attendance
reward. Different beliefs can appraise the same completed practice differently.

Changing tradition retains personal history and independent values. A nonreligious eligible pawn can
study a capability; adopting a religion does not automatically grant one.

## S13-08 — Advanced care and augmentation

Craft instruments, dressings, and a compatible prosthesis through manual stations. Install it on an
injured resident, observe changed part function, and complete rehabilitation.

Cancel before incision, interrupt after irreversible commitment, disconnect during operation, and save
before stabilisation. Each branch preserves costs and clinical state. Incompatible anatomy rejects
before installation. A missing v0.14 machine must not block the manual path.

## S13-09 — Genetics and adaptation

Analyse an obtainable specimen, produce reagents, and complete a compatible intervention. The benefit
and downside affect actual physiology. A somatic intervention does not become inherited implicitly.
Parent inheritance repeats deterministically from the committed event seed.

Reject incompatible expression without consuming uncommitted supplies. Modify a gene: faith, faction,
and morality remain independently stored. Missing definitions produce recovery diagnostics.

## S13-10 — Abilities and counters

Train one ability from each discipline through legitimate discovery and work. Verify targets, range,
preparation, cost commitment, effect, counter, cooldown, and explanation.

Invoke the same command twice: one effect. Save after commitment: no reroll. Block a translocation
destination: no duplicated actor or lot. Recall a marked lot: ownership and quantity are conserved.
An eligible ordinary pawn and NPC use the same rules as an avatar.

## S13-11 — Death, estate and succession

Kill a fixture resident through a defined simulated lethal condition. Verify one death event,
released leases, preserved family/history, correctly identified personal/shared/borrowed goods,
and staged estate transfers. A disputed share remains unresolved without blocking unrelated property.

Choose a surviving controlled pawn as avatar. Their skills, age and identity remain their own.
No eligible successor leaves colony mode usable and selection pending.

## S13-12 — Persistence, privacy, mods and scale

Run a settlement with all prior scenarios' state active. Save/resume and reconnect across a world
transfer; preserve relationships, pregnancy, clinical stage, costs, cooldowns, disputes and ownership.
Attempt cross-colony commands and queries using guessed IDs: reject without private information leaks.

Load a sample mod adding one institution, adaptation, ability and panel. Run those through ordinary
host paths. Exercise an API 1.0 write adapter and verify newer fields remain intact.

## Failure matrix

| Failure class | Required check |
|---|---|
| Duplicate request or fact | No extra child, XP, healing, cost or inheritance |
| Stale revision | No partial partnership, procedure or policy overwrite |
| Death mid-action | One closure path and preserved spent costs |
| Travel during care/practice | Local prerequisites revalidated; no remote attendance fiction |
| Missing actor or target | Explained terminal/pending state, released owned leases |
| Queue saturation | Explicit backpressure; no lost durable events |
| Mod limit violation | Transaction rejection with bounded diagnostics |
| Removed definition | Original save retained, actionable recovery |
| Changed permissions | Private views redacted; no stale pagination leak |
| Repeated focus switch | No age, production, education, healing or cooldown exploit |

## Performance workload and expectations

Use the shared integrated fixture from [contracts](../expansion/contracts.md), not a standalone
`SettlementEngine` microbenchmark. v0.13 adds at least 64 active clinical/education operations,
32 training/ability operations,16 scheduled family lifecycle events and 20 institutions with pending
activities. These are proposed fixture counts, not claimed current capacity.

Retain the shared normal reference target>=180 TPS and relevant multiplayer/minimum-spec targets.
Record social facts processed, decisions evaluated, actual lessons attended, clinical stages completed,
ability effects, oldest due event, active operations and memory. A growing steady-state backlog fails.
Run a100,000-tick active soak plus targeted accelerated-calendar fixtures using the same lifecycle rules.
Acceleration in a test must not fabricate intermediate attendance, resources, or clinical work.

## Playtest evidence

A human or UI automation completes W13-01 through W13-10 without console-only intervention.
Capture the command sequence and resulting state alongside screenshots. Review whether the player
can explain consequences before they commit irreversible procedures, ownership changes or ability costs.

## Completion checklist

- [ ] S13-01 through S13-12 pass through actual host/server paths
- [ ] Every catalog entry has an obtainable input path and useful effect
- [ ] Manual clinical/lab/training chains work without v0.14 machinery
- [ ] Save, migration, mod, privacy and multiplayer scenarios pass
- [ ] Performance and useful-work evidence meet proposed budgets
- [ ] Player workflows are demonstrated and reviewed
