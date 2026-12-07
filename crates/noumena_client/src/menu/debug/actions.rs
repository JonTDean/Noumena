//! Click handlers for Debug menu tools, overlays, render toggles, and server debug commands.

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use noumena_server::ClientMessage;
use noumena_world::WorldConfig;

use super::DebugState;
use crate::LocalServerHandle;
use crate::camera::CameraState;
use crate::menu::settings::ClientSettings;
use crate::menu::{MenuState, Page, Pending};

#[derive(Component, Clone, Copy)]
pub enum DebugAction {
    ToggleMaster,
    ToggleChunkGrid,
    ToggleTileInspector,
    ToggleRenderBounds,
    TogglePerfHud,
    ToggleHillshade,
    FadeDown,
    FadeUp,
    ToggleTerrain,
    ToggleWater,
    TogglePlants,
    ToggleAnimals,
    ToggleModDraws,
    StepTicks(u64),
    ToggleCursorBreach,
    BreachCenter,
    FocusHabitat,
    ResetZoom,
    JumpLevel(i32),
    ReloadMods,
    RefreshView,
    QuickSeed(u64),
}

pub(crate) fn activate_debug(
    event: On<Activate>,
    actions: Query<&DebugAction>,
    mut settings: ResMut<ClientSettings>,
    mut debug: ResMut<DebugState>,
    mut menu: ResMut<MenuState>,
    camera: Option<Res<CameraState>>,
    server: Res<LocalServerHandle>,
) {
    let Ok(&action) = actions.get(event.entity) else {
        return;
    };
    match action {
        DebugAction::ToggleMaster => {
            settings.debug_enabled = !settings.debug_enabled;
            if !settings.debug_enabled {
                debug.cursor_breach_armed = false;
            }
            settings.persist();
        }
        DebugAction::ToggleChunkGrid => debug.show_chunk_grid = !debug.show_chunk_grid,
        DebugAction::ToggleTileInspector => debug.show_tile_inspector = !debug.show_tile_inspector,
        DebugAction::ToggleRenderBounds => debug.show_render_bounds = !debug.show_render_bounds,
        DebugAction::TogglePerfHud => debug.show_perf_hud = !debug.show_perf_hud,
        DebugAction::ToggleHillshade => debug.enable_hillshade = !debug.enable_hillshade,
        DebugAction::FadeDown => debug.fade_levels = (debug.fade_levels - 1).clamp(0, 4),
        DebugAction::FadeUp => debug.fade_levels = (debug.fade_levels + 1).clamp(0, 4),
        DebugAction::ToggleTerrain => debug.show_terrain = !debug.show_terrain,
        DebugAction::ToggleWater => debug.show_water = !debug.show_water,
        DebugAction::TogglePlants => debug.show_plants = !debug.show_plants,
        DebugAction::ToggleAnimals => debug.show_animals = !debug.show_animals,
        DebugAction::ToggleModDraws => debug.show_mod_draws = !debug.show_mod_draws,
        DebugAction::ToggleCursorBreach => {
            debug.cursor_breach_armed = !debug.cursor_breach_armed;
            if debug.cursor_breach_armed {
                menu.notice =
                    "Cursor breach armed: close menu and click or press B to dig a 3x3 shaft."
                        .into();
            }
        }
        DebugAction::StepTicks(count) => {
            if server.send(ClientMessage::StepTicks(count)).is_ok() {
                menu.notice = format!("Requested +{count} simulation tick(s).");
            }
        }
        DebugAction::BreachCenter => {
            if let Some(cam) = camera {
                let pos = cam.center_tile();
                if server.send(ClientMessage::DebugBreach(pos)).is_ok() {
                    menu.notice =
                        format!("Breached 3x3 shaft at ({}, {}, {}).", pos.x, pos.y, pos.z);
                }
            }
        }
        DebugAction::FocusHabitat => {
            debug.pending_focus_habitat = true;
            menu.notice = "Focused camera on world anchor.".into();
        }
        DebugAction::ResetZoom => {
            debug.pending_zoom_reset = true;
            menu.notice = "Camera zoom reset to 1.0x.".into();
        }
        DebugAction::JumpLevel(delta) => {
            debug.pending_level_delta = debug.pending_level_delta.saturating_add(delta);
        }
        DebugAction::ReloadMods => {
            debug.pending_mod_reload = true;
        }
        DebugAction::RefreshView => {
            if server.send(ClientMessage::RefreshView).is_ok() {
                menu.notice = "Requested fresh server view baseline.".into();
            }
        }
        DebugAction::QuickSeed(seed) => {
            if server
                .send(ClientMessage::NewWorld {
                    seed,
                    config: WorldConfig::default(),
                })
                .is_ok()
            {
                menu.pending = Some(Pending::New(seed));
                menu.page = Page::Main;
                menu.notice = format!("Generating world seed {seed}...");
            }
        }
    }
}

pub(crate) fn apply_mod_reload(world: &mut World) {
    let should_reload = world
        .get_resource_mut::<DebugState>()
        .is_some_and(|mut d| std::mem::take(&mut d.pending_mod_reload));
    if !should_reload {
        return;
    }
    let notice = match crate::render::life::presentation::request_mod_reload(world) {
        Ok(()) => "Mod hot reload requested.".into(),
        Err(err) => err,
    };
    if let Some(mut menu) = world.get_resource_mut::<MenuState>() {
        menu.notice = notice;
    }
}
