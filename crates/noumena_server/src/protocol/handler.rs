//! Client commands are applied before the next simulation tick.

use std::sync::mpsc::Sender;

use bevy_ecs::prelude::*;
use noumena_sim::SimSpeed;
use noumena_world::{MaterialRegistry, WorldGen};

use super::{ClientMessage, ServerMessage, Stream};
use crate::persistence::{breach, debug_commands_allowed, load, new_world, save_world};

pub(super) fn handle(world: &mut World, tx: &Sender<ServerMessage>, message: ClientMessage) {
    match message {
        ClientMessage::ViewRegion { min, max } => {
            world.resource_scope(|world, mut stream: Mut<Stream>| {
                stream.set_view(world, min, max);
            });
        }
        ClientMessage::RefreshView => refresh_view_baseline(world, tx),
        ClientMessage::SetSpeed(speed) => {
            if noumena_sim::simulation_error(world).is_none() {
                world.insert_resource::<SimSpeed>(speed);
            }
        }
        ClientMessage::Save(path) => {
            let view = crate::camera_tile(world);
            let _ = tx.send(ServerMessage::SaveResult(save_world(world, &path, view)));
        }
        ClientMessage::Load(path) => {
            let result = load(world, &path, |loaded, total| {
                let _ = tx.send(ServerMessage::LoadProgress { loaded, total });
            });
            if let Ok((_, loaded, total)) = result {
                announce_world(world, tx);
                let _ = tx.send(ServerMessage::LoadProgress { loaded, total });
            }
            let _ = tx.send(ServerMessage::LoadResult(result.map(|_| ())));
        }
        ClientMessage::NewWorld { seed, config } => match new_world(world, seed, config) {
            Ok(()) => announce_world(world, tx),
            Err(error) => {
                let _ = tx.send(ServerMessage::CommandRejected(error));
            }
        },
        ClientMessage::Embark {
            seed,
            config,
            site,
            avatar_mode,
            founders,
        } => match super::colony::embark_world(world, seed, config, site, avatar_mode, founders) {
            Ok(()) => {
                let _ = noumena_sim::run_tick(world);
                announce_world(world, tx);
                if let Some(snap) = super::colony::project_colony(world) {
                    let _ = tx.send(ServerMessage::ColonySnapshot(snap));
                }
                world.resource_mut::<Stream>().reset_status = true;
            }
            Err(error) => {
                let _ = tx.send(ServerMessage::CommandRejected(error));
            }
        },
        ClientMessage::PlayerCommand(payload) => {
            if let Err(error) = super::colony::inject_player_command(world, payload) {
                let _ = tx.send(ServerMessage::CommandRejected(error));
            } else {
                world.resource_mut::<Stream>().reset_status = true;
            }
        }
        ClientMessage::EventCommand(payload) => {
            if let Err(error) = super::colony::inject_event_command(world, payload) {
                let _ = tx.send(ServerMessage::CommandRejected(error));
            } else {
                world.resource_mut::<Stream>().reset_status = true;
            }
        }
        ClientMessage::WorldCommand(payload) => {
            if let Err(error) = super::colony::inject_world_command(world, payload) {
                let _ = tx.send(ServerMessage::CommandRejected(error));
            } else {
                world.resource_mut::<Stream>().reset_status = true;
            }
        }
        ClientMessage::SettlementCommand(payload) => {
            if let Err(error) = super::colony::inject_settlement_command(world, payload) {
                let _ = tx.send(ServerMessage::CommandRejected(error));
            } else {
                world.resource_mut::<Stream>().reset_status = true;
            }
        }
        ClientMessage::FactionCommand(payload) => {
            if let Err(error) = super::colony::inject_faction_command(world, payload) {
                let _ = tx.send(ServerMessage::CommandRejected(error));
            } else {
                world.resource_mut::<Stream>().reset_status = true;
            }
        }
        ClientMessage::ReloadMods {
            request,
            expected_content,
            refresh_view,
        } => {
            let result = crate::reload_packages(world, Some(expected_content));
            let accepted = result.is_ok();
            let baseline_follows = accepted && refresh_view;
            let _ = tx.send(ServerMessage::ReloadResult {
                request,
                result,
                baseline_follows,
            });
            if accepted {
                world.resource_mut::<Stream>().reset_status = true;
                if baseline_follows {
                    refresh_view_baseline(world, tx);
                }
            }
        }
        ClientMessage::DebugBreach(pos) => match breach(world, pos) {
            Ok(()) => world.resource_mut::<Stream>().reset_status = true,
            Err(error) if !world.contains_resource::<noumena_sim::WorldReadError>() => {
                let _ = tx.send(ServerMessage::CommandRejected(error));
            }
            Err(_) => {}
        },
        ClientMessage::StepTicks(count) => match step_ticks(world, count) {
            Ok(()) => world.resource_mut::<Stream>().reset_status = true,
            Err(error) => {
                let _ = tx.send(ServerMessage::CommandRejected(error));
            }
        },
    }
}

fn step_ticks(world: &mut World, count: u64) -> Result<(), String> {
    if !debug_commands_allowed(world) {
        return Err("debug stepping requires local debug access or the dev feature".into());
    }
    if !(1..=100).contains(&count) {
        return Err("step count must be in 1..=100".into());
    }
    if *world.resource::<SimSpeed>() != SimSpeed::Paused {
        return Err("pause the simulation before stepping ticks".into());
    }
    if noumena_sim::simulation_error(world).is_some() {
        return Err("cannot step ticks while simulation is halted".into());
    }
    for _ in 0..count {
        if !noumena_sim::run_tick(world) {
            break;
        }
    }
    Ok(())
}

fn refresh_view_baseline(world: &mut World, tx: &Sender<ServerMessage>) {
    super::reset_stream(world);
    announce_world(world, tx);
}

pub(super) fn announce_world(world: &World, tx: &Sender<ServerMessage>) {
    let view = world.resource::<crate::persistence::CameraAnchor>().0;
    let world_gen = world.resource::<WorldGen>();
    let _ = tx.send(ServerMessage::WorldReset {
        content: super::life::catalog::packages(world).content_identity(),
        seed: world_gen.seed,
        config: world_gen.config.clone(),
        materials: world.resource::<MaterialRegistry>().ids(),
        view,
    });
}
