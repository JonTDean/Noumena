# v0.14 — Industry & World Networks

Status: **planned**, 2026-12-09. This dossier specifies future gameplay; documentation creation does not implement or qualify it.

## Intended experience

A settlement becomes a participant in a wider world. Its foundry needs distant ore; the ore district needs food; an agreement keeps the railway open; an injured driver needs a replacement; a canal flood makes a route unreliable. The player can understand this chain, intervene directly as an avatar, or alter colony policies and infrastructure.

The milestone succeeds when this is one connected simulation rather than separate factory, transport, and diplomacy minigames. Every shipment has identifiable goods, every battle involves real actors, and every foreign settlement consumes and produces resources under explicit rules.

## Read in this order

1. [Shared expansion guide](../expansion/README.md) and [principles](../expansion/principles.md).
2. [Gameplay specification](specification.md): required behaviours and scope.
3. [Architecture](architecture.md), [interfaces](interfaces.md), and [lifecycles](lifecycles.md).
4. [Interactions](interactions.md), [player workflows](workflows.md), and [UI](ui.md).
5. [Content catalog](content.md), [compatibility](compatibility.md), and [validation](validation.md).
6. [Delivery stages](delivery.md) and [future workplan](../plans/2026-12-09-v0.14.md).

## Entry contract

- v0.11 supplies canonical entity identity, item custody, command transactions, calendar, real combat actors, and identity-preserving travel.
- v0.12 supplies deposits, food chains, buildings, terrain-aware water, utility foundations, health, and navigation conditions.
- v0.13 supplies institutions, permissions, individual skills, advanced clinical/manual fabrication chains, and bounded supernatural capabilities.
- All prerequisites need source-specific acceptance evidence. A version label alone is insufficient.

## Internal playable stages

| Stage | Player result | Depends on |
|---|---|---|
| A | Supply and power a functioning industrial workshop | v0.11 accounting; v0.12 buildings |
| B | Automate material handling and repeated construction | A |
| C | Move passengers and freight by land and water | water/navigation foundations; A |
| D | Operate cross-world supply contracts and diplomacy | C; gate custody; institutions |
| E | Explore, fight, contain anomalies, and recover networks | D; v0.13 health/abilities |
| F | Sustain the integrated network across save, reconnect, and background simulation | A–E |

## Boundaries

Space, orbital settlements, spacecraft, orbital mechanics, and interplanetary rockets are deferred. Gates remain Noumena's route between worlds. Boat transport is included; full ocean wave dynamics are not. There is no requirement for a real-money economy, cloud AI, or physical electronic circuit simulation.

## Done means

The `N14-NETWORK` acceptance campaign transports identified cargo through rail, boat, and gate legs, produces useful final goods, survives disruption, fulfils an agreement, and offers both diplomatic and armed resolutions. Client-visible reasons, mod extension, save continuation, ownership, and performance are part of completion.

All numerical tuning defaults in this dossier are proposed authored defaults, not measured balance or previous implementation evidence.
