# v0.12 system interactions

| Trigger | Producer → consumer | State/resources | Cadence and authority | Feedback/recovery | Proof |
|---|---|---|---|---|---|
| Rain | Weather → terrain water | Added volume with source receipt | Scheduled world event | Rain and water overlay | SS-A03 |
| Thaw | Snow store → water | Equal volume moved between phases | Temperature schedule | Rising water warning | SS-A03 |
| Pump operates | Power/labour → utilities | Water moved, energy consumed | Device transaction | Flow/head/power reason | SS-A07 |
| Irrigation | Utilities → soil | Water consumed into moisture | Farm demand | Moisture overlay | SS-A04 |
| Harvest | Ecology → goods | Plant yield becomes lots | Worker commit | Crop and stock change | SS-A04 |
| Meal consumed | Goods → needs | Food quantity consumed | Resident action | Nutrition and pantry | SS-A05 |
| Cold store fails | Power → freshness | Cooling modifier ends | Environmental update | Spoilage forecast | SS-A05 |
| Wall removed | Construction → rooms/water | Connectivity revision | Terrain commit | Shelter/flood preview | SS-A06 |
| Dam breached | Structure → water/health | New portal, flow, exposure | Consequential region update | Warning and evacuation | SS-A08 |
| Animal fed | Goods → husbandry | Feed consumed, condition improves | Animal care | Product forecast | SS-A09 |
| Wound treated | Care → health/social | Supplies spent, condition modified | Care commit | Recovery and aid fact | SS-A10 |
| Building salvaged | Places → goods | Structure removed, salvage output | Deconstruction commit | Recovery receipt | SS-A11 |

## Flood recovery chain

```mermaid
flowchart TD
    B[Barrier breach] --> W[Water enters settlement]
    W --> H[Homes lose habitability]
    W --> F[Food storage damaged]
    W --> C[Clean water contaminated]
    H --> E[Evacuation and temporary shelter]
    F --> R[Supply demand]
    C --> M[Medical and treatment demand]
    E --> P[Repair priorities]
    R --> P
    M --> P
    P --> S[Restored settlement]
```

Later v0.13 appraises losses and aid through scoped facts; v0.14 provides external trade and transport.
v0.12 recovery must also work locally through emergency stores and accessible local resources.

## Avoid circular prerequisites

Basic cooking must be possible before powered refrigeration.
A primitive well or carried water must precede electric pumping.
First shelter must not require industrial metal or a functioning hospital.
Basic bandaging must be possible before advanced surgery.
Manual irrigation and drainage must precede automated control circuits.
These bootstrap paths are specified in the content catalog and tested with no developer-spawned inputs.
