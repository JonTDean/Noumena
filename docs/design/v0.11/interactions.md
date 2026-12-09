# v0.11 interaction register

Each row is a contractual connection. The referenced acceptance IDs are defined in [validation](validation.md).

| Trigger | Producer → consumer | State and resources | Timing/authority | Feedback/failure | Proof |
|---|---|---|---|---|---|
| Mine completes | Terrain → goods | Material removed; exact yield lot created | Job transaction | Yield and depletion; wrong source rejects | CS-A02 |
| Pick up stack | Goods → work | Custody changes; capacity reserved | Authorised worker action | Carry icon; capacity failure retains source | CS-A03 |
| Deliver inputs | Hauling → recipe | Escrow references same lots | Committed transfer | Delivered/reserved quantities | CS-A04 |
| Craft completes | Recipe → goods | Inputs consumed; outputs committed | Station transaction | Output-blocked preserves progress | CS-A04 |
| Build completes | Construction → places | Delivered materials consumed; fixture entity persists | Builder command | Building appears as usable entity | CS-A05 |
| Resident witnesses aid | Care → social | Scoped fact and relationship memory | Commit then bounded fact queue | Dossier reason; no omniscient update | CS-A06 |
| Worker wounded | Combat → health/jobs | Same actor health; job lease released if incapacitated | Combat phase | Patient and interrupted work | CS-A07 |
| Trade accepted | Diplomacy → goods | Offered and requested lots transferred | Both parties authorised | Receipt; stale offer fails | CS-A08 |
| Gate departure | Travel → custody | Actor and baggage enter one manifest | Commit after destination validation | In transit; retry same receipt | CS-A09 |
| Calendar boundary | Clock → people | Age accrual and life-stage transition | Server tick | Birthday/life stage; pause no change | CS-A10 |
| Load legacy save | Migration → canonical records | Provenance mapping, totals preserved | Atomic load | Migration report; ambiguity fails safely | CS-A11 |
| Query next page | Canonical storage → client | Read-only bounded projection | Viewer permissions | Expired snapshot restarts explicitly | CS-A12 |

## Worked chain: injury to resumed industry

```mermaid
flowchart LR
    R[Raid] --> I[Worker injured]
    I --> J[Work interrupted]
    I --> C[Care job]
    J --> L[Unused reservations released]
    C --> S[Medical supplies consumed]
    C --> M[Witnessed aid memory]
    C --> H[Health recovers]
    H --> W[Eligible work resumes]
    M --> D[Future social decisions]
```

The same entity is present at every step. A casualty cannot remain alive in the work model.
Treatment materials are not refunded when the patient later dies. A memory refers to the historical
fact and participants, so death does not erase the reason for a relationship change.

## Feedback loop controls

Facts carry identity and consumer watermarks to prevent repeated appraisal after reload.
A UI query cannot emit simulation facts. A summary recomputation cannot spawn resources.
Trade completion does not itself generate a new offer. Background promotion does not award offline goods.
Every source/sink has one owner; other domains observe its receipt rather than repeating its mutation.
