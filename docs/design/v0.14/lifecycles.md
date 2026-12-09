# v0.14 state machines and interruption rules

## Production

```mermaid
stateDiagram-v2
    [*] --> Queued
    Queued --> Reserving
    Reserving --> WaitingInput: resources unavailable
    WaitingInput --> Reserving: eligible stock changes
    Reserving --> Ready: all commitments secured
    Ready --> Working: energy and operator granted
    Working --> Paused: power or operator unavailable
    Paused --> Working: requirement restored
    Working --> OutputBlocked: final output lacks capacity
    OutputBlocked --> Completed: output transaction commits
    Working --> Completed: output transaction commits
    Queued --> Cancelled
    Working --> Cancelled: return unspent escrow
    Paused --> Cancelled
    Completed --> [*]
    Cancelled --> [*]
```

Cancellation is idempotent. Output-blocked work retains completed work and unspent inputs; it cannot generate duplicate outputs on each retry. Destruction consumes or salvages materials according to explicit damage rules, releases reservations, and records why the order failed.

## Shipment

```mermaid
stateDiagram-v2
    [*] --> Requested
    Requested --> Reserved: source and destination secured
    Reserved --> Loading
    Loading --> InTransit
    InTransit --> Transferring: next mode or world
    Transferring --> InTransit: arrival receipt committed
    Transferring --> Held: destination rejects after departure
    Held --> Transferring: retry or authorised return
    InTransit --> Unloading
    Unloading --> Delivered: recipient accepts custody
    InTransit --> Stranded: route unavailable
    Stranded --> InTransit: recovery authorised
    Stranded --> Lost: destruction confirmed
    Reserved --> Cancelled: release commitments
    Delivered --> [*]
    Lost --> [*]
    Cancelled --> [*]
```

`Lost` is a resolved accounting outcome with location and cause, not a timeout convenience. A shipment's reservation differs from its custody. The owner can remain the supplier while the current custodian is a carrier; title changes only under contract terms.

## Rail occupancy

| Transition | Guard | Effect | Forbidden shortcut |
|---|---|---|---|
| Free → reserved | Path conflict checks pass | Record train and lease | Reserve overlapping incompatible movements |
| Reserved → occupied | Front enters at safe speed | Occupancy tied to physical train | Treat train sprite as occupancy authority |
| Occupied → tail-cleared | Entire train passed boundary | Release block | Release when locomotive leaves |
| Reserved → free | Train cancels before commitment | Release reservation | Cancel occupied block |
| Occupied → recovery | Train disabled | Retain block and recovery access | Expire occupancy by timeout |

## Lock cycle

```mermaid
flowchart TD
    A[Request chamber] --> B{Boat fits and exit available?}
    B -->|No| W[Wait with reason]
    B -->|Yes| C[Reserve chamber and approach]
    C --> D[Enter and close entrance]
    D --> E[Transfer water toward exit level]
    E --> F{Safe level reached?}
    F -->|No| E
    F -->|Yes| G[Open exit and depart]
    G --> H[Release chamber after tail clears]
```

A power loss during pumping preserves the closed chamber and current water volume. Manual recovery may open a safe gate or authorise a dangerous operation. Boat passengers continue needs and health processing while delayed.

## Contract

Draft → offered → accepted/reserved → partially delivered → fulfilled/settled, or expired/defaulted/renegotiated. Every terminal transition emits one settlement receipt. Renegotiation creates a new terms revision accepted by both authorised parties; it does not edit historical obligations in place.

## Anomaly

Dormant → signalled → discovered → studied → contained or escalating → resolved or persistent-managed. Knowledge and physical containment are independent: understanding an anomaly does not automatically neutralise it. Destruction can be a resolution with costs, not a guaranteed reward path.

## Interruption matrix

| Interruption | Required result |
|---|---|
| Save during loading | Exact carried, reserved, and stationary quantities survive |
| Connection loss after acceptance | Retried request returns same result |
| Actor dies during repair | Release labour reservation, retain work and accounted supplies |
| Destination changes ownership | Revalidate access before transfer; retain current custody |
| Gate closes mid-request | Before departure retain source; after departure retain Held manifest; arrival or authorised return commits once |
| Definition missing on load | Admission or explicit migration failure; no guessed replacement |
| Route graph changes | Validate safe next movement, do not teleport to next stop |
| Simulation tier changes | Preserve deadlines, progress, reservations and identities |
