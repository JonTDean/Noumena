//! Live text readout updates for the Mods page and Debug suite.

use bevy::prelude::*;

use crate::menu::debug::DebugState;
use crate::menu::settings::ClientSettings;
use crate::render::life::LifeBatch;
use crate::render::life::presentation::ClientMods;
use crate::render::slices::SliceStore;
use crate::{ClientModStatus, LatestServerStatus};

#[derive(Component, Clone, Copy)]
pub(crate) enum DebugReadout {
    ModsSummary,
    Master,
    ChunkGrid,
    TileInspector,
    RenderBounds,
    PerfHud,
    Hillshade,
    FadeLevels,
    Terrain,
    Water,
    Plants,
    Animals,
    ModDraws,
    CursorBreach,
    SimTelemetry,
    ProtocolLog,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_debug_readouts(
    settings: Res<ClientSettings>,
    debug: Res<DebugState>,
    latest: Res<LatestServerStatus>,
    mods: Res<ClientMods>,
    mod_status: Res<ClientModStatus>,
    slices: Option<Res<SliceStore>>,
    batches: Query<&LifeBatch>,
    mut readouts: Query<(&DebugReadout, &mut Text)>,
) {
    let on = |b: bool| if b { "On" } else { "Off" };
    let slice_count = slices.map_or(0, |s| s.slice_count());
    let life_batches = batches.iter().count();
    for (kind, mut text) in &mut readouts {
        let next = match kind {
            DebugReadout::ModsSummary => mods_summary(&mods, &mod_status),
            DebugReadout::Master => format!("Debug Mode: {}", on(settings.debug_enabled)),
            DebugReadout::ChunkGrid => format!("Chunk Grid: {}", on(debug.show_chunk_grid)),
            DebugReadout::TileInspector => {
                format!("Tile Inspect: {}", on(debug.show_tile_inspector))
            }
            DebugReadout::RenderBounds => format!("Bounds: {}", on(debug.show_render_bounds)),
            DebugReadout::PerfHud => format!("Perf HUD: {}", on(debug.show_perf_hud)),
            DebugReadout::Hillshade => format!("Hillshade: {}", on(debug.enable_hillshade)),
            DebugReadout::FadeLevels => format!("Fade: {}", debug.fade_levels),
            DebugReadout::Terrain => format!("Terrain: {}", on(debug.show_terrain)),
            DebugReadout::Water => format!("Water: {}", on(debug.show_water)),
            DebugReadout::Plants => format!("Plants: {}", on(debug.show_plants)),
            DebugReadout::Animals => format!("Animals: {}", on(debug.show_animals)),
            DebugReadout::ModDraws => format!("Mod Draws: {}", on(debug.show_mod_draws)),
            DebugReadout::CursorBreach => {
                format!("Cursor Breach: {}", on(debug.cursor_breach_armed))
            }
            DebugReadout::SimTelemetry => {
                let hash = latest.0.map_or(0, |s| s.state_hash);
                let tick = latest.0.map_or(0, |s| s.tick);
                format!(
                    "{:.0} FPS ({:.1}ms) | tick {tick} | hash {hash:016x} | {slice_count} slices | {life_batches} life",
                    debug.fps, debug.frame_ms
                )
            }
            DebugReadout::ProtocolLog => debug.recent_logs(6),
        };
        if text.0 != next {
            text.0 = next;
        }
    }
}

fn mods_summary(mods: &ClientMods, status: &ClientModStatus) -> String {
    let mut lines = Vec::new();
    if let Some(pres) = mods.current() {
        let id = pres.packages.content_identity();
        lines.push(format!("Content hash: {id:032x}"));
        lines.push(format!("Materials loaded: {}", pres.materials.len()));
    } else {
        lines.push("No active presentation catalog.".into());
    }
    if !status.0.is_empty() {
        lines.push(format!("Status: {}", status.0));
    }
    lines.join("\n")
}
