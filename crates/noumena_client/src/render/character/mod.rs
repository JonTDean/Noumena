//! Native Rust port of Noumena's procedural pixel character workshop (`docs/art/game/procedural/`).

pub mod catalog;
pub mod rig;
pub mod shade;

pub use catalog::{
    ActionState, CharacterSpec, Direction, LayerMode, RaceId, Sex,
    parts::{PART_IDS, RenderOptions},
};
pub use shade::{atlas::CharacterAtlasCache, render_rgba, rgba_to_bevy_image};

use bevy::prelude::*;

/// Initializes the shared procedural character sprite atlas cache for HUD portraits and pawns.
pub struct CharacterRigPlugin;

impl Plugin for CharacterRigPlugin {
    fn build(&self, app: &mut App) {
        if app.world().contains_resource::<Assets<Image>>()
            && app.world().contains_resource::<Assets<ColorMaterial>>()
        {
            app.add_systems(Startup, init_character_atlas);
        }
    }
}

fn init_character_atlas(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let cache = CharacterAtlasCache::init(&mut images, &mut materials);
    commands.insert_resource(cache);
}
