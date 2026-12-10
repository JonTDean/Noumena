# v0.15 gameplay and delivery specification

Parent: [overview](README.md). Shared decisions remain in [decision register](../expansion/decisions.md).

## N15-01 — Coherent progression

Research, discovery, practical construction and social institutions form one progression graph. A research node names prerequisites, work, materials, study location, knowledge evidence, unlock definitions and a player-facing explanation. Technology grants capability, not completed machines or goods.

Separate research prerequisites from availability conditions. A colony may know refrigeration but lack copper. The interface must distinguish “not understood,” “understood but unaffordable,” “materials available but no suitable workshop,” and “ready.” Show the first actionable bottleneck and the rest on demand.

Audit every required path from primitive resources to advanced goals. A cycle is allowed only when an explicit obtainable seed route exists; it must not strand a campaign. Rare optional discoveries may branch progression but cannot secretly gate all survival recovery. Skills and institutions can accelerate or specialise work; one absent randomly generated personality must not make a standard campaign unwinnable.

## N15-02 — Optional ambitions

Ambitions are selectable long-term tracks: prosperity, industry, diplomacy, discovery, and mastery. They observe actual committed simulation outcomes. They do not maintain a separate fake campaign economy.

An ambition definition contains eligibility, milestones, dependencies, observation rules, reward, failure/recovery conditions, visibility and repeat policy. Progress is recorded from event IDs or bounded authoritative queries. Completing a milestone emits one receipt. Repeated loading, joining or selecting cannot duplicate rewards.

The player may select several ambitions or none. Selection changes guidance and tracking, not the underlying physics or NPC permissions. Completed ambitions stay recorded when the world later changes; ongoing maintenance objectives show a separate current status. A later famine does not erase the historical fact that a colony once achieved prosperity.

Rewards are knowledge, authored recognition, optional scenario opportunities or accounted items from explicit sources. They must not be mandatory power inflation that makes all other playstyles obsolete. Completion offers continued play, a summary and optional new goals; it never deletes or locks the campaign.

## N15-03 — Campaign starts

Provide Lone Founder, Colony Charter, Frontier Settlement, and Industrial Recovery presets. Each declares starting actors and ages, finite possessions, known technologies, world traits, threats, tutorial route, permissions and optional ambition suggestions. The scenario manifest is saved for provenance.

Lone Founder emphasises direct avatar survival and gradual recruitment. Colony Charter introduces work priorities and shared housing. Frontier Settlement begins with a functioning small village facing geographic logistics. Industrial Recovery begins with damaged infrastructure and finite repair stock, requiring diagnosis and restoration rather than instant free production.

Validate each preset for reachable water, food, shelter materials, safe initial placement, and a recovery path. Different seeds can create different difficulty, but a normal preset must not place all essential sources behind a capability it cannot obtain. Custom severe scenarios can deliberately violate comfort assumptions if their description and validation report say so.

## N15-04 — Onboarding and contextual help

Tutorials use actual commands, selections, projections and world outcomes. A step completes because the player performs the real action and the simulation commits the result. It must not mark “crafted tool” complete merely because a panel was opened.

Lessons can be skipped, replayed or resumed without changing resources. They preserve the player's selected control mode and avoid blocking urgent world interaction. If the expected target is destroyed, the lesson identifies an equivalent eligible target or pauses with a reason; it never spawns a replacement silently.

The codex explains concepts, controls, dependencies and consequences. Entries link from reason codes, definitions and selected entities. Knowledge-sensitive entries distinguish general mechanics from discoveries not yet made by the colony. Tutorials are local and deterministic where their actions affect simulation; presentation timing is not authoritative state.

## N15-05 — Management at scale

Provide dashboards for resources, production, utilities, transport, health, people, institutions, diplomacy, worlds and current ambitions. Each supports filtering, sorting, stable identity selection, drill-down and actionable reasons.

Forecasts declare their assumptions and horizon. They are estimates derived from committed stock, reservations, known production and consumption, not guaranteed outcomes. Show confidence or missing inputs as explicit warnings. A forecast cannot reveal private enemy plans or undiscovered sources.

Batch actions preview affected targets, resource commitments and permission failures. The server applies them through ordinary commands. The UI must not bypass resource validation because a request came from a dashboard.

## N15-06 — Content completeness

At least 100 functional recipes and 40 meaningful research projects must be obtainable and useful across the full catalog. These floors are proposed scope requirements, not a request for filler variants. Each item needs an acquisition path, one or more uses, readable presentation and relevant validation.

Review content for orphan inputs, dead-end technology, redundant choices, impossible starting conditions, unbounded resource multiplication, and single points of progression failure. Preserve alternative solutions: food preservation should not demand a single technology; diplomacy should not require a particular supernatural ability.

Finish visual and audio distinctions for actions and states: work, injury, care, social interaction, ability use, machine operation, power loss, transport, flooding and anomalies. Placeholder assets may remain in internal builds but cannot satisfy final visual readiness if they conceal gameplay meaning.

## N15-07 — Accessibility and settings

Complete keyboard and pointer access, remapping, scalable UI, colour-independent signals, readable typography, adjustable audio channels, notification controls, reduced-motion options, and localisation coverage. Reuse existing locale infrastructure and supported language set; do not introduce a parallel translation system.

Gameplay presets are Survival, Storytelling and Creative. Each is an explicit bundle of named settings, displayed before campaign start and saved with the world. Changes show their effective tick and affected rules. Creative actions use the same identity/custody model with explicit creation/destruction receipts; they do not hide accounting violations.

Biological aging defaults to calendar rate. Optional faster aging follows the shared clock policy. Difficulty can alter authored threat frequency or starting resources but must not secretly alter elapsed time, command authority or conservation.

## N15-08 — Authoring through public packages

Authoring supports scenarios, world traits, recipes, encounters, institutions, beliefs, abilities, research and UI extensions. Export ordinary mod packages with namespaced definitions, dependencies, schemas, assets and localisation. The editor is a front end to the public package format, not a second engine with privileged hidden records.

Authoring validation checks references, graph cycles, resource reachability, bounded collections, required capabilities, permissions, localisation keys and asset attribution metadata. A preview uses an isolated scenario session with an explicit seed. It cannot mutate the player's active campaign or publish anything without a separate action.

Import treats a package as untrusted content subject to the normal admission and sandbox rules. Authoring UI validation improves feedback but never replaces authoritative package admission.

## N15-09 — Long campaigns and recovery

Maintain usable saves as history, population and infrastructure grow. Bound transient memory and query pages without deleting durable family links, ownership, active obligations or unresolved incidents. Archive descriptive history only through an explicit policy with inspectable retained summaries.

Autosaves are transactional and rotate under the configured policy. A failed save leaves the previous valid save available. Recovery names the failure, affected package or record, and available backups. It never reports successful load after dropping unsupported authoritative state.

Servers continue simulation according to saved settings while clients disconnect. Reconnecting clients rebuild views from authority and acknowledged requests. Separate colonies preserve boundaries even when players share transit and institutions by agreement.

## N15-10 — Qualification and v1.0 handoff

Qualification combines gameplay, data, UI, accessibility, native/WASM mod equivalence, save compatibility, multiplayer, performance and long-running stability. The release dossier contains exact source, assets, package versions and reproducible commands.

v0.15 does not automatically publish v1.0. Existing legal review, release-channel selection, distribution and stable compatibility commitments remain separate v1.0 gates. A completed documentation packet does not satisfy them.
