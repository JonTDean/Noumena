# v0.12 player information and controls

## Overlays

| Overlay | Values | Decision supported |
|---|---|---|
| Resources | Known material and prospecting confidence | Extraction and expansion |
| Growing | Fertility, moisture, temperature suitability | Crop placement |
| Shelter | Room boundary, roof, exposure, access | Housing repair |
| Temperature | Room/outdoor values and major contributors | Heating and clothing |
| Water | Level, flow direction, barriers, queued rebuild | Flood control |
| Utilities | Source, capacity, head, power, contamination | Supply diagnosis |
| Health | Conditions, care priority, reachable care | Treatment allocation |

Labels, patterns, and symbols accompany colours. Unknown values remain unknown rather than showing
unearned information. Overlay queries are bounded to requested regions.

## Architect workflow

Preview footprint, supports, access points, material demand, and predicted topology changes.
Warn about a potential breach or isolated occupant without forbidding a valid deliberate command.
Once built, inspection shows actual state; prediction must not conceal delayed basin/room rebuilding.

## Water-device drawer

```text
North intake pump
Source: reservoir 12 — available volume shown from authoritative query
Destination: east irrigation tank
State: blocked — insufficient supplied power
Demand / supplied power: authoritative values
Head / rated head: authoritative values
Flow this interval: committed volume
[Inspect source] [Inspect power] [Change target] [Stop]
```

A pending terrain rebuild is distinct from zero water. A closed valve is distinct from exhausted supply.
Contamination exposes the affected source and treatment options, not just an unexplained red icon.

## Food planner

Display current edible stock, reserved quantities, spoilage horizon, known consumption, next harvest,
and forecast assumptions. Forecasts are labelled estimates, not promises under raids or storms.
Selecting a shortage links to the relevant crop, storage, recipe, or animal-care action.

## Clinical panel

Show each condition, affected capacity, assigned caregiver, supplies, care stage, and current risk.
Do not imply a guaranteed cure from a progress bar. Explain missing supplies separately from poor prognosis.

## Alerts

Prioritise immediate threats (breach, lethal exposure, clinical emergency), then shortages and planning.
Group repeated alerts by cause and affected area. Dismissing an alert changes presentation only.
A resolved alert records the reason it cleared. All text uses localisation keys and parameterised units.
