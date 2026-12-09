//! Base game v0.5 concurrent event engine and Noumena Event Director ("The Weaver").

mod chains;
mod director;
mod io;

use chains::step_emergent_chains;
use director::{apply_colony_effects, step_director};
use io::{commit_changes, drain_commands, has_any_pawn, load_director, load_events};
use noumena_mod_sdk::{
    Chunk, ComponentId, EntityId, Host, HostResult, PlanHost,
    schema::{ActiveEventRecord, DefinitionKey, EventCommand},
};

pub const MAX_CONCURRENT_EVENTS: usize = 512;

#[derive(Clone, Copy, Debug)]
pub struct EventsCatalog {
    pub active_event: ComponentId,
    pub director: ComponentId,
    pub pawn: ComponentId,
    pub event_command_topic: u32,
}

impl EventsCatalog {
    pub fn discover(host: &dyn PlanHost) -> HostResult<Option<Self>> {
        let keys = [
            DefinitionKey::Name("noumena.base:active_event".into()),
            DefinitionKey::Name("noumena.base:event_director".into()),
            DefinitionKey::Name("noumena.base:pawn".into()),
            DefinitionKey::Name("noumena.base:event_command".into()),
        ];
        let defs = host.definitions(&keys)?;
        let Some(active_event) = defs[0].as_ref().map(|d| ComponentId(d.id)) else {
            return Ok(None);
        };
        Ok(Some(Self {
            active_event,
            director: ComponentId(defs[1].as_ref().map_or(0, |d| d.id)),
            pawn: ComponentId(defs[2].as_ref().map_or(0, |d| d.id)),
            event_command_topic: defs[3].as_ref().map_or(0, |d| d.id),
        }))
    }
}

/// Zero-overhead footprint plan: events mutate components without requiring terrain locks.
pub fn plan_events(_host: &dyn PlanHost) -> HostResult<Vec<Chunk>> {
    Ok(Vec::new())
}

pub fn run_events(host: &mut dyn Host) -> HostResult<()> {
    let Some(cat) = EventsCatalog::discover(host)? else {
        return Ok(());
    };
    let ctx = host.context()?;
    let tick = ctx.tick;
    let commands = drain_commands(host, cat.event_command_topic, tick)?;

    // Fast path: unless commands arrived, step active events and chains on an 8-tick cadence.
    if commands.is_empty() && !tick.is_multiple_of(8) {
        return Ok(());
    }
    let mut events = load_events(host, cat.active_event)?;
    if events.is_empty()
        && commands.is_empty()
        && (!tick.is_multiple_of(32) || !has_any_pawn(host, cat.pawn)?)
    {
        return Ok(());
    }

    let (dir_id, orig_dir) = load_director(host, cat.director)?;
    let mut dir = orig_dir;
    let mut spawns: Vec<ActiveEventRecord> = Vec::new();
    let mut despawns: Vec<EntityId> = Vec::new();
    let mut updated: Vec<(EntityId, ActiveEventRecord)> = Vec::new();

    for cmd in commands {
        match cmd {
            EventCommand::TriggerEvent {
                kind,
                cause,
                center,
                radius,
                intensity,
                duration,
                custom_tag,
            } => {
                if events.len() + spawns.len() < MAX_CONCURRENT_EVENTS {
                    spawns.push(ActiveEventRecord {
                        kind,
                        cause,
                        center,
                        radius: radius.max(1),
                        intensity: intensity.max(1),
                        remaining_ticks: duration.max(1),
                        custom_tag,
                        started_tick: tick,
                    });
                    dir.total_triggered = dir.total_triggered.saturating_add(1);
                }
            }
            EventCommand::CancelEvent { entity } => {
                if let Some(pos) = events.iter().position(|(id, _)| id.get() == entity) {
                    let (id, _) = events.remove(pos);
                    despawns.push(id);
                }
            }
            EventCommand::UiAction { .. } => {
                dir.ui_actions_handled = dir.ui_actions_handled.saturating_add(1);
                dir.tension = dir.tension.saturating_sub(40);
            }
        }
    }

    // Staggered 32-tick bucket decay on the 8-tick cadence keeps 200+ events to ~12 writes/step.
    if tick.is_multiple_of(8) {
        let bucket = (tick >> 3) & 3;
        for (id, ev) in &mut events {
            if (id.get() & 3) != bucket {
                continue;
            }
            ev.remaining_ticks = ev.remaining_ticks.saturating_sub(32);
            if ev.remaining_ticks == 0 {
                despawns.push(*id);
            } else {
                updated.push((*id, *ev));
            }
        }
        if !despawns.is_empty() {
            events.retain(|(id, _)| !despawns.contains(id));
        }
    }

    if tick.is_multiple_of(8) && !events.is_empty() {
        step_emergent_chains(
            tick,
            ctx.seed,
            &mut events,
            &mut spawns,
            &mut despawns,
            &mut updated,
            &mut dir,
        );
    }
    if tick.is_multiple_of(16) && !events.is_empty() {
        apply_colony_effects(host, &cat, &events)?;
    }
    if tick.is_multiple_of(32) {
        let extent = host.world()?.extent;
        step_director(tick, ctx.seed, extent, &events, &mut spawns, &mut dir);
    }

    commit_changes(
        host, &cat, dir_id, &orig_dir, &dir, &updated, &spawns, &despawns,
    )
}
