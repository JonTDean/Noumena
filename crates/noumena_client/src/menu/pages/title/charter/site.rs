//! Live ContinentMap Embark Site sampling and 128x128 RGBA topographic map rendering.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use noumena_world::{Biome, CELL_TILES, ContinentMap, WorldConfig};

use super::SessionCharter;
use crate::menu::actions::seed_from_text;
use crate::menu::pages::title::diorama::{VistaKind, pick_random_vista};
use crate::menu::pages::title::{TitleState, TitleView};
use crate::menu::settings::ClientSettings;

pub const PREVIEW_SIZE: u32 = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmbarkSite {
    pub pos: IVec3,
    pub kind: VistaKind,
    pub temperature: i8,
    pub moisture: u8,
    pub river: bool,
    pub elevation: i16,
}

#[derive(Resource, Default)]
pub(crate) struct ContinentPreview {
    pub handle: Option<Handle<Image>>,
}

#[derive(Component)]
pub(crate) struct ContinentPreviewImage;

#[must_use]
pub fn pick_embark_site(seed: u64, config: &WorldConfig, nonce: u64) -> EmbarkSite {
    let vista = pick_random_vista(seed, config, nonce);
    let map = ContinentMap::generate(seed, config);
    let cx = ((vista.pos.x.max(0) as u32) / CELL_TILES).min(map.cells_x.saturating_sub(1));
    let cy = ((vista.pos.y.max(0) as u32) / CELL_TILES).min(map.cells_y.saturating_sub(1));
    let idx = (cy * map.cells_x + cx) as usize;
    EmbarkSite {
        pos: vista.pos,
        kind: vista.kind,
        temperature: map.temperature[idx],
        moisture: map.moisture[idx],
        river: map.river[idx],
        elevation: map.elevation[idx],
    }
}

#[must_use]
pub fn render_continent_rgba(
    seed: u64,
    config: &WorldConfig,
    site: Option<EmbarkSite>,
    accent: [u8; 4],
) -> Vec<u8> {
    let map = ContinentMap::generate(seed, config);
    let size = PREVIEW_SIZE as usize;
    let mut pixels = vec![0u8; size * size * 4];
    for py in 0..size {
        let cy = (py * map.cells_y as usize / size).min(map.cells_y as usize - 1);
        for px in 0..size {
            let cx = (px * map.cells_x as usize / size).min(map.cells_x as usize - 1);
            let cell = cy * map.cells_x as usize + cx;
            let rgba = if map.river[cell] && !matches!(map.biome[cell], Biome::Ocean) {
                [52, 118, 148, 255]
            } else {
                biome_rgba(map.biome[cell], map.elevation[cell])
            };
            let out = (py * size + px) * 4;
            pixels[out..out + 4].copy_from_slice(&rgba);
        }
    }
    if let Some(site) = site {
        let mx = ((site.pos.x.max(0) as usize) * size / config.width.max(1) as usize).min(size - 1);
        let my = ((site.pos.y.max(0) as usize) * size / config.depth.max(1) as usize).min(size - 1);
        for d in -5_isize..=5 {
            for (x, y) in [
                (mx as isize + d, my as isize),
                (mx as isize, my as isize + d),
            ] {
                if (0..size as isize).contains(&x) && (0..size as isize).contains(&y) {
                    let out = (y as usize * size + x as usize) * 4;
                    pixels[out..out + 4].copy_from_slice(&accent);
                }
            }
        }
    }
    pixels
}

const fn biome_rgba(biome: Biome, elev: i16) -> [u8; 4] {
    match biome {
        Biome::Ocean => {
            if elev < -8 {
                [24, 52, 70, 255]
            } else {
                [36, 74, 96, 255]
            }
        }
        Biome::Beach => [204, 184, 138, 255],
        Biome::Grassland => [96, 128, 74, 255],
        Biome::Forest => [58, 90, 54, 255],
        Biome::Desert => [198, 162, 106, 255],
        Biome::Tundra => [196, 208, 218, 255],
        Biome::Mountain => [116, 110, 102, 255],
    }
}

pub(crate) fn sync_continent_preview(
    title: Res<TitleState>,
    settings: Res<ClientSettings>,
    mut charter: ResMut<SessionCharter>,
    mut preview: ResMut<ContinentPreview>,
    mut images: Option<ResMut<Assets<Image>>>,
    mut nodes: Query<&mut ImageNode, With<ContinentPreviewImage>>,
) {
    if title.view != TitleView::NewWorld || !charter.preview_dirty {
        return;
    }
    let cfg = title.draft.world_config();
    if charter.embark_site.is_none() {
        charter.refresh_embark_site(&title.draft.word, &cfg);
    }
    charter.preview_dirty = false;
    let Some(images) = images.as_deref_mut() else {
        return;
    };
    let acc = settings.palette().accent;
    let accent = [
        (acc[0] * 255.0) as u8,
        (acc[1] * 255.0) as u8,
        (acc[2] * 255.0) as u8,
        255,
    ];
    let seed = seed_from_text(&title.draft.word);
    let data = render_continent_rgba(seed, &cfg, charter.embark_site, accent);
    let img = Image::new(
        Extent3d {
            width: PREVIEW_SIZE,
            height: PREVIEW_SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    );
    let handle = if let Some(existing) = &preview.handle {
        if let Some(mut slot) = images.get_mut(existing) {
            *slot = img;
        }
        existing.clone()
    } else {
        let handle = images.add(img);
        preview.handle = Some(handle.clone());
        handle
    };
    for mut node in &mut nodes {
        node.image = handle.clone();
    }
}
