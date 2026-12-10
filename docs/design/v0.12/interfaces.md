# v0.12 proposed interface contracts

Interfaces below are specification-level families, not existing symbol names.
Use [shared contracts](../expansion/contracts.md) for stable identity, ownership, and transactions.

| Family | Inputs | Result | Invariants |
|---|---|---|---|
| Deposit inspection | Coordinate, viewer knowledge | Material/yield knowledge | Prospecting does not alter stock |
| Harvest request | Source entity, worker, expected revision | Work order and yield receipt | Source consumed once |
| Grow policy | Zone, crop definition, schedule | Validated growing assignment | Suitability and seed demand visible |
| Husbandry policy | Animal/enclosure, handler, production policy | Care/collection jobs | Real animal and feed |
| Room assignment | Room revision, use, residents | Assignment or access failure | Furniture remains physical |
| Water transfer | Source, destination, volume, topology revisions | Atomic transfer receipt | Volume and reachability |
| Device policy | Device, operating target, owner | Scheduled bounded operation | Power/head/capacity enforced |
| Gate/sluice control | Structure, desired state, expected revision | Topology change or physical failure | No stale graph commit |
| Treatment order | Patient, condition, caregiver, supplies | Care plan and progress | Same canonical health |
| Salvage order | Target, worker, output destination | Work and declared recovered goods | No duplicate structure refund |

## Data definitions

Deposit: resource reference, source capacity, yield table, extraction capability, work and waste.
Crop: seed, suitable conditions, growth requirement, yield, regrowth rule, failure outputs.
Animal: diet, habitat, reproduction, maturation, products, handling capability, body definition.
Building: footprint, construction stages, support/access, permeability, heat exchange, usable slots.
Fluid device: ports, capacities, head limits, power/labour, allowed media, contamination handling.
Condition: causes, progression, symptoms, capacity effects, treatments, recovery and death rules.

## Water topology API

Expose authorised read queries for levels, volumes, connected regions, portals, and pending rebuilds.
Mutations express construction or device intent; mods do not arbitrarily overwrite volume totals.
An explicitly creative source uses a declared source term and is visible in accounting.
Topology version accompanies plans. Rebuilding a basin cannot reset its water or duplicate pipe contents.

## Units

Use existing integer liquid units at the terrain boundary and checked explicit conversion at utility
ports. Temperature, energy, growth, contamination, and moisture each declare units in their definitions.
Never mix litres and terrain-depth units without a documented conversion and remainder accumulator.
Rendering interpolation does not alter simulation units.

## Mod replacement

Mods can add deposits, crops, species, buildings, treatments, and devices through admitted definitions.
Replacing a solver or treatment rule must preserve public ownership/accounting and save contracts.
Missing required definitions produce actionable load/admission errors, not substituted valuable goods.
