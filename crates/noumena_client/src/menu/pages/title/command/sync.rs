//! Mode-aware visibility, button highlight state, and live readouts for Avatar & Colony HUDs.

use bevy::prelude::*;

use super::avatar_hud::{
    CommandReadout, DossierPortraitImage, HudPart, RosterChipNode, ToolSlotNode,
};
use super::colony_hud::ArchitectTabBtn;
use super::world_input::drawers::{
    ArmedWorldAction, DesignateBtnNode, DrawerRow, PackSlotLabel, Wc3BtnNode, WorkPriorityLabel,
    item_short_name, work_short_name,
};
use super::{ArchitectTab, AvatarDrawer, CommandHudState};
use crate::menu::MenuState;
use crate::menu::pages::title::TitleState;
use crate::menu::pages::title::charter::{ControlMode, SessionCharter};
use crate::menu::widgets::ButtonVisual;
use crate::render::character::CharacterAtlasCache;
use crate::render::life::pawns::ColonyView;

pub(crate) use super::world_input::command_hotkeys;

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn sync_command_huds(
    title: Res<TitleState>,
    menu: Res<MenuState>,
    charter: Res<SessionCharter>,
    hud: Res<CommandHudState>,
    colony: Option<Res<ColonyView>>,
    mut parts: Query<(&HudPart, &mut Node)>,
    mut drawers: Query<(&DrawerRow, &mut Node), Without<HudPart>>,
    mut chips: Query<
        (&RosterChipNode, &mut Node, &mut ButtonVisual),
        (Without<HudPart>, Without<DrawerRow>),
    >,
    mut btn_states: Query<
        (
            Option<&ToolSlotNode>,
            Option<&ArchitectTabBtn>,
            Option<&Wc3BtnNode>,
            Option<&DesignateBtnNode>,
            &mut ButtonVisual,
        ),
        Without<RosterChipNode>,
    >,
    mut readouts: Query<(&CommandReadout, &mut Text)>,
    mut pack_labels: Query<(&PackSlotLabel, &mut Text), Without<CommandReadout>>,
    mut work_labels: Query<
        (&WorkPriorityLabel, &mut Text),
        (Without<CommandReadout>, Without<PackSlotLabel>),
    >,
    mut portraits: Query<&mut ImageNode, With<DossierPortraitImage>>,
    mut atlas: Option<ResMut<CharacterAtlasCache>>,
    mut images: Option<ResMut<Assets<Image>>>,
) {
    let show = !title.is_title() && !menu.captures_input() && !charter.roster.is_empty();
    let is_avatar = charter.control_mode == ControlMode::Avatar;
    for (part, mut node) in &mut parts {
        let vis = match part {
            HudPart::Dossier => show,
            HudPart::AvatarBar => show && is_avatar,
            HudPart::AvatarDrawerBox => show && is_avatar && hud.avatar_drawer.is_some(),
            HudPart::ColonyRoster | HudPart::ColonyArchitect | HudPart::ColonyWc3Card => {
                show && !is_avatar
            }
            HudPart::ArchitectDrawerBox => show && !is_avatar && hud.architect_tab.is_some(),
        };
        set_display(&mut node, vis);
    }
    for (row, mut node) in &mut drawers {
        let vis = match row {
            DrawerRow::AvatarCraft => hud.avatar_drawer == Some(AvatarDrawer::Craft),
            DrawerRow::AvatarPack => hud.avatar_drawer == Some(AvatarDrawer::Inventory),
            DrawerRow::ColonyOrders => hud.architect_tab == Some(ArchitectTab::Orders),
            DrawerRow::ColonyBuild => hud.architect_tab == Some(ArchitectTab::Build),
            DrawerRow::ColonyZones => hud.architect_tab == Some(ArchitectTab::Zones),
            DrawerRow::ColonyWork => hud.architect_tab == Some(ArchitectTab::Work),
            DrawerRow::ColonyLogistics => hud.architect_tab == Some(ArchitectTab::Logistics),
        };
        set_display(&mut node, vis);
    }
    for (chip, mut node, mut visual) in &mut chips {
        let exists = chip.0 < charter.roster.len();
        set_display(&mut node, exists);
        visual.active = exists && chip.0 == charter.selected_idx;
    }
    for (tool, arch, wc3, desig, mut visual) in &mut btn_states {
        if let Some(t) = tool {
            visual.active = t.0 == hud.active_tool;
        } else if let Some(a) = arch {
            visual.active = hud.architect_tab == Some(a.0);
        } else if let Some(w) = wc3 {
            visual.active = hud.armed_action == Some(ArmedWorldAction::Wc3Order(w.0));
        } else if let Some(d) = desig {
            visual.active = hud.armed_action == Some(ArmedWorldAction::Designate(d.0));
        }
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
    let live_pawn = colony.as_deref().and_then(|c| {
        let idx = if is_avatar {
            charter.avatar_idx
        } else {
            charter.selected_idx
        };
        c.pawns.get(idx).or_else(|| c.pawns.first())
    });
    for (slot, mut text) in &mut pack_labels {
        let next = format!(
            "{} x{}",
            item_short_name(slot.0),
            live_pawn.map_or(0, |p| p.inventory[slot.0 as usize])
        );
        set_text(&mut text, next);
    }
    for (work, mut text) in &mut work_labels {
        let prio = live_pawn.map_or(2, |p| p.work_priorities[work.0 as usize]);
        let next = if prio == 0 {
            format!("{}: Off", work_short_name(work.0))
        } else {
            format!("{}: P{prio}", work_short_name(work.0))
        };
        set_text(&mut text, next);
    }
    for (kind, mut text) in &mut readouts {
        let next = match kind {
            CommandReadout::DossierKicker => if is_avatar {
                "PRIMARY AVATAR // CLICK TO MOVE & ACT"
            } else {
                "SELECTED COLONIST // COLONY MODE"
            }
            .into(),
            CommandReadout::DossierName => unit.map_or_else(String::new, |u| {
                format!(
                    "{}{}",
                    u.name.to_uppercase(),
                    if u.is_hero { " [HERO]" } else { "" }
                )
            }),
            CommandReadout::DossierVitals => unit.map_or_else(String::new, |u| {
                format!(
                    "{} · HP {}% · STAM {}% · MOOD {}%",
                    u.calling.label(),
                    u.health_pct,
                    u.stamina_pct,
                    u.mood_pct
                )
            }),
            CommandReadout::DossierSkills => unit.map_or_else(String::new, |u| {
                format!(
                    "MIN {} · CRF {} · LOG {} · FOR {} ({})",
                    u.mining, u.craft, u.logistics, u.foraging, u.trait_name
                )
            }),
            CommandReadout::ModeToggleLabel => {
                if is_avatar {
                    "Colony Mode (Tab)".into()
                } else if let Some(u) = unit {
                    format!("Avatar: {} (Tab)", u.name)
                } else {
                    "Avatar Mode (Tab)".into()
                }
            }
            CommandReadout::RosterChip(i) => charter.roster.get(*i).map_or_else(String::new, |u| {
                format!(
                    "{}{} ({})",
                    u.name,
                    if u.is_hero { "*" } else { "" },
                    u.calling.label()
                )
            }),
        };
        set_text(&mut text, next);
    }
}

fn set_display(node: &mut Node, visible: bool) {
    let target = if visible {
        Display::Flex
    } else {
        Display::None
    };
    if node.display != target {
        node.display = target;
    }
}

fn set_text(text: &mut Text, next: String) {
    if text.0 != next {
        text.0 = next;
    }
}
