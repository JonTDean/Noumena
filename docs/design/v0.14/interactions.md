# v0.14 interaction matrix

Every row is a required connection, not a suggestion to implement isolated subsystem demos. Requirement IDs resolve to [specification](specification.md).

| Trigger | Producer → consumer | Authoritative effect | Timing and authority | Feedback / failure | Acceptance |
|---|---|---|---|---|---|
| Ore delivered | Custody → furnace | Reserve input lots | Next eligible job step; colony permission | Missing fuel/output block | N14-PRODUCTION |
| Power shortage | Energy → machines | Reduced granted work | Allocation interval | Demand/supply and stopped consumers | N14-ENERGY |
| Water flow | Hydrology → hydro generator | Energy from real transfer/head | After committed water movement | Dry/closed intake produces zero | N14-HYDRO |
| Output full | Container → recipe | Completion waits with escrow | Transaction boundary | Identify destination and reserved capacity | N14-CANCEL |
| Stock below target | Storage → logistics | One deficit request including inbound reservations | Planning interval | Avoid duplicate orders | N14-LOGISTICS |
| Sensor threshold | Circuit → actuator | Next-step operating policy | Network quota; manual override wins | Last sampled value and delay | N14-CIRCUIT |
| Blueprint placed | Player → construction | Ghosts and material requests | Authenticated command | Missing definition or material | N14-BLUEPRINT |
| Driver injured | Health → route | Stop at safe location; request replacement | Injury commit | Driver and replacement need | N14-ROAD |
| Train tail clears | Movement → signalling | Release occupied block | Movement commit | Occupancy overlay updates | N14-RAIL |
| Canal low | Hydrology → navigation | Route unavailable or boat stranded | Topology/depth revision | Draft and current depth | N14-WATERWAY |
| Dock destroyed | Combat → loading | Cancel uncommitted load, retain held cargo | Damage commit | Recovery location | N14-CARGO |
| Gate transfer | Travel → goods and people | Atomic ownership-preserving world change | Authenticated receipt | Pending/retry/committed | N14-GATE |
| Contract delivered | Recipient custody → economy | Accepted quantity and payment | Atomic acceptance | Remaining quantity / penalty terms | N14-TRADE |
| Treaty ends | Diplomacy → routing | New transit requests denied | Deadline; active exit policy retained | Reroute and safe withdrawal | N14-DIPLOMACY |
| Pawn wounded | Combat → clinic/social | Injury, care demand, witnessed facts | Same canonical actor | Health and relationship explanation | N14-CONFLICT |
| Site investigated | Expedition → knowledge | Discover word or research evidence | One-time persistent site interaction | Clue and remaining options | N14-SITE |
| Artifact overheats | Anomaly → utilities/health | Power demand, hazard, possible damage | Authored escalation schedule | Warning before consequence | N14-ANOMALY |
| World unfocused | World manager → domains | Change execution tier, not ownership | Saved transition tick | Background activity summary | N14-BACKGROUND |

## Worked chain: flood to regional recovery

```mermaid
flowchart TD
    A[Canal bank fails] --> B[Warehouse floods]
    B --> C[Food damaged and route blocked]
    C --> D[Stock target deficit]
    D --> E[Colony seeks replacement contract]
    E --> F{Existing treaty grants access?}
    F -->|Yes| G[Reserve alternate freight]
    F -->|No| H[Negotiate access or choose another supplier]
    H --> G
    G --> I[Rail to gate to receiving depot]
    I --> J[Food delivered and contract settled]
    J --> K[Repair crews restore local network]
```

Water damage changes actual lots according to item susceptibility. It does not subtract an unrelated global food number. Contract demand is generated from the resulting ledger deficit. The alternate supplier must possess and deliver the goods. The social system can remember aid, negligence or loss only for participants and informed witnesses.

## Worked chain: blockade and peace

A faction closes its border under an explicit treaty clause. New route planning sees denied access. A convoy already inside receives the defined withdrawal window; this is not a teleport to safety. The player may negotiate, reroute, or order a dangerous crossing. Combat uses the convoy's actual guards, ammunition and cargo. Peace may return prisoners and seized lots through transfers. Reputation records the resulting facts exactly once.

## Dependency ownership

- v0.12 owns water and disease rules; v0.14 consumes their public state and can add industrial pollution definitions.
- v0.13 owns anatomy, belief interpretation and capability costs; v0.14 supplies industrial availability and world encounters.
- v0.11 owns canonical custody and authority; v0.14 must not create a private inventory service for vehicles or factions.
- v0.15 owns final ambition balance and onboarding polish; all controls in this version must already be usable.

## Prohibited shortcuts

No free defender creation to make raids fair. No cargo represented only as decorative train sprites. No faction treasury increase except a documented source or transfer. No automatic contract fulfilment when a timer expires. No background factory output without secured inputs. No UI-only power state.
