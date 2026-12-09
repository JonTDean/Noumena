# v0.12 state machines

## Crop lifecycle

```mermaid
stateDiagram-v2
    [*] --> Unsown
    Unsown --> Sown: Seed and work commit
    Sown --> Growing: Suitable conditions
    Growing --> Stressed: Water or temperature outside tolerance
    Stressed --> Growing: Conditions recover
    Growing --> Mature: Growth target reached
    Mature --> Harvested: Harvest commits
    Stressed --> Dead: Damage threshold
    Mature --> Dead: Spoilage or lethal conditions
    Harvested --> Unsown: Annual crop cleared
    Dead --> Unsown: Cleanup
```

Perennial definitions may return Harvested to Growing with a persisted cooldown.
Neither harvest nor cleanup may emit the same yield twice after retry or load.

## Lock lifecycle

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Reserved: Passage admitted
    Reserved --> EntryEqualising: Entry level differs
    EntryEqualising --> EntryOpen: Levels within allowed difference
    EntryOpen --> Occupied: Actor enters in v0.14
    Occupied --> Sealed: Entry closed
    Sealed --> ExitEqualising: Fill or drain commits
    ExitEqualising --> ExitOpen: Levels safe
    ExitOpen --> Idle: Passage cleared
    Reserved --> Faulted: Topology invalid
    Sealed --> Faulted: Device failure
    Faulted --> Idle: Safe recovery verified
```

v0.12 tests lock water/gate state with a declared occupancy fixture; v0.14 supplies actual boats.
A fault does not delete chamber water or an occupant. Dangerous manual demolition is an explicit
operation with accounted consequences, not an automatic fault recovery.

## Food lifecycle

Harvested raw → stored → prepared/preserved → stored → eaten or spoiled → waste processing.
Every transformation declares quantities and costs. Freshness continues during transit and outages.

## Clinical lifecycle

Exposure/injury → assessed condition → pending care → reserved care → treatment → recovery,
chronic impairment, or death. Bed assignment alone is not treatment. Time, supplies, skill, and the
condition's rules determine progress. Dead actors retain identity and corpse provenance.

## Hydraulic work lifecycle

Dirty topology → discovery → graph revision → plan → validate → commit → monitor → sleeping.
Any new topology edit returns affected work to discovery and prevents stale transfer commitment.
Saving preserves the exact in-flight stage, frontier, and tie-break state.

## Building lifecycle

Blueprint → supplied → under construction → usable → damaged → repaired or condemned → salvaged.
A structure's geometry affects physics only at declared construction stages. Partial walls cannot be
assumed impermeable before their blocking stage; the architect preview explains this distinction.
