//! Base game v0.9 Factions & Conflict system (`Phase::Factions`).

pub mod combat;
pub mod diplomacy;
pub mod io;

use io::FactionsWorldState;
use noumena_mod_sdk::{
    Chunk, ComponentId, EntityId, Host, HostResult, PlanHost, Query,
    abi::{Command, MAX_RECORDS, Records},
    guest::EventQuery,
    schema::{DefinitionKey, factions::FactionCommand},
};

#[derive(Clone, Copy, Debug)]
struct FactionsCatalog {
    state_comp: ComponentId,
    command_topic: u32,
}

impl FactionsCatalog {
    fn discover(host: &dyn PlanHost) -> HostResult<Option<Self>> {
        let defs = host.definitions(&[
            DefinitionKey::Name("noumena.base:factions_state".into()),
            DefinitionKey::Name("noumena.base:faction_command".into()),
        ])?;
        let Some(state_comp) = defs[0].as_ref().map(|d| ComponentId(d.id)) else {
            return Ok(None);
        };
        Ok(Some(Self {
            state_comp,
            command_topic: defs[1].as_ref().map_or(0, |d| d.id),
        }))
    }
}

pub fn plan_factions(_host: &dyn PlanHost) -> HostResult<Vec<Chunk>> {
    Ok(Vec::new())
}

pub fn run_factions(host: &mut dyn Host) -> HostResult<()> {
    let Some(cat) = FactionsCatalog::discover(host)? else {
        return Ok(());
    };
    let tick = host.context()?.tick;
    let cmds = read_commands(host, cat, tick)?;
    let (existing, mut state) = load_state(host, cat)?;
    if existing.is_none() && cmds.is_empty() {
        return Ok(());
    }
    state.seed_defaults();
    let mut dirty = existing.is_none() || !cmds.is_empty();
    for cmd in cmds {
        match cmd {
            FactionCommand::RegisterFaction {
                faction_id,
                kind,
                name,
            } => {
                diplomacy::register_faction(&mut state, faction_id, kind, name);
            }
            FactionCommand::DeclareStance {
                from_faction,
                to_faction,
                stance,
            } => {
                diplomacy::declare_stance(&mut state, from_faction, to_faction, stance, tick);
            }
            FactionCommand::ProposeTrade {
                from_faction,
                to_faction,
                offer_item,
                offer_qty,
                want_item,
                want_qty,
            } => {
                diplomacy::propose_trade(
                    &mut state,
                    from_faction,
                    to_faction,
                    offer_item,
                    offer_qty,
                    want_item,
                    want_qty,
                    tick,
                );
            }
            FactionCommand::AcceptTrade {
                actor_faction,
                offer_id,
            } => {
                let _ = diplomacy::settle_trade(&mut state, actor_faction, offer_id, true, tick);
            }
            FactionCommand::RejectTrade {
                actor_faction,
                offer_id,
            } => {
                let _ = diplomacy::settle_trade(&mut state, actor_faction, offer_id, false, tick);
            }
            FactionCommand::DispatchRaid {
                raider_faction,
                target_faction,
                attackers,
                origin,
            } => {
                combat::dispatch_raid(
                    &mut state,
                    raider_faction,
                    target_faction,
                    attackers,
                    origin,
                    tick,
                );
            }
            FactionCommand::RallyDefenders { target, .. }
            | FactionCommand::OrderAttack { target, .. } => {
                state.rally_point = Some([target.x, target.y, target.z]);
            }
        }
    }
    if tick.is_multiple_of(60) {
        diplomacy::tick_ai_factions(&mut state, tick);
        dirty = true;
    }
    let seed = host.random(0, tick)?;
    if combat::step_combat(&mut state, seed, tick) {
        dirty = true;
    }
    if dirty {
        save_state(host, cat, existing, &state)?;
    }
    Ok(())
}

fn load_state(
    host: &dyn Host,
    cat: FactionsCatalog,
) -> HostResult<(Option<EntityId>, FactionsWorldState)> {
    let batch = host.query(Query {
        component: cat.state_comp,
        after: EntityId::START,
        limit: 1,
        due: None,
        bounds: None,
    })?;
    let records = Records::decode(&batch.bytes)?;
    if let Some(rec) = records.iter().next() {
        return Ok((
            Some(rec.entity),
            postcard::from_bytes(rec.payload).unwrap_or_default(),
        ));
    }
    Ok((None, FactionsWorldState::default()))
}

fn save_state(
    host: &mut dyn Host,
    cat: FactionsCatalog,
    existing: Option<EntityId>,
    state: &FactionsWorldState,
) -> HostResult<()> {
    let payload = postcard::to_stdvec(state).unwrap_or_default();
    let cmd = match existing {
        Some(entity) => Command::Put {
            entity,
            component: cat.state_comp,
            payload: &payload,
        },
        None => Command::Spawn {
            component: cat.state_comp,
            payload: &payload,
        },
    };
    host.submit(&[cmd])?;
    Ok(())
}

fn read_commands(
    host: &dyn Host,
    cat: FactionsCatalog,
    tick: u64,
) -> HostResult<Vec<FactionCommand>> {
    let Some(prev) = tick.checked_sub(1) else {
        return Ok(Vec::new());
    };
    let (mut after, mut out) = (0u32, Vec::new());
    while let Ok(events) = host.events(EventQuery {
        tick: prev,
        topic: Some(cat.command_topic),
        after,
        limit: MAX_RECORDS as u32,
    }) {
        let n = events.len();
        for ev in events {
            after = ev.sequence;
            if let Ok(cmd) = FactionCommand::decode(&ev.payload) {
                out.push(cmd);
            }
        }
        if n < MAX_RECORDS {
            break;
        }
    }
    Ok(out)
}
