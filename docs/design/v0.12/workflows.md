# v0.12 player workflows

## WF12-01 — Establish in a difficult climate

1. Inspect the embark view for water, growing season, deposits, wildlife, and temperature range.
2. Choose an accessible shelter site and designate initial gathering without exhausting food reserves.
3. Build storage, beds, a cooking place, and an appropriate heat or cooling strategy.
4. Secure drinking water and sanitation before expanding the population.
5. Plant suitable crops or use hunting/fishing when the first harvest is too distant.
6. Inspect projected consumption against stored food and fuel.
Failure: an unsuitable crop shows temperature/moisture constraints before and after sowing.
Recovery: change crop, irrigate, preserve wild food, or relocate the plot; the UI never fabricates yield.

## WF12-02 — Prepare for winter

Check remaining growing days, household occupancy, insulation, fuel, clothing, animal feed, and food
shelf life. Queue preservation and fuel production. Assign reachable warm sleeping places.
When an unexpected cold snap arrives, exposed residents show contributing conditions and reachable
shelter options. Direct hazardous work remains available with explicit exposure consequences.

## WF12-03 — Two-storey home

Place supports/floors/stairs and walls, deliver material, roof the upper enclosure, then inspect room
boundaries. Place beds and heating, assign residents, and verify each sleeping position is reachable.
Removing stairs must not leave occupants silently teleported downstairs. Show blocked access and allow
construction of a valid recovery route. Privacy and temperature update after door/window changes.

## WF12-04 — Farm and herd

Set crop and enclosure policies. Supply seed, water, feed, shelter, and handling labour.
Watch planting, growth, harvest, products, and storage as physical jobs. Reserve winter feed before
allowing ordinary consumption to use the same stock. A hungry animal produces less according to its
species rules; its output is not a fixed counter independent of nutrition.

## WF12-05 — Dam and irrigation

```mermaid
sequenceDiagram
    participant Player
    participant Construction
    participant Hydrology
    participant Utilities
    participant Farm
    Player->>Construction: Build barrier and sluice
    Construction->>Hydrology: Commit topology revision
    Hydrology->>Hydrology: Rebuild affected basin and portals
    Player->>Utilities: Request irrigation supply
    Utilities->>Hydrology: Reserve available water
    Hydrology-->>Utilities: Commit extracted volume
    Utilities->>Farm: Deliver accounted moisture
```

Inspect capacity, spillway elevation, upstream risk, and downstream needs. Fill gradually and observe
actual flow. A blocked channel shows its physical obstruction. Cutting a new channel changes topology;
it is not a UI-only route. Lock chambers expose fill, equalise, and gate-opening states.

## WF12-06 — Contaminated water

A supply warning identifies affected source/network and known contamination. Restrict ordinary use,
provide an alternative supply, treat stored water, and isolate wastewater ingress.
If residents are already ill, care uses actual supplies and symptoms. Clearing a warning requires
corrected state or treatment; dismissing the notification cannot clean the network.

## WF12-07 — Flood recovery

Pause to inspect flow and issue evacuation/closure orders. Stop unsafe pumps, open a spillway where
feasible, move reachable goods, and establish temporary shelter. After water recedes, inspect building
condition, food losses, contamination, and injured residents. Repair or salvage explicitly.
The recovery ledger distinguishes recovered goods, destroyed goods, consumed supplies, and surviving
reservations. Saving during evacuation preserves positions and jobs.

## WF12-08 — Scarce medical supplies

Select an injured worker, inspect wounds and risks, choose treatment priority, assign caregiver and
reachable care location, then reserve supplies. If supplies run out, show the pending treatment stage.
A second caregiver cannot spend the same bandage. Cancelling before use returns it; cancelling after
use retains the treatment and resource history. Resume care when new supplies arrive.
