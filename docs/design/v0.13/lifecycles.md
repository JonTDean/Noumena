# v0.13 state machines and transition contracts

State names are proposed conceptual contracts. Wire tags belong to the versioned interface design,
not to enum order in this Markdown. All terminal transitions retain event provenance.

## Proposal and participation

```mermaid
stateDiagram-v2
    [*] --> Proposed
    Proposed --> Accepted: all required participants accept
    Proposed --> Declined: a required participant declines
    Proposed --> Expired: deadline passes
    Accepted --> Active: prerequisites and transaction commit
    Accepted --> Blocked: capacity or access lost
    Blocked --> Active: valid retry
    Active --> Ended: explicit ending or terminal event
    Declined --> [*]
    Expired --> [*]
    Ended --> [*]
```

Applies to partnerships, household moves, and scoped institutional commitments with different guards.
Declining a partnership does not revoke unrelated work authority. A stale revision retries through a
new command; it does not silently overwrite another participant's response.

## Family lifecycle

```mermaid
stateDiagram-v2
    [*] --> Eligible
    Eligible --> Pregnancy: committed conception
    Pregnancy --> Delivery: gestational deadline or clinical event
    Delivery --> Newborn: birth outcome commits
    Newborn --> Infant
    Infant --> Child: biological threshold
    Child --> Adolescent: biological threshold
    Adolescent --> Adult: adult threshold
    Adult --> Elder: elder threshold
    Infant --> Dead: lethal condition
    Child --> Dead: lethal condition
    Adolescent --> Dead: lethal condition
    Adult --> Dead: lethal condition
    Elder --> Dead: lethal condition
```

Pregnancy belongs to the pregnant parent; newborn stages belong to newly allocated children. The
arrows do not mean the parent changes identity into the child. Birth outcomes and adverse clinical
outcomes are authored game events. A phase transition requires one committed event ID.

| Transition | Guard | Atomic effects | Interrupted case |
|---|---|---|---|
| Eligible → Pregnancy | Eligible adults, policy, deterministic attempt | New pregnancy and next deadline | Retry returns original result |
| Delivery → Newborn | Recorded outcome and valid allocation | Identity, kinship, guardianship, closed pregnancy | Resume completes once |
| Adolescent → Adult | Biological age reaches threshold | Eligibility and lifecycle notice | No repeated skill grant |
| Alive → Dead | Lethal condition committed | Stop actions, release leases, open estate | One death fact only |

## Clinical procedure

```mermaid
stateDiagram-v2
    [*] --> Assessed
    Assessed --> Reserving
    Reserving --> Prepared: staff and supplies available
    Reserving --> Blocked: missing prerequisite
    Blocked --> Reserving: corrected request
    Prepared --> Operating: irreversible stage begins
    Prepared --> Canceled: release unspent reservation
    Operating --> Stabilising: stage completes or interruption
    Stabilising --> Rehabilitation: patient stable
    Stabilising --> Failed: terminal condition
    Rehabilitation --> Completed: recovery requirement met
    Completed --> [*]
    Canceled --> [*]
    Failed --> [*]
```

Do not equate `Operating` interruption with `Prepared` cancellation. The patient retains real anatomy
and conditions. Spent anaesthetic, dressings, energy, and irreversibly fitted parts are not refunded.

## Institution and policy

```mermaid
flowchart LR
    Charter[Create charter] --> Roles[Assign authorised roles]
    Roles --> Mandate[Accept delegated budget and goals]
    Mandate --> Activity[Schedule real activity]
    Activity --> Evidence[Observe work and expenditure]
    Evidence --> Review[Propose policy revision]
    Review --> Mandate
    Roles --> Dissolve[Dissolve institution]
    Dissolve --> Settle[Settle custody and obligations]
```

Dissolution does not delete property or unresolved claims. A role change cancels future unauthorised
spending but does not rewrite receipts for legitimate completed expenditure.

## Ability lifecycle

```mermaid
stateDiagram-v2
    [*] --> Undiscovered
    Undiscovered --> Known: discovery observation
    Known --> Training: prerequisites and station available
    Training --> Learned: required work completed
    Learned --> Preparing: valid command
    Preparing --> Learned: canceled before cost commit
    Preparing --> Committed: cost and target checks pass
    Committed --> Recovering: effect or counter resolves
    Recovering --> Learned: cooldown deadline reached
```

Learned capability and current ability readiness are distinct records. A mod adding an ability cannot
set every pawn's training state to complete. Loss of a required adaptation disables readiness with a
reason without erasing the learned history.

## Estate and succession

Estate phases: Open → InventoryVerified → DirectivesEvaluated → TransfersPending → Settled.
Disputed lots enter a separate Disputed state and do not block unrelated known property.
Avatar succession is Pending → EligibleSelection → Active and is independent of estate settlement.

## Cross-cutting transition rules

- Every transition uses the authoritative simulation tick and stable source event ID.
- Server disconnect is not cancellation unless the command explicitly defined a temporary session lease.
- Location changes preserve state and revalidate local prerequisites.
- Saving persists active stage, due ticks, reservations, committed costs, and random outcomes.
- Unknown required transition tags reject decode; missing optional presentation fields use defaults.
- Repeated terminal events are idempotent, never extra inheritance, births, training, or healing.
