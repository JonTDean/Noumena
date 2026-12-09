# v0.13 content and progression catalog

Everything here is proposed initial game content, not implemented assets or real medical guidance.
Read [progression authority](../expansion/progression.md). Values are explicit starting defaults
that future playtests may amend with matching tests and migration notes.

## Manual supply chains available before v0.14

| Chain | Obtainable inputs | Manual work and station | Output and useful sink |
|---|---|---|---|
| Teaching materials | v0.12 timber/fibre, charcoal pigment | Workbench and scholar | Slates/books consumed or worn by learning |
| Clinical dressings | Fibre/cloth, clean water | Tailoring/clinical preparation | Surgery and wound care |
| Sterile instruments | Metal ingot, fuel, clean water | Smithing and sterilisation work | Reusable instruments with condition |
| Prosthetic frame | Metal/wood, cloth straps, tools | Skilled workbench | Functional limb component |
| Laboratory reagents | Cultivated herbs, minerals, clean water | Mortar, still, manual laboratory | Analysis and intervention |
| Study focus | Quartz/mineral, crafted housing, scholar work | Study bench | Training and ability preparation |
| Ritual supplies | Authored food, pigment, fibre and focus | Ordinary workshops | Practices and multi-pawn rituals |
| Rehabilitation aids | Timber, cloth, metal fittings | Workbench | Mobility and supervised recovery |

Each recipe needs actual lot inputs, work units, station requirements, outputs, waste and wear.
No laboratory requires an electronic assembler introduced only in v0.14. Later machines can improve
throughput, but do not replace this version's obtainable manual route.

## Initial traditions

| Tradition | Shared emphasis | Practice and place | Likely disagreement |
|---|---|---|---|
| Hearthkeepers | Care, hospitality, continuity | Communal meal in accessible hall | Private stock hoarding during shortage |
| Seekers of the Open Word | Discovery, teaching, examination | Study gathering in library/classroom | Suppressing an observed finding |
| The Living Covenant | Ecological stewardship, reciprocity | Restoration work and seasonal gathering | Wasteful extraction and contamination |
| The Measure | Fairness, order, fulfilled obligations | Public accounting and mediation | Arbitrary exceptions and broken promises |

These are authored starting traditions, not mandatory alignments. Each pawn can disagree with a teaching.
A custom tradition composes admitted teachings and practices without acquiring arbitrary free powers.

## Institutional content

Council: mediation, access proposals, delegated public works.
Guild: apprenticeships, shared equipment, quality standards and mutual assistance.
School: curriculum, attendance, instructor allocation and progress review.
Clinic: triage, procedure schedules, supplies, rehabilitation and follow-up.
Faith community: practices, festivals, pastoral care and internal disagreement.
Mutual-aid association: transparent contributions, relief requests and shared reserve use.

Each institution has at least one recurring activity, one resource request, one failure/recovery
scenario, and one inter-institution interaction. Merely changing its title is insufficient content.

## Genetic adaptation floor: twelve definitions

| Adaptation | Benefit | Cost or constraint |
|---|---|---|
| Cold tolerance | Reduced cold exposure | Increased food demand |
| Heat tolerance | Reduced heat exposure | Increased water demand |
| Low-light vision | Better dim-light perception | Bright-light sensitivity |
| Efficient digestion | More use from coarse food | Restricted preferred nutrient profile |
| Dense musculature | Greater carrying capacity | Higher rest and food demand |
| Flexible joints | Improved climbing/access | Greater vulnerability to certain injuries |
| Reinforced skin | Reduced minor surface injury | Reduced tactile precision |
| Rapid clotting | Lower bleeding duration | Authored clinical complication risk |
| Toxin filtration | Improved tolerance of one toxin class | Increased water and recovery demand |
| Aquatic respiration | Longer safe submersion | Dry-environment discomfort |
| Heightened hearing | Better hearing observations | Noise sensitivity |
| Slow metabolism | Reduced resting consumption | Slower recovery and exertion response |

Do not use a universal positive/negative point total as the only balance mechanism. The actual
scenario must exercise the downside. Adaptations need compatible anatomy and named incompatibilities;
for example, incompatible expression at one locus cannot both apply at full strength.

## Augmentation floor: six families

| Family | Functional purpose | Requirement and continuing cost |
|---|---|---|
| Functional limb | Restore movement/manipulation | Compatible mount, fitting, rehabilitation |
| Reinforced limb | Improve load handling | More maintenance and tool-interface limits |
| Sensory aid | Restore/improve a sensory channel | Calibration and environmental limits |
| Filtration implant | Reduce an authored exposure | Replacement media and clinical follow-up |
| Neural interface | Interface with trained capability/tool | Specific training and fatigue |
| Mobility support | Improve stability and walking | Wear, repair and compatibility with terrain |

