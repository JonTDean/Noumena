# v0.13 player workflows

All steps are future expected behaviour. UI names below are functional labels, not a new visual theme.
Each workflow must be possible through both the appropriate colony controls and an authorised avatar
interaction where physical participation makes sense.

## W13-01 — Understand an autonomous choice

**Prerequisites:** resident has no explicit order; at least two feasible work or personal candidates.

1. Select the resident and open Activity → Why this action.
2. Read the selected target, work priority, urgency, personal/group contributions, and travel cost.
3. Inspect the top rejected alternatives and their concrete reasons.
4. Follow a memory link to the witnessed event behind a relationship contribution.
5. Issue a valid explicit order; observe the action change and the original goal remain pending.

**Recovery:** if the target becomes inaccessible, the order reports that failure and releases its leases.
A religious objection alone does not change it to Failed. The explanation is stamped with its evaluated
tick so a changed world does not make an old score appear current. Proof: S13-01.

## W13-02 — Form a household

**Prerequisites:** available housing, consenting eligible partnership or non-romantic household proposal.

1. Select prospective members and inspect capacity and access.
2. Choose private versus shared containers and assign beds.
3. Confirm the membership proposal; partnership participation is separate from bed assignment.
4. Residents move through ordinary pathing and hauling; possessions remain in custody throughout.
5. Inspect the household ledger to distinguish personal property, shared stock, and borrowed goods.

**Recovery:** a room access change pauses moving. Reducing capacity flags overcrowding without removing
members. Separation opens an allocation proposal and never deletes parentage. Proof: S13-03.

## W13-03 — Raise a child

1. Open the household family-planning policy; inspect available caregivers and expected needs.
2. Set avoid, allow, or seek. The default is avoid; adoption remains an independent workflow.
3. During pregnancy, arrange accessible care, food, and delivery accommodation.
4. At birth, inspect one canonical newborn identity, guardianship, and chronological age.
5. Assign age-appropriate care, learning, and eventually apprenticeship.
6. Observe life-stage changes on biological-age thresholds and adulthood eligibility at the authored age.
7. If using accelerated biological aging, inspect both displayed ages and the unchanged pregnancy calendar.

**Recovery:** missing accommodation changes risk and care access, not identity allocation. Parent travel
moves pregnancy with the parent. A guardian death opens a reassignment proposal; it does not despawn
the child or assign custody to an unrelated colony. Proof: S13-04 and S13-05.

## W13-04 — Establish a school

1. Assign an accessible room as a teaching space and supply the authored teaching materials.
2. Form the school institution, appoint instructors, and approve its material budget.
3. Choose curriculum and attendance schedule for eligible students.
4. Inspect actual attendance, teaching work, and gained experience.
5. Resolve a blocked class by supplying materials, replacing an absent teacher, or changing the schedule.

**Recovery:** no progress accrues for absent students. A room's destruction cancels only affected sessions;
existing learned skills remain. An explicit order takes precedence over autonomous attendance and leaves
an explained missed session. Proof: S13-05.

## W13-05 — Resolve a dispute

```mermaid
flowchart TD
    Claim[Open reported claim] --> Evidence[Inspect evidence and jurisdiction]
    Evidence --> Proposal[Choose proposed remedy]
    Proposal --> Rights{Authorised and feasible?}
    Rights -->|No| Explain[Show missing authority or resources]
    Rights -->|Yes| Commit[Commit remedy transaction]
    Commit --> Notice[Notify authorised parties]
    Notice --> Consequences[Appraisals and obligations]
```

A council cannot infer an unwitnessed theft as fact. Restitution transfers actual goods and can fail
for insufficient stock. A disputed ownership transfer remains pending instead of resolving by name
matching. Detention requires a reachable custody location and continuing food and care. Proof: S13-06.

## W13-06 — Arrange a festival

1. Choose tradition, occasion, venue, attendance window, and consumable budget.
2. Preview participants' availability without revealing unauthorised private convictions.
3. Reserve shared supplies and prepare the venue.
4. Allow residents to attend through normal scheduling; direct orders remain honoured.
5. Review who attended, what was consumed, and the resulting memories.

**Recovery:** weather or room failure can relocate or cancel preparation. Only actual participation
receives completion effects. Unspent supplies return; spent food does not. Proof: S13-07.

## W13-07 — Replace a damaged limb

1. Inspect anatomy and identify lost functions, current conditions, and treatment options.
2. Produce a compatible prosthesis through the manual workshop and prepare surgical supplies.
3. Assign clinician, patient, clinical space, and authorisation.
4. Review the procedure's benefit, risk, irreversible stage, cost, and rehabilitation needs.
5. Begin the operation; inspect preparation, operation, stabilisation, and rehabilitation stages.
6. Observe changed functional capacity and maintenance requirements.

**Recovery:** before incision, cancellation releases unspent goods. After commitment, cancellation follows
the stabilisation path and cannot conjure the old limb back. A disconnected player does not stop the
server-owned operation. Death during a procedure closes it once. Proof: S13-08.

## W13-08 — Develop an adaptation

1. Discover a compatible adaptation through research or a legitimate acquired specimen.
2. Analyse it at a manual laboratory using actual reagents and scholar work.
3. Inspect benefit, cost, incompatibilities, duration, and whether it is heritable.
4. Reserve the intervention and complete the required clinical stages.
5. Inspect genotype versus expressed state and changed physiological demands.

**Recovery:** an incompatible adaptation is rejected before consuming intervention supplies. Removing
a prerequisite mod requires compatibility recovery, not silently deleting the trait. Save/retry does
not reroll a completed intervention. Proof: S13-09.

## W13-09 — Learn and use an ability

1. Discover the discipline and inspect the pawn's eligibility and training prerequisites.
2. Supply a study space and authored materials, then complete training through actual work.
3. Inspect target, range, preparation, cost, cooldown, and counters in the ability panel.
4. Select a valid target and issue the ability command.
5. Observe the real effect, cost receipt, recovery, and any witnessed social consequences.

**Recovery:** a target moving out of range during preparation causes the authored interruption outcome.
A translocation destination becoming blocked rejects the move without duplicating the actor. A committed
cost remains spent if the ability is countered afterward. Proof: S13-10.

## W13-10 — Continue after a death

1. Receive a death report through an appropriate knowledge path.
2. Assign recovery, burial or another authored body-handling practice.
3. Inspect the estate, borrowed possessions, shared shares, and valid directives.
4. Resolve disputed items explicitly and transfer undisputed property through normal accounting.
5. Select a new controlled avatar while retaining colony-mode access.
6. Observe bereavement, changed household responsibilities, and continuing institutional obligations.

**Recovery:** no eligible avatar leaves the selection pending rather than destroying the colony. An
unreachable body does not block settling clearly owned goods elsewhere. Proof: S13-11.
