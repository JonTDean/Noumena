# v0.11 lifecycle contracts

## Goods custody

```mermaid
stateDiagram-v2
    [*] --> Ground: Authored yield commits
    Ground --> Carried: Pickup commits
    Carried --> Container: Delivery commits
    Container --> Escrow: Reserved inputs delivered and transfer commits
    Escrow --> Consumed: Irreversible recipe stage
    Escrow --> Container: Cancel unused inputs
    Container --> Transit: Departure commits
    Transit --> Container: Arrival commits
    Carried --> Ground: Drop or casualty
    Consumed --> [*]
```

Reservation does not itself change physical custody. Custody changes only at the relevant transfer
commit. The diagram abbreviates reservation guards; every transition validates revisions, ownership,
capacity, source quantity, and destination existence.

## Work lifecycle

```mermaid
stateDiagram-v2
    [*] --> Requested
    Requested --> Rejected: Invalid or unauthorised
    Requested --> Reserving: Admitted
    Reserving --> Blocked: Inputs or capacity unavailable
    Blocked --> Reserving: Prerequisite changes
    Reserving --> Delivering: Lease committed
    Delivering --> Working: Inputs present
    Working --> OutputBlocked: No output capacity
    OutputBlocked --> Completed: Capacity restored and output committed
    Working --> Completed: Output committed
    Delivering --> Cancelled: Cancel or invalidated actor
    Working --> Cancelled: Cancel or invalidated actor
    Cancelled --> [*]
    Completed --> [*]
    Rejected --> [*]
```

Terminal jobs retain bounded receipts; active leases do not survive without a valid holder.
OutputBlocked does not re-consume inputs on every tick. Retrying an acknowledgement does not re-enter
Requested. Work may pause on lost power without losing valid progress.

## Identity lifecycle

Created → active → incapacitated → active or dead. World transfer changes location, not identity.
Death releases control and jobs, finalises physical possessions, and retains durable social references.
A new avatar is selected from eligible living colony members; succession does not resurrect the old one.

## Calendar lifecycle

Calendar epoch → elapsed simulation ticks → day boundaries → biological accumulation → life-stage
boundary events. Persist fractional accumulation so small repeated updates equal one larger update.
Multiplier changes start a new accrual epoch; never multiply the stored age again.

## Migration lifecycle

Inspect header → admit definitions → decode old records → construct provenance map → validate
conservation and references → build new records → validate continuation → commit new snapshot.
Any failure before commit leaves the original bytes intact and emits an actionable report.
