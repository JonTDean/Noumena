<!-- SPDX-FileCopyrightText: 2026 Noumena contributors -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Modding Living Settlements (v0.5)

Mod API `0.6` introduces `Phase::Settlement` (`ModSet::Settlement`) and public `noumena_mod_sdk::schema::settlement` records so external mods can extend or replace social life, rooms, buildings, workshops, industry, power, and road/rail transit using only the documented SDK and host ABI.

## Public Schemas (`noumena_mod_sdk::schema::settlement`)

- **People (`schema::settlement::people`)**:
  - `IdentityRecord`, `NeedsRecord`, `SkillsRecord`, `AgencyRecord` (player-order override & autonomy cadence)
  - `RelationshipRecord` (friendship, rivalry, adult mutual romance, family), `MemoryRecord` (ring-bounded)
  - `BeliefState`, `DoctrineRecord` (tenets, taboos, rituals), `HouseholdRecord`, `InstitutionRecord`, `EducationRecord`, `HealthConditionRecord`
- **Places (`schema::settlement::places`)**:
  - `BuildingRecord`, `RoomRecord` (stable split/merge IDs, shelter, comfort, temperature/light/noise), `AccessRuleRecord`, `RoofRecord`, `EnvironmentalNodeRecord`
- **Economy (`schema::settlement::economy`)**:
  - `ItemLotRecord`, `StorageContainerRecord`, `ReservationRecord` (with expiry), `WorkshopRecord`, `RecipeRecord`, `WorkOrderRecord`, `PowerGridRecord`, `MachineRecord`, `TransferLinkRecord`, `NetworkGraphRecord`, `VehicleRecord`, `RouteScheduleRecord`, `SignalBlockRecord`, `ResearchProgressRecord`, `LogisticsMetricsRecord`
- **Commands & Queries (`schema::settlement::commands`)**:
  - `SettlementCommand` (order overrides, households, room uses, recipes, machines, transit routes, research)
  - `SettlementQuery` / `SettlementQueryPage` (`<= 128` rows, `<= 64 KiB` bounded pages)

## Base Content Data Files

Base definitions live in TOML under `content/base/data/settlement/` and are embedded into the base package:

- `content/base/data/settlement/people.toml` — traits, needs, doctrine seeds, life-stage parameters
- `content/base/data/settlement/places.toml` — furniture, room roles, doors/locks, roof & environment rules
- `content/base/data/settlement/economy.toml` — recipes, power generators/machines, vehicles, track signals, tech nodes

## Extending or Replacing Settlement Behaviour

1. Declare `api_version = "0.6"` in your package manifest (`noumena-mod.toml`).
2. Subscribe to `Phase::Settlement` to react to `noumena.base:settlement_event` or inspect/mutate public settlement components via `host.query` / `host.submit`.
3. To replace base settlement behaviour completely (e.g., total-conversion social or economy rules), omit or override the base settlement rule module while keeping `noumena.base:settlement_command` and `SettlementSnapshot` contracts compatible.
4. Keep all handlers strictly deterministic (no host wall-clock, no `HashMap` iteration order dependencies; use `BTreeMap`/`BTreeSet` and `host.random_u64`).
