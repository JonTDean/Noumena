# v0.14 proposed interfaces and mod surfaces

Names in this document are proposed contracts, not claims about existing exported Rust symbols. Shared envelope, IDs, validation, and transaction semantics belong to [shared contracts](../expansion/contracts.md).

## Record families

| Record | Minimum information | Ownership / invariant |
|---|---|---|
| MachineState | entity, recipe order, ports, operating state, work, fault reason | Building entity remains canonical |
| UtilityNode | entity, network, kind, capacity, priority, committed grant | No consumer self-grants energy |
| FluidLot | definition, volume, temperature band, contamination, location | One location and checked quantities |
| CircuitNetwork | nodes, edges, snapshot tick, stateful values, cursor, quota | Bounded deterministic evaluation |
| BlueprintDefinition | namespaced definitions, relative transforms, connections, policy defaults | No live identities or goods |
| VehicleState | entity, mode, location, occupants, cargo container, fuel, condition | Shared actor/item identity |
| TransportOrder | route, assigned vehicle, stops, departure policy, current leg | Safe-point route revision |
| Shipment | exact source commitments, custodian, owner, recipient, legs, receipts | Delivery once |
| Treaty | parties, signatories, permissions, obligations, duration, termination | Session cannot impersonate party |
| SupplyContract | commodity, quantities, quality, due tick, payment, remedies | Settlement receipt exactly once |
| SiteState | world, template, discovered facts, taken rewards, actors, hazards | Persistent exploration history |
| AnomalyState | definition, lifecycle, containment, knowledge, deadlines | Physical state independent from knowledge |

## Command families

- `ConfigureMachine`, `QueueProduction`, `CancelProduction`, `CommissionMachine`: target entity, expected revision, settings/order definition and explicit outcome.
- `ConnectUtility`, `SetUtilityPriority`, `DrainFluidNetwork`: endpoints, graph revision, requested operation and waste destination where needed.
- `EditCircuit`, `SetManualOverride`: bounded graph edits or actuator policy with expiry/cancel semantics.
- `PlaceBlueprint`: definition, anchor, orientation and preview revision; returns created ghost IDs or rejected placements under an explicit all-or-nothing placement policy.
- `EmergencyBreachLock`: lock entity, expected topology revision and explicit emergency intent; validate authority, show affected water/occupants, then apply real gate and flood consequences. Normal lock operation remains interlocked.
- `CreateService`, `AssignVehicle`, `EditService`, `TowVehicle`: route and vehicle identity, stop conditions, safe application boundary.
- `CreateShipment`, `CancelShipment`, `RecoverShipment`: goods commitments, destination and authorised owner; never accept client-reported completed delivery.
- `OfferContract`, `AcceptContract`, `RenegotiateContract`, `SettleContract`: revisioned terms and party authority.
- `ProposeTreaty`, `AcceptTreaty`, `TerminateTreaty`: exact parties, scope, timing and obligations.
- `InvestigateSite`, `ExtractArtifact`, `ConfigureContainment`: actor, site, operation, resources and known capability requirements.

Commands carry stable request IDs. A failed multi-object reservation leaves no partial debit. Bulk operations report bounded per-target preview diagnostics before the committed command.

## Facts and queries

Facts include `ProductionCompleted`, `UtilityGrantChanged`, `CargoCustodyChanged`, `ServiceBlocked`, `ContractDelivered`, `TreatyChanged`, `CombatCasualty`, `SiteFactDiscovered`, and `AnomalyEscalated`.

Facts contain event ID, tick, source, participants, world/location, and typed payload. Witness or membership scope controls dissemination to people. UI subscriptions respect the player's colony and discovery rights.

Queries provide paged inventories, network summaries, selected-entity diagnostics, route status, contract ledger, treaty permissions, site knowledge, and background activity. Queries must not debit goods, allocate identities, or advance random streams.

## Definition surfaces

Mods can add recipes, machines, utility devices, fluids, vehicles, signal devices, contracts, faction preferences, site templates, anomaly families, explanations, icons and UI contributions. All reference namespaced definitions. Dependency admission verifies every referenced definition and required capability.

A replacement production rule uses the same canonical transaction service. A mod cannot claim compatibility while maintaining a private unaccounted copy of shared goods. Definition removal requires explicit migration for existing entities and orders.

## Extension acceptance

A sample mod adds a powered ceramic kiln, a clay-processing recipe, a filtered hopper, a barge variant, a trade request for ceramics, and an anomaly-resistant glaze. The sample must work through normal jobs, UI, save/load and transport without client/server engine source edits.

## Failure vocabulary

Use structured reasons for missing input, output full, no power, no operator, access denied, graph stale, route blocked, insufficient draft, lock occupied, contract expired, unknown definition, quota exceeded and transfer pending. Localised prose belongs to the client catalog; the authoritative reason remains stable.
