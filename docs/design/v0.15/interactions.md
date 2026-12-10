# v0.15 cross-system interactions

| Trigger | Source → consumer | State / timing | Player result | Failure and acceptance |
|---|---|---|---|---|
| Research completed | Research → content index | Unlock set, committed tick | Newly obtainable options | No free machine; N15-PROGRESSION |
| Goods produced | Economy → ambition observer | Unique production receipt | Industry progress | Duplicate fact ignored; N15-AMBITIONS |
| Treaty fulfilled | Diplomacy → ambition observer | Durable agreement outcome | Cooperation milestone | Personal friendship alone insufficient |
| Site resolved | Exploration → journal | Known facts and outcome | Discovery progress | No reward on repeated render |
| Ability taught | People → mastery track | Learner capability and teaching receipt | Mastery milestone | Must be real training and costs |
| Need crisis | Health/food → tutorial | Relevant reason and context | Recovery guidance | Guidance cannot spawn food |
| Machine blocked | Production → dashboard | Current reason and source revision | Drill-down to bottleneck | Stale view refreshes before command |
| Colony expands | Population → query layer | More stable-ID rows | Paginated roster | Sorting cannot retarget orders |
| Setting changed | World policy → domains | Effective tick and versioned values | Transparent future behaviour | No retroactive age rewrite |
| Package edited | Authoring → admission | Definition manifest | Field-level diagnostics | Invalid references block preview |
| Save fails | Persistence → recovery UI | Original valid save retained | Clear backup choice | No false success |
| Player reconnects | Session → UI | Rights and current revisions | Correct ongoing work | No duplicate construction or reward |

## Worked campaign chain

```mermaid
flowchart TD
    A[Choose Colony Charter] --> B[Learn shelter and food]
    B --> C[Meet residents and assign work]
    C --> D[Observe a winter shortage]
    D --> E[Diagnose stock and preservation]
    E --> F[Research and build a solution]
    F --> G[Establish regional supply]
    G --> H[Choose prosperity or industry ambition]
    H --> I[Complete real milestones]
    I --> J[Continue sandbox with new goals]
```

## Five ambition connections

| Track | Required upstream systems | Observable achievement | Must not substitute |
|---|---|---|---|
| Prosperity | Food, housing, health, utilities, people | Sustained supplied residents over calendar time | A decorative happiness number |
| Industry | Extraction, recipes, energy, logistics, transport | Sustained useful output with accounted inputs | Cumulative free item spawning |
| Diplomacy | Factions, trade, treaties, permissions | Fulfilled cooperation among distinct parties | One dialogue click |
| Discovery | Sites, worlds, words, expeditions, knowledge | Persistent solved mysteries and verified return | Visiting map coordinates only |
| Mastery | Research, medicine, genetics, abilities, teaching | Safe demonstrated capability and knowledge transfer | A single expensive unlock |

## Notification to action

A low-food alert links to stocks, spoilage, consumption and incoming contracts. Selecting the cause opens the appropriate domain control. The player may preserve food, alter production, repair a route, trade, or ration according to available rules. The tutorial can explain these alternatives; it must not choose one by silently overriding the colony.

## Cross-version obligations

- Earlier versions must provide structured reason codes and public queries; v0.15 does not parse arbitrary UI strings to infer state.
- v0.13 supplies explainable personal choices and clock semantics; v0.15 presents them consistently across dossiers, journals and tutorials.
- v0.14 supplies actual transport and contract receipts; ambition observers consume those rather than hypothetical route plans.
- Authoring reuses every earlier definition surface. A feature with no public definition route is a modding gap, not an excuse to add a privileged editor switch.
