//! Randomized biome vista sampler and gentle ambient camera drift for the Start Screen.

use bevy::prelude::*;
use noumena_world::{
    BORDER_CELLS, Biome, CELL_TILES, ContinentMap, WorldConfig, default_view_anchor,
};
use xxhash_rust::xxh3::xxh3_64;

use super::{AppPhase, TitleState};
use crate::camera::CameraState;
use crate::render::AcceptedWorld;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VistaKind {
    FrostboundTundra,
    GraniteRidge,
    CoastalHeadland,
    RiverValley,
    SunlitBasin,
    DeepTimberland,
    LivingMeadow,
}

impl VistaKind {
    pub const ALL: [Self; 7] = [
        Self::FrostboundTundra,
        Self::GraniteRidge,
        Self::CoastalHeadland,
        Self::RiverValley,
        Self::SunlitBasin,
        Self::DeepTimberland,
        Self::LivingMeadow,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::FrostboundTundra => "Frostbound Tundra",
            Self::GraniteRidge => "Granite Ridge",
            Self::CoastalHeadland => "Coastal Headland",
            Self::RiverValley => "River Valley",
            Self::SunlitBasin => "Sunlit Basin",
            Self::DeepTimberland => "Deep Timberland",
            Self::LivingMeadow => "Living Meadow",
        }
    }

    #[must_use]
    const fn matches(self, biome: Biome, river: bool) -> bool {
        match self {
            Self::FrostboundTundra => matches!(biome, Biome::Tundra),
            Self::GraniteRidge => matches!(biome, Biome::Mountain),
            Self::CoastalHeadland => matches!(biome, Biome::Beach),
            Self::RiverValley => river && !matches!(biome, Biome::Ocean),
            Self::SunlitBasin => matches!(biome, Biome::Desert),
            Self::DeepTimberland => matches!(biome, Biome::Forest),
            Self::LivingMeadow => matches!(biome, Biome::Grassland),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VistaInfo {
    pub kind: VistaKind,
    pub pos: IVec3,
    pub seed: u64,
    pub drift: Vec2,
}

#[must_use]
pub fn pick_random_vista(seed: u64, config: &WorldConfig, nonce: u64) -> VistaInfo {
    let continent = ContinentMap::generate(seed, config);
    let mix = hash_pair(seed, nonce);
    let start_kind = (mix as usize) % VistaKind::ALL.len();
    let margin = (BORDER_CELLS + 8)
        .min(continent.cells_x / 4)
        .min(continent.cells_y / 4);
    let x_lo = margin;
    let x_hi = continent.cells_x.saturating_sub(margin).max(x_lo + 1);
    let y_lo = margin;
    let y_hi = continent.cells_y.saturating_sub(margin).max(y_lo + 1);

    let mut chosen = None;
    for offset in 0..VistaKind::ALL.len() {
        let kind = VistaKind::ALL[(start_kind + offset) % VistaKind::ALL.len()];
        if let Some((cx, cy, elev)) = find_cell(&continent, x_lo..x_hi, y_lo..y_hi, kind, mix) {
            let x = (cx * CELL_TILES + CELL_TILES / 2) as i32;
            let y = (cy * CELL_TILES + CELL_TILES / 2) as i32;
            let z = (config.sea_level as i32 + i32::from(elev)).clamp(1, config.levels as i32 - 1);
            chosen = Some((kind, IVec3::new(x, y, z)));
            break;
        }
    }
    let (kind, pos) = chosen.unwrap_or_else(|| {
        let anchor = default_view_anchor(config);
        (VistaKind::LivingMeadow, anchor)
    });
    let angle = ((mix >> 16) as f32 % 360.0).to_radians();
    let drift = Vec2::new(angle.cos(), angle.sin()) * 1.8;
    VistaInfo {
        kind,
        pos,
        seed,
        drift,
    }
}

fn find_cell(
    map: &ContinentMap,
    xs: std::ops::Range<u32>,
    ys: std::ops::Range<u32>,
    kind: VistaKind,
    mix: u64,
) -> Option<(u32, u32, i16)> {
    let span_x = xs.end.saturating_sub(xs.start).max(1);
    let span_y = ys.end.saturating_sub(ys.start).max(1);
    let total = span_x * span_y;
    let stride = 37_u32.min(total).max(1);
    let start = (mix % u64::from(total)) as u32;
    let mut best = None;
    let samples = total.min(2048);
    for step in 0..samples {
        let idx = (start.wrapping_add(step.wrapping_mul(stride))) % total;
        let cx = xs.start + (idx % span_x);
        let cy = ys.start + (idx / span_x);
        let cell = (cy * map.cells_x + cx) as usize;
        if kind.matches(map.biome[cell], map.river[cell]) {
            best = Some((cx, cy, map.elevation[cell]));
            break;
        }
    }
    best
}

fn hash_pair(a: u64, b: u64) -> u64 {
    let mut buf = [0u8; 16];
    buf[..8].copy_from_slice(&a.to_le_bytes());
    buf[8..].copy_from_slice(&b.to_le_bytes());
    xxh3_64(&buf)
}

pub(crate) fn prepare_diorama_embark(
    title: &mut TitleState,
    charter: &mut super::charter::SessionCharter,
    accepted: Option<&AcceptedWorld>,
) -> (u64, noumena_server::ClientMessage) {
    let (seed, config) = accepted.and_then(|a| a.0.as_ref()).map_or_else(
        || {
            (
                crate::menu::actions::seed_from_text(&title.draft.word),
                title.draft.world_config(),
            )
        },
        |w| (w.seed, w.config.clone()),
    );
    let vista = title.active_vista;
    let vista_pos = vista.map_or_else(|| default_view_anchor(&config), |v| v.pos);
    charter.origin = super::charter::PlayOrigin::ColonyCharter;
    charter.focus = super::charter::CharterFocus::SettlersVanguard;
    charter.control_mode = super::charter::ControlMode::Avatar;
    charter.rebuild_roster(&title.draft.word);
    let mut site = super::charter::site::pick_embark_site(seed, &config, 0);
    site.pos = vista_pos;
    if let Some(v) = vista {
        site.kind = v.kind;
    }
    charter.embark_site = Some(site);
    charter.pending_embark = Some(vista_pos);
    let msg = super::charter::roster::build_embark_message(charter, seed, config);
    (seed, msg)
}

pub(crate) fn drive_diorama_camera(
    time: Res<Time>,
    accepted: Res<AcceptedWorld>,
    mut title: ResMut<TitleState>,
    mut camera: Option<ResMut<CameraState>>,
) {
    if title.phase != AppPhase::Title {
        return;
    }
    let Some(camera) = camera.as_deref_mut() else {
        return;
    };
    let Some(world) = &accepted.0 else {
        return;
    };
    let need_pick = title.vista_dirty
        || title
            .active_vista
            .is_none_or(|vista| vista.seed != world.seed);
    if need_pick {
        title.vista_dirty = false;
        let vista = pick_random_vista(world.seed, &world.config, title.vista_nonce);
        title.active_vista = Some(vista);
        camera.apply_diorama_view(vista.pos, 0.85);
        return;
    }
    if let Some(vista) = title.active_vista {
        camera.drift_diorama(vista.drift * time.delta_secs());
    }
}
