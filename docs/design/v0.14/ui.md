# v0.14 interface and explanation requirements

Extend existing colony and realm drawers. This document defines behaviour and information hierarchy, not a replacement visual style.

## Selected machine

Show product, order mode, input availability, work progress, energy granted/requested, operator, output space, maintenance and current reason. The primary action changes with state: queue, pause, repair, inspect blocker or cancel. Cancellation previews refundable inputs separately from consumed operating costs.

```text
Powered furnace • Working
Iron ingot: 6 / 20 batches
Input: iron ore 28 available; fuel 4 available
Power: 200 / 200 W granted
Output: 18 / 40 capacity, 4 reserved
[Inspect inputs] [Change target] [Pause] [Cancel remaining]
```

Values are illustrative presentation examples, not a claim about current runtime or fixed machine balance.

## Network overlays

| Overlay | Shows | Selection action |
|---|---|---|
| Power | Connected components, current load, priority, outage | Inspect bottleneck and downstream impact |
| Fluids | Type, capacity, contamination, flow direction | Inspect incompatible port or full byproduct tank |
| Logistics | Available/reserved/in-transit quantities | Follow an actual lot or shipment |
| Rail | Occupied, reserved and available blocks | Identify train and safe stopping position |
| Waterway | Draft-safe depth, width, clearance, locks | Show why a boat cannot pass |
| Circuit | Last sampled value, output, latency and faults | Trace a signal to its source |
| Diplomacy | Claims and actual access permissions | Open applicable agreement |

Use line patterns, icons and text as well as colour. Hide unknown foreign inventories and unobserved sites. A world map is not permission to reveal all faction stock.

## Route editor

Select origin, destination, mode and stops. Preview path validity, estimated travel, transfer points and known access conditions. Confirming creates a service; assigning a vehicle is separate and validated. Invalid legs remain highlighted with a specific repair action. Timetables show expected versus actual arrival and why delays occur.

## Contract review

Before acceptance show parties, goods, quantity, quality, delivery destination, deadline, reward, deposit, partial-delivery policy, failure terms, access assumptions, and signatory. Never hide a resource debit behind a generic Accept button. Accepted terms remain readable in history.

## Alerts

Group repeated alerts by root incident: one power shortage can affect many machines. Preserve the affected entity list without emitting hundreds of identical popups. Critical safety and custody incidents stay visible until acknowledged or resolved; acknowledgements do not resolve the underlying simulation state.

Every alert offers a location or entity link, reason, current consequence and feasible next action. Examples: “Train waiting: block occupied by Train 7”; “Barge stranded: depth 2, required 3”; “Contract delayed: destination access revoked.”

## Background activity

Show interval, production completed, goods consumed, shipments moved, casualties, treatments, discoveries and unresolved blockers. Allow drill-down to receipts and affected actors. Distinguish current observation from older reports; do not imply continuous player knowledge of secret foreign activity.

## Mod surfaces

Mods provide localisable labels, icons, explanations, optional detail sections and overlay contributions through admitted definitions. Mod UI cannot directly mutate inventories; it submits ordinary authoritative commands.

## Interaction acceptance

Keyboard and pointer paths must both support queueing production, diagnosing a route, accepting a contract, and issuing an expedition order. Selection must survive sorting and network updates by stable ID. A closed drawer must not retain a hidden unacknowledged destructive command.