Every family includes at least one obtainable base design. Advanced alternatives belong to later
content tiers, not to an unexplained capability grant. A prosthesis is still an owned item before
installation; after fitting, its custody becomes an installed-part record.

## Ability floor: eight definitions

| Discipline / ability | Effect | Cost and counter |
|---|---|---|
| Perception: Trace Sense | Observe a recent local trace | Focus and proximity; obscured traces fail clearly |
| Perception: Veil Sight | Reveal a bounded hidden phenomenon | Preparation and fatigue; warded targets resist |
| Warding: Shelter Mark | Temporary local exposure protection | Focus item and duration; limited area |
| Warding: Quiet Boundary | Suppress one authored disruptive effect | Maintained concentration; interruption breaks it |
| Restoration: Steady Pulse | Stabilise a defined acute condition | Focus and fatigue; does not regrow parts |
| Restoration: Guided Recovery | Improve a defined rehabilitation interval | Training and supplies; cannot skip care requirements |
| Translocation: Short Step | Move the actor to a valid nearby location | Focus, range, destination capacity and cooldown |
| Translocation: Recall Token | Move an owned marked small lot locally | Mass limit and custody transaction; no cross-world shortcut |

Ability costs are configured in content definitions; initial acceptance fixtures pin them explicitly.
No unknown-cost ability can be selected from the UI. Target validation precedes irreversible cost
unless the definition visibly declares a preparation expenditure.

## Initial education and social activity set

Curricula: literacy/study, domestic craft, agriculture, clinical assistance, mechanical craft,
and discipline foundations. Apprenticeships consume instructor capacity rather than spawning skill.
Social activities: conversation, shared meal, recreation, collaborative work, care visit, mediation,
commemoration, and festival. Every activity has a place, time, participant and interruption model.

## Progression graph

```mermaid
flowchart TD
    Home[Stable home and food] --> School[Teaching materials and school]
    Care[Basic clinic] --> Instruments[Manual sterile instruments]
    Instruments --> Surgery[Advanced procedures]
    Surgery --> Augments[Prostheses and rehabilitation]
    School --> Lab[Manual laboratory and analysis]
    Lab --> Genes[Adaptations and interventions]
    School --> Study[Discovery and discipline study]
    Study --> Powers[Trained abilities]
    Home --> Community[Institutions and shared practice]
    Community --> School
    Community --> Care
    Genes --> Industry[Later v0.14 automation]
    Augments --> Industry
```

## Content definition completeness

Every catalog entry must specify namespaced ID, localised name/description, prerequisite graph,
acquisition path, input/output units, work and calendar durations, eligible actors/targets, costs,
limits, failures, icon/animation/audio requirements, mod replacement policy, and acceptance fixture.
A placeholder may be used during development but does not satisfy final content readiness.

## Proposed initial tuning sheet

These numbers are starting gameplay defaults, selected for reproducible fixtures. They are not owner
requirements or measured balance. Changing them requires a content revision and matching acceptance
updates. One base worker at 1000-permille work capacity completes one work unit per simulation tick;
actual work modifiers use the shared job rules. Quantities below are item units unless stated otherwise.

| Recipe | Inputs | Work units | Outputs | Operating requirement |
|---|---|---:|---|---|
| Teaching slate | 1 stone, 1 charcoal | 120 | 1 teaching slate | Workbench, craft capability |
| Dressing pack | 2 cloth, 1 clean-water portion | 180 | 4 dressings | Clinical preparation table |
| Instrument kit | 2 iron ingots, 1 timber | 600 | 1 instrument kit | Smithing workbench, 1 fuel consumed |
| Sterilise kit | 1 instrument kit, 2 clean-water portions | 300 | Same kit marked sterile | Steriliser, 1 fuel consumed |
| Basic prosthetic frame | 2 planks, 1 iron ingot, 1 cloth | 900 | 1 limb frame | Workbench, instrument kit wear |
| Analysis reagent | 2 medicinal herbs, 1 mineral salt, 2 clean-water portions | 300 | 2 reagent units | Manual laboratory |
| Study focus | 2 quartz, 1 copper ingot, 1 fibre | 600 | 1 study focus | Study bench, scholar work |
| Mobility support | 2 planks, 2 cloth, 1 iron ingot | 480 | 1 mobility aid | Workbench |

