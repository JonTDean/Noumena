# v0.11 content and fixture catalog

This milestone connects existing content. It does not need a large new catalog to establish correctness.
All numeric fixture amounts below are proposed test defaults, not a rebalance of published saves.

## Minimum connected chain

| Source | Operation | Output | Consumer |
|---|---|---|---|
| Stone terrain | Mine | Stone lot | Building or stone tool |
| Iron deposit | Mine | Iron ore lot | Furnace |
| Copper deposit | Mine | Copper ore lot | Copper processing fixture |
| Coal deposit | Mine | Coal lot | Authored fuel recipe |
| Mature tree | Harvest | Timber lot | Sawbench or fuel |
| Mature grain crop | Harvest | Grain lot | Kitchen |
| Timber | Saw | Planks | Tool or furniture |
| Ore and fuel | Smelt | Ingot and authored waste | Tool recipe |
| Ingot and handle material | Craft | Tool | Equipped resident |
| Food ingredients | Cook | Meal | Actual hunger need |

Every definition declares unit, stack rules, storage restrictions, production inputs, and a useful sink.
Do not map all ores to generic stone during the transitional implementation.

## Connected-colony fixture

Twelve named residents have stable IDs and deliberately varied skills/priorities.
The fixture includes a furnace, sawbench, kitchen, workbench, beds, stockpile, infirmary location,
and a gate destination with reserved capacity. Their initial goods are declared once in the setup.
At least one household, friendship, injury, trade offer, research project, and interrupted job are active.
No assertion may create the missing resource immediately before testing its consumer.

## Fixture accounting

Record initial totals by definition and custody. Record terrain yields, recipe transformations,
consumption, salvage, and outbound/inbound transfers. End totals must reconcile with these receipts.
A recipe may transform units across definitions; conservation means authored stoichiometry plus
recorded sinks, not equal item counts for unlike materials.

## Content validation

Reject missing definition references, cycles in mandatory recipe prerequisites, negative/overflowing
quantities, impossible output capacity, missing station capabilities, and ambiguous legacy mappings.
A definition can be intentionally unreachable only when explicitly marked scenario-only; such a
fixture cannot certify ordinary campaign acquisition.

## Balance boundary

v0.11 fixes resource truth. It must not disguise a balance change as migration by multiplying stocks,
replacing arbitrary materials with higher-value ones, or awarding new technologies to old colonies.
Later content grows through definition catalogs while these accounting rules remain stable.
