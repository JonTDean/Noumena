//! Debug overlay state, live frame telemetry, and protocol message ring buffer.

pub mod actions;
pub mod overlay;

use std::collections::VecDeque;

use bevy::prelude::*;
use noumena_server::ServerMessage;
use noumena_world::{ChunkCoord, Shape};

use crate::ServerMessages;

const MAX_FRAME_SAMPLES: usize = 60;
const MAX_PROTOCOL_LOG: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InspectedTile {
    pub pos: IVec3,
    pub chunk: ChunkCoord,
    pub material: String,
    pub shape: Shape,
    pub water_depth: u8,
}

#[derive(Resource, Clone, Debug)]
pub struct DebugState {
    pub show_chunk_grid: bool,
    pub show_tile_inspector: bool,
    pub show_render_bounds: bool,
    pub show_perf_hud: bool,
    pub enable_hillshade: bool,
    pub fade_levels: i32,
    pub show_terrain: bool,
    pub show_water: bool,
    pub show_plants: bool,
    pub show_animals: bool,
    pub show_mod_draws: bool,
    pub cursor_breach_armed: bool,
    pub pending_mod_reload: bool,
    pub pending_jump: Option<IVec3>,
    pub pending_level_delta: i32,
    pub pending_zoom_reset: bool,
    pub pending_focus_habitat: bool,
    pub fps: f32,
    pub frame_ms: f32,
    frame_samples: VecDeque<f32>,
    pub protocol_log: VecDeque<String>,
    pub hovered_tile: Option<InspectedTile>,
}

impl Default for DebugState {
    fn default() -> Self {
        Self {
            show_chunk_grid: false,
            show_tile_inspector: false,
            show_render_bounds: false,
            show_perf_hud: false,
            enable_hillshade: true,
            fade_levels: crate::render::fade::FADE_LEVELS,
            show_terrain: true,
            show_water: true,
            show_plants: true,
            show_animals: true,
            show_mod_draws: true,
            cursor_breach_armed: false,
            pending_mod_reload: false,
            pending_jump: None,
            pending_level_delta: 0,
            pending_zoom_reset: false,
            pending_focus_habitat: false,
            fps: 0.0,
            frame_ms: 0.0,
            frame_samples: VecDeque::with_capacity(MAX_FRAME_SAMPLES),
            protocol_log: VecDeque::with_capacity(MAX_PROTOCOL_LOG),
            hovered_tile: None,
        }
    }
}

impl DebugState {
    pub fn record_frame(&mut self, dt_secs: f32) {
        if dt_secs <= 0.0 || !dt_secs.is_finite() {
            return;
        }
        if self.frame_samples.len() >= MAX_FRAME_SAMPLES {
            self.frame_samples.pop_front();
        }
        self.frame_samples.push_back(dt_secs);
        let avg = self.frame_samples.iter().sum::<f32>() / self.frame_samples.len() as f32;
        self.frame_ms = avg * 1000.0;
        self.fps = if avg > 0.0 { 1.0 / avg } else { 0.0 };
    }

    pub fn push_log(&mut self, entry: String) {
        if self.protocol_log.len() >= MAX_PROTOCOL_LOG {
            self.protocol_log.pop_front();
        }
        self.protocol_log.push_back(entry);
    }

    #[must_use]
    pub fn recent_logs(&self, max: usize) -> String {
        if self.protocol_log.is_empty() {
            return "No protocol messages recorded yet.".into();
        }
        self.protocol_log
            .iter()
            .rev()
            .take(max)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[must_use]
    pub fn format_inspector(
        &self,
        settings: &crate::menu::settings::ClientSettings,
        latest: &crate::LatestServerStatus,
    ) -> String {
        let mut parts = Vec::new();
        let show_tile =
            settings.show_cursor_inspector || (settings.debug_enabled && self.show_tile_inspector);
        if show_tile && let Some(tile) = &self.hovered_tile {
            let mut line = format!(
                "({}, {}, {}) chunk ({},{}) | {} ({:?})",
                tile.pos.x,
                tile.pos.y,
                tile.pos.z,
                tile.chunk.0.x,
                tile.chunk.0.y,
                tile.material,
                tile.shape
            );
            if tile.water_depth > 0 {
                line.push_str(&format!(" water={}", tile.water_depth));
            }
            parts.push(line);
        }
        if settings.debug_enabled && self.show_perf_hud {
            let hash = latest.0.map_or(0, |s| s.state_hash);
            parts.push(format!(
                "{:.0} FPS ({:.1}ms) | hash {hash:016x}",
                self.fps, self.frame_ms
            ));
        }
        if settings.debug_enabled && self.cursor_breach_armed {
            parts.push("BREACH ARMED (click or B)".into());
        }
        parts.join("  |  ")
    }
}

pub(crate) fn update_telemetry(
    time: Res<Time>,
    messages: Res<ServerMessages>,
    mut debug: ResMut<DebugState>,
) {
    debug.record_frame(time.delta_secs());
    for message in &messages.0 {
        let summary = match message {
            ServerMessage::Status(s) => format!(
                "Status tick={} speed={}x hash={:016x}",
                s.tick,
                s.speed.multiplier(),
                s.state_hash
            ),
            ServerMessage::WorldReset { seed, .. } => format!("WorldReset seed={seed}"),
            ServerMessage::ChunkSlice { coord, level, .. } => {
                format!("ChunkSlice ({},{}) z={level}", coord.0.x, coord.0.y)
            }
            ServerMessage::SliceDelta {
                coord,
                level,
                changes,
            } => format!(
                "SliceDelta ({},{}) z={level} n={}",
                coord.0.x,
                coord.0.y,
                changes.len()
            ),
            ServerMessage::EcologyPage(page) => {
                format!("EcologyPage z={} n={}", page.level, page.occupants.len())
            }
            ServerMessage::SaveResult(r) => format!("SaveResult {r:?}"),
            ServerMessage::LoadProgress { loaded, total } => {
                format!("LoadProgress {loaded}/{total}")
            }
            ServerMessage::LoadResult(r) => format!("LoadResult {r:?}"),
            ServerMessage::ReloadResult { result, .. } => format!("ReloadResult {result:?}"),
            ServerMessage::ColonySnapshot(s) => format!("Colony t={} p={}", s.tick, s.pawns.len()),
            ServerMessage::EventsSnapshot(e) => format!("Events t={} n={}", e.tick, e.events.len()),
            ServerMessage::WorldsSnapshot(w) => format!("Worlds t={} n={}", w.tick, w.worlds.len()),
            ServerMessage::SettlementSnapshot(s) => format!("Settlement t={}", s.tick),
            ServerMessage::FactionsSnapshot(f) => format!("Factions t={}", f.tick),
            ServerMessage::VisibleHash { tick, hash } => format!("VisHash t={tick} {hash:016x}"),
            ServerMessage::CommandRejected(reason) => format!("Rejected: {reason}"),
        };
        debug.push_log(summary);
    }
}