Clean-water portions resolve to v0.12's authoritative unit; the integrator must link that definition,
not create a second volume system. Sterilising transforms the existing kit's condition rather than
creating a second copy. Instrument wear is 1 condition point per procedure; a kit at 0cannot qualify.
At admission all named materials require a valid v0.12 source or an explicit manual recipe.

### Genetic expression modifiers

All values are relative modifiers applied once through physiology, never multiplied again by UI or
background summaries. A modifier of+200 permille means20%relative change to its named baseline.

| Adaptation | Initial useful modifier | Initial balancing modifier |
|---|---|---|
| Cold tolerance | Cold injury accumulation -250 permille | Food demand +150 permille |
| Heat tolerance | Heat injury accumulation -250 permille | Water demand +200 permille |
| Low-light vision | Dim-light perception range +250 permille | Bright-light precision -100 permille |
| Efficient digestion | Coarse-food nutrition +200 permille | Refined-food nutrition -100 permille |
| Dense musculature | Carrying capacity +250 permille | Food demand +200 permille |
| Flexible joints | Climbing work cost -200 permille | Joint injury severity +150 permille |
| Reinforced skin | Surface injury severity -200 permille | Fine manipulation speed -100 permille |
| Rapid clotting | Bleeding duration -250 permille | Recovery rest demand +150 permille |
| Toxin filtration | Selected toxin accumulation -300 permille | Water demand +150 permille |
| Aquatic respiration | Breath reserve +1000 permille | Dry exposure discomfort +200 permille |
| Heightened hearing | Hearing radius +250 permille | Noise discomfort +250 permille |
| Slow metabolism | Resting food demand -200 permille | Recovery work rate -150 permille |

Clamp final physiological multipliers to admitted safe definition ranges before use. An adaptation
cannot reduce a required resource cost below zero. Different adaptation sources cannot accidentally
apply the same expression twice after travel, inheritance, or migration.

### Ability operation defaults

A trained base pawn has1000 focus capacity. Safe rest restores 100 focus per calendar day with saved
integer remainders. Training initially requires 3600 work units and one study-focus station reservation
per ability. Focus is capability state, not an item lot; focus items still use ordinary custody.

| Ability | Preparation ticks | Focus cost | Cooldown ticks | Initial range / duration |
|---|---:|---:|---:|---|
| Trace Sense | 60 | 50 | 600 | 6 tiles; one trace observation |
| Veil Sight | 120 | 100 | 1800 | 4 tiles; 600tick observation window |
| Shelter Mark | 180 | 150 | 3600 | 3 tile radius; 3600 ticks |
| Quiet Boundary | 180 | 150 | 3600 | 3 tile radius; maintained up to 1800 ticks |
| Steady Pulse | 120 | 100 | 1800 | Adjacent patient; one stabilization stage |
| Guided Recovery | 300 | 150 | 7200 | Adjacent patient; next600 ticks recovery +250 permille |
| Short Step | 60 | 150 | 1800 | Actor moves up to 4reachable destination tiles |
| Recall Token | 120 | 100 | 1800 | Owned marked lot up to 8 tiles; max 10 kg |

Range is measured in world tiles using the navigation metric declared by the capability; base local
abilities use Manhattan distance and respect vertical accessibility. Short Step can cross ordinary
walkable gaps only where an authored clear line-of-effect exists; it cannot pass closed warded barriers.
Recall Token moves a single valid lot or an explicitly split quantity into reserved destination capacity.
Mass is converted through the economy definition's canonical unit before validation.

Shelter Mark reduces the authored exposure accumulator by 250 permille while active. Quiet Boundary
suppresses one named effect class and ends when concentration breaks. Steady Pulse reduces an authored
acute bleeding accumulator by 250 permille once; it does not remove the wound. These modifiers cannot
stack with themselves through overlapping copies or retry commands.

### Clinical and education fixture defaults

A basic limb installation requires 1frame,2dressings,1sterile kit reservation, clinician skill >=5,
600preparation work units,1200operating work units, and 600stabilisation work units. The frame commits
when installation begins; each dressing commits at its named stage. Rehabilitation requires 3600actual
supported work units across scheduled sessions. Baseline successful fitting restores 800 permille of the
replaced part's uninjured function; authored advanced designs may improve this.

A basic lesson requires 300actual teacher work units with a present student and gives 10 experience in
its curriculum skill. A class supports at most 8present learners per instructor in the initial catalog.
A missed lesson awards0 experience. These fixtures must use the existing skill progression conversion,
not create a competing level threshold table.
