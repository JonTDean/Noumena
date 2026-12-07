//! Mode-aware visibility and live readout sync for Avatar Mode and Colony Mode HUDs.

use bevy::prelude::*;

use super::avatar_hud::{
    CommandReadout, DossierPortraitImage, HudPart, RosterChipNode, ToolSlotNode,
};
use super::{AvatarDrawer, CommandHudState};
use crate::menu::MenuState;
use crate::menu::pages::title::TitleState;
use crate::menu::pages::title::charter::{ControlMode, SessionCharter};
use crate::menu::widgets::ButtonVisual;
use crate::render::character::CharacterAtlasCache;

pub(crate) fn command_hotkeys(
    keys: Res<ButtonInput<KeyCode>>,
    title: Res<TitleState>,
    menu: Res<MenuState>,
    mut charter: ResMut<SessionCharter>,
    mut hud: ResMut<CommandHudState>,
) {
    if title.is_title() || menu.captures_input() || charter.roster.is_empty() {
        return;
    }
    if keys.just_pressed(KeyCode::Tab) {
        charter.toggle_control_mode();
        hud.architect_tab = None;
        hud.avatar_drawer = None;
        return;
    }
    if charter.control_mode == ControlMode::Avatar {
        let digits = [
            KeyCode::Digit1,
            KeyCode::Digit2,
            KeyCode::Digit3,
            KeyCode::Digit4,
            KeyCode::Digit5,
            KeyCode::Digit6,
            KeyCode::Digit7,
            KeyCode::Digit8,
            KeyCode::Digit9,
            KeyCode::Digit0,
        ];
        for (i, key) in digits.into_iter().enumerate() {
            if keys.just_pressed(key) {
                hud.active_tool = i;
            }
        }
        if keys.just_pressed(KeyCode::KeyE) {
            hud.avatar_drawer =
                (hud.avatar_drawer != Some(AvatarDrawer::Craft)).then_some(AvatarDrawer::Craft);
        } else if keys.just_pressed(KeyCode::KeyI) {
            hud.avatar_drawer = (hud.avatar_drawer != Some(AvatarDrawer::Inventory))
                .then_some(AvatarDrawer::Inventory);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn sync_command_huds(
    title: Res<TitleState>,
    menu: Res<MenuState>,
    charter: Res<SessionCharter>,
    hud: Res<CommandHudState>,
    mut parts: Query<(&HudPart, &mut Node)>,
    mut chips: Query<(&RosterChipNode, &mut Node, &mut ButtonVisual), Without<HudPart>>,
    mut slots: Query<(&ToolSlotNode, &mut ButtonVisual), Without<RosterChipNode>>,
    mut readouts: Query<(&CommandReadout, &mut Text)>,
    mut portraits: Query<&mut ImageNode, With<DossierPortraitImage>>,
    mut atlas: Option<ResMut<CharacterAtlasCache>>,
    mut images: Option<ResMut<Assets<Image>>>,
) {
    let show_game_hud = !title.is_title() && !menu.captures_input() && !charter.roster.is_empty();
    let is_avatar = charter.control_mode == ControlMode::Avatar;

    for (part, mut node) in &mut parts {
        let visible = match part {
            HudPart::Dossier => show_game_hud,
            HudPart::AvatarBar => show_game_hud && is_avatar,
            HudPart::AvatarDrawerBox => show_game_hud && is_avatar && hud.avatar_drawer.is_some(),
            HudPart::ColonyRoster | HudPart::ColonyArchitect | HudPart::ColonyWc3Card => {
                show_game_hud && !is_avatar
            }
            HudPart::ArchitectDrawerBox => {
                show_game_hud && !is_avatar && hud.architect_tab.is_some()
            }
        };
        let target = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != target {
            node.display = target;
        }
    }

    for (chip, mut node, mut visual) in &mut chips {
        let exists = chip.0 < charter.roster.len();
        let target = if exists { Display::Flex } else { Display::None };
        if node.display != target {
            node.display = target;
        }
        visual.active = exists && chip.0 == charter.selected_idx;
    }

    for (slot, mut visual) in &mut slots {
        visual.active = slot.0 == hud.active_tool;
    }

    let unit = charter.active_unit();
    if let (Some(u), Some(atlas), Some(images)) =
        (unit, atlas.as_deref_mut(), images.as_deref_mut())
    {
        let handle = atlas.portrait_for(&u.appearance, images);
        for mut node in &mut portraits {
            if node.image != handle {
                node.image = handle.clone();
            }
        }
    }
    for (kind, mut text) in &mut readouts {
        let next = match kind {
            CommandReadout::DossierKicker => {
                if is_avatar {
                    "PRIMARY AVATAR // FACTORIO MODE".into()
                } else {
                    "SELECTED UNIT // COLONY MODE".into()
                }
            }
            CommandReadout::DossierName => unit.map_or_else(String::new, |u| {
                let star = if u.is_hero { " [HERO]" } else { "" };
                format!("{}{star}", u.name.to_uppercase())
            }),
            CommandReadout::DossierVitals => unit.map_or_else(String::new, |u| {
                format!(
                    "{}  ·  HP {}%  ·  STAM {}%  ·  MOOD {}%",
                    u.calling.label(),
                    u.health_pct,
                    u.stamina_pct,
                    u.mood_pct
                )
            }),
            CommandReadout::DossierSkills => unit.map_or_else(String::new, |u| {
                format!(
                    "MIN {} · CRF {} · LOG {} · FOR {}  ({})",
                    u.mining, u.craft, u.logistics, u.foraging, u.trait_name
                )
            }),
            CommandReadout::ModeToggleLabel => {
                if is_avatar {
                    "Release to Colony Mode (Tab)".into()
                } else if let Some(u) = unit {
                    format!("Assume Avatar: {} (Tab)", u.name)
                } else {
                    "Assume Avatar (Tab)".into()
                }
            }
            CommandReadout::AvatarDrawerText => match hud.avatar_drawer {
                Some(AvatarDrawer::Craft) => {
                    "HAND-CRAFT // Stone Pick · Timber Wall · Hearth · Storage Chest · Torch".into()
                }
                Some(AvatarDrawer::Inventory) => {
                    "PACK // Iron Pickaxe · 12 Timber · 8 Stone · 4 Field Rations".into()
                }
                None => String::new(),
            },
            CommandReadout::ArchitectDrawerText => hud
                .architect_tab
                .map_or_else(String::new, |t| t.summary().to_owned()),
            CommandReadout::RosterChip(i) => charter.roster.get(*i).map_or_else(String::new, |u| {
                let star = if u.is_hero { "*" } else { "" };
                format!("{}{star} ({})", u.name, u.calling.label())
            }),
        };
        if text.0 != next {
            text.0 = next;
        }
    }
}
