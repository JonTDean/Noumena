//! Unified picture-ready icon and world-sprite catalog for items, placeables, interactables, and actions.

mod meta;
mod raster;
pub(crate) mod world;

pub use meta::{ICON_TABLE, IconCategory, IconId, IconMeta};

use crate::render::character::shade::rgba_to_bevy_image;
use bevy::prelude::*;
use std::collections::HashMap;
use std::path::Path;

pub const ICON_PX: u32 = 32;
const ATLAS_COLS: u32 = 8;
const ATLAS_ROWS: u32 = 8;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconSlot(pub IconId);

#[derive(Resource)]
pub struct IconCatalog {
    pub atlas: Handle<Image>,
    images: HashMap<IconId, Handle<Image>>,
    uvs: HashMap<IconId, [f32; 4]>,
}

impl IconCatalog {
    pub fn build(images: &mut Assets<Image>, assets: Option<&AssetServer>) -> Self {
        let atlas_w = (ATLAS_COLS * ICON_PX) as usize;
        let atlas_h = (ATLAS_ROWS * ICON_PX) as usize;
        let mut atlas_px = vec![0u8; atlas_w * atlas_h * 4];
        let mut map = HashMap::with_capacity(ICON_TABLE.len());
        let mut uvs = HashMap::with_capacity(ICON_TABLE.len());
        for (slot, &meta) in ICON_TABLE.iter().enumerate() {
            let rgba = raster::render_icon(meta.id);
            let col = slot as u32 % ATLAS_COLS;
            let row = slot as u32 / ATLAS_COLS;
            let gx = (col * ICON_PX) as usize;
            let gy = (row * ICON_PX) as usize;
            for py in 0..ICON_PX as usize {
                let src = py * ICON_PX as usize * 4;
                let dst = ((gy + py) * atlas_w + gx) * 4;
                atlas_px[dst..dst + ICON_PX as usize * 4]
                    .copy_from_slice(&rgba[src..src + ICON_PX as usize * 4]);
            }
            uvs.insert(
                meta.id,
                [
                    col as f32 / ATLAS_COLS as f32,
                    row as f32 / ATLAS_ROWS as f32,
                    (col + 1) as f32 / ATLAS_COLS as f32,
                    (row + 1) as f32 / ATLAS_ROWS as f32,
                ],
            );
            let handle = if let Some(server) = assets
                && Path::new("assets").join(meta.asset_path).is_file()
            {
                server.load(meta.asset_path)
            } else {
                images.add(rgba_to_bevy_image(ICON_PX, rgba))
            };
            map.insert(meta.id, handle);
        }
        let atlas = images.add(rgba_to_bevy_image(ATLAS_COLS * ICON_PX, atlas_px));
        Self {
            atlas,
            images: map,
            uvs,
        }
    }

    #[must_use]
    pub fn image_for(&self, id: IconId) -> Handle<Image> {
        self.images[&id].clone()
    }

    #[must_use]
    pub fn uv_for(&self, id: IconId) -> [f32; 4] {
        self.uvs[&id]
    }

    pub fn register_override(&mut self, id: IconId, handle: Handle<Image>) {
        self.images.insert(id, handle);
    }
}

pub(crate) fn init_icon_catalog(
    mut commands: Commands,
    mut images: Option<ResMut<Assets<Image>>>,
    assets: Option<Res<AssetServer>>,
) {
    if let Some(images) = images.as_deref_mut() {
        let catalog = IconCatalog::build(images, assets.as_deref());
        commands.insert_resource(catalog);
    }
}

type IconSlotQuery<'w, 's> = Query<
    'w,
    's,
    (&'static IconSlot, &'static mut ImageNode),
    Or<(Added<IconSlot>, Changed<IconSlot>)>,
>;

pub(crate) fn sync_icon_slots(catalog: Option<Res<IconCatalog>>, mut slots: IconSlotQuery) {
    let Some(catalog) = catalog else {
        return;
    };
    for (slot, mut img) in &mut slots {
        let target = catalog.image_for(slot.0);
        if img.image != target {
            img.image = target;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn icon_catalog_builds_all_items_placeables_and_interactables() {
        let mut images = Assets::<Image>::default();
        let mut cat = IconCatalog::build(&mut images, None);
        let mut paths = HashSet::new();
        for &meta in ICON_TABLE {
            assert_eq!(meta.id.meta(), meta);
            assert!(paths.insert(meta.asset_path));
            let handle = cat.image_for(meta.id);
            let img = images.get(&handle).expect("baked icon image");
            assert_eq!(img.texture_descriptor.size.width, ICON_PX);
            assert_eq!(img.texture_descriptor.size.height, ICON_PX);
            let [u0, v0, u1, v1] = cat.uv_for(meta.id);
            assert!(u1 > u0 && v1 > v0);
        }
        assert_eq!(IconId::Track.meta().category, IconCategory::Placeable);
        assert_eq!(
            IconId::Workbench.meta().category,
            IconCategory::Interactable
        );
        let custom = images.add(rgba_to_bevy_image(
            ICON_PX,
            vec![255; (ICON_PX * ICON_PX * 4) as usize],
        ));
        cat.register_override(IconId::Track, custom.clone());
        assert_eq!(cat.image_for(IconId::Track), custom);
    }
}
