//! Live animated New Game character preview state, actions, and Bevy texture sync.

pub(crate) mod customize;
pub(crate) mod stage;

use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::SessionCharter;
use crate::menu::pages::title::charter::NewGameStep;
use crate::menu::pages::title::{TitleState, TitleView};
use crate::render::character::{
    ActionState, Direction, LayerMode, RenderOptions, render_rgba, rgba_to_bevy_image,
};

#[derive(Resource)]
pub struct CharacterPreviewState {
    pub direction: Direction,
    pub action_idx: usize,
    pub face_closeup: bool,
    pub layer: LayerMode,
    pub playing: bool,
    pub elapsed: f32,
    pub dirty: bool,
    pub image: Option<Handle<Image>>,
    last_hash: u64,
    last_bucket: u32,
}

impl Default for CharacterPreviewState {
    fn default() -> Self {
        Self {
            direction: Direction::South,
            action_idx: 0,
            face_closeup: false,
            layer: LayerMode::All,
            playing: true,
            elapsed: 0.0,
            dirty: true,
            image: None,
            last_hash: 0,
            last_bucket: u32::MAX,
        }
    }
}

impl CharacterPreviewState {
    #[must_use]
    pub fn action(&self) -> ActionState {
        ActionState::ALL[self.action_idx % ActionState::ALL.len()]
    }
}

#[derive(Component, Clone, Copy)]
pub enum PreviewAction {
    SetDirection(Direction),
    NextAction,
    PrevAction,
    ToggleCloseup,
    CycleLayer,
    TogglePlay,
    PrevRace,
    NextRace,
    ToggleSex,
    CycleSkin,
    CycleCloth,
    CycleHair,
    CycleHeadVariant(&'static str),
    CycleOutfit(&'static str),
    CycleBodyBuild,
    ResetAppearance,
}

#[derive(Component)]
pub struct CharacterPreviewImage;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum PreviewReadout {
    Meta,
    RaceSex,
    AppearanceSummary,
}

pub(crate) fn activate_preview(
    event: On<Activate>,
    actions: Query<&PreviewAction>,
    mut preview: ResMut<CharacterPreviewState>,
    mut charter: ResMut<SessionCharter>,
) {
    let Ok(&action) = actions.get(event.entity) else {
        return;
    };
    customize::apply_preview_action(action, &mut preview, &mut charter);
}

pub(crate) fn sync_character_preview(
    title: Res<TitleState>,
    charter: Res<SessionCharter>,
    time: Option<Res<Time>>,
    mut preview: ResMut<CharacterPreviewState>,
    mut images: Option<ResMut<Assets<Image>>>,
    mut nodes: Query<&mut ImageNode, With<CharacterPreviewImage>>,
    mut readouts: Query<(&PreviewReadout, &mut Text)>,
) {
    if title.view != TitleView::NewWorld || charter.step != NewGameStep::Roster {
        return;
    }
    let Some(unit) = charter.roster.get(charter.selected_idx) else {
        return;
    };
    if preview.playing
        && let Some(t) = time
    {
        preview.elapsed = (preview.elapsed + t.delta_secs()).rem_euclid(60.0);
    }
    let action = preview.action();
    let bucket = ((preview.elapsed * 12.0).floor() as u32) % 240;
    let hash = unit.appearance.appearance_hash();

    if let Some(images) = images.as_deref_mut() {
        let handle = preview
            .image
            .get_or_insert_with(|| images.add(rgba_to_bevy_image(128, vec![0; 128 * 128 * 4])))
            .clone();
        for mut img_node in &mut nodes {
            if img_node.image != handle {
                img_node.image = handle.clone();
            }
        }
        if preview.dirty || preview.last_hash != hash || preview.last_bucket != bucket {
            let opts = RenderOptions {
                resolution: 128,
                layer: preview.layer,
                ..default()
            };
            let (_, rgba) = render_rgba(
                &unit.appearance,
                preview.direction,
                action,
                preview.elapsed,
                &opts,
                preview.face_closeup,
            );
            if let Some(mut slot) = images.get_mut(&handle) {
                slot.data = Some(rgba);
            }
            preview.dirty = false;
            preview.last_hash = hash;
            preview.last_bucket = bucket;
        }
    }

    let layer_lbl = match preview.layer {
        LayerMode::All => "Full",
        LayerMode::Anatomy => "Anatomy",
        LayerMode::Outfit => "Outfit",
    };
    let view_lbl = if preview.face_closeup {
        "Face 2x"
    } else {
        "Full Body"
    };
    let meta = format!(
        "{} · {} · {} · {}",
        preview.direction.label(),
        action.label(),
        view_lbl,
        layer_lbl
    );
    let race_sex = format!(
        "{} // {}",
        unit.appearance.race.label().to_uppercase(),
        unit.appearance.sex.label()
    );
    let head = unit
        .appearance
        .variants
        .get("head")
        .map_or("Default", String::as_str);
    let hair = unit
        .appearance
        .variants
        .get("hair_front")
        .map_or("Default", String::as_str);
    let chest = unit
        .appearance
        .outfit
        .get("chest")
        .map_or("linen-tunic", String::as_str);
    let cloak = unit
        .appearance
        .outfit
        .get("upper_back")
        .map_or("short-cape", String::as_str);
    let summary = format!("Skull: {head} · Hair: {hair} · Chest: {chest} · Cloak: {cloak}");

    for (kind, mut text) in &mut readouts {
        let next = match kind {
            PreviewReadout::Meta => meta.clone(),
            PreviewReadout::RaceSex => race_sex.clone(),
            PreviewReadout::AppearanceSummary => summary.clone(),
        };
        if text.0 != next {
            text.0 = next;
        }
    }
}
