//! Picture-backed Avatar drawer button builders and shared HUD marker components.

use bevy::prelude::*;
use noumena_mod_sdk::schema::{DesignationKind, ItemKind, WorkKind};

pub(crate) use super::actions::colony::spawn_colony_drawers;

use crate::menu::pages::title::command::{CommandAction, activate_command};
use crate::menu::settings::{FontRole, PaletteRgba};
use crate::menu::widgets::{ButtonVisual, btn_shell, row, text_bundle};
use crate::render::life::icons::{IconId, IconSlot};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArmedWorldAction {
    Designate(DesignationKind),
    Wc3Order(usize),
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DrawerRow {
    AvatarCraft,
    AvatarPack,
    ColonyOrders,
    ColonyBuild,
    ColonyZones,
    ColonyWork,
    ColonyLogistics,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PackSlotLabel(pub ItemKind);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WorkPriorityLabel(pub WorkKind);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Wc3BtnNode(pub usize);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DesignateBtnNode(pub DesignationKind);

pub(crate) fn spawn_icon_btn<T: Bundle>(
    parent: &mut ChildSpawnerCommands,
    icon: IconId,
    caption: &'static str,
    action: CommandAction,
    tag: T,
    extra: impl Bundle,
    p: PaletteRgba,
) {
    let (shell, role) = btn_shell(caption, ButtonVisual::default(), p);
    parent
        .spawn((shell, action, extra))
        .observe(activate_command)
        .with_children(|b| {
            b.spawn((
                Node {
                    align_items: AlignItems::Center,
                    ..row(5)
                },
                Pickable::IGNORE,
            ))
            .with_children(|inner| {
                inner.spawn((
                    Node {
                        width: px(18),
                        height: px(18),
                        ..default()
                    },
                    ImageNode::default(),
                    IconSlot(icon),
                    Pickable::IGNORE,
                ));
                inner.spawn((
                    text_bundle(caption, 11.5, role, FontRole::Mono, p),
                    tag,
                    Pickable::IGNORE,
                ));
            });
        });
}

pub(crate) fn hidden_row(gap: u32) -> Node {
    Node {
        display: Display::None,
        flex_wrap: FlexWrap::Wrap,
        ..row(gap)
    }
}

pub(crate) fn spawn_avatar_drawers(parent: &mut ChildSpawnerCommands, p: PaletteRgba) {
    const CRAFT: [(IconId, &str, ItemKind); 4] = [
        (IconId::CutStone, "Cut Stone (2 St)", ItemKind::CutStone),
        (IconId::Planks, "Planks (2 Tm)", ItemKind::Planks),
        (IconId::Rations, "Rations (1 Tm)", ItemKind::Rations),
        (IconId::Tool, "Tool (1 St+Tm)", ItemKind::Tool),
    ];
    const PACK: [ItemKind; 7] = [
        ItemKind::Stone,
        ItemKind::Ore,
        ItemKind::Timber,
        ItemKind::CutStone,
        ItemKind::Planks,
        ItemKind::Rations,
        ItemKind::Tool,
    ];
    parent
        .spawn((hidden_row(6), DrawerRow::AvatarCraft))
        .with_children(|r| {
            for (icon, lbl, item) in CRAFT {
                spawn_icon_btn(r, icon, lbl, CommandAction::CraftItem(item), (), (), p);
            }
        });
    parent
        .spawn((hidden_row(6), DrawerRow::AvatarPack))
        .with_children(|r| {
            for item in PACK {
                spawn_icon_btn(
                    r,
                    IconId::from_item(item),
                    item_short_name(item),
                    CommandAction::UsePackItem(item),
                    PackSlotLabel(item),
                    (),
                    p,
                );
            }
        });
}

pub(crate) fn spawn_avatar_toolbelt(parent: &mut ChildSpawnerCommands, p: PaletteRgba) {
    use crate::menu::pages::title::command::{
        TOOLBELT_ICONS, TOOLBELT_LABELS, colony_hud::ToolSlotNode,
    };
    parent
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            ..row(4)
        })
        .with_children(|slots| {
            for (i, ((key, lbl), icon)) in
                TOOLBELT_LABELS.into_iter().zip(TOOLBELT_ICONS).enumerate()
            {
                let caption: &'static str = Box::leak(format!("{key} {lbl}").into_boxed_str());
                spawn_icon_btn(
                    slots,
                    icon,
                    caption,
                    CommandAction::SelectTool(i),
                    (),
                    ToolSlotNode(i),
                    p,
                );
            }
        });
}

#[must_use]
pub(crate) const fn item_short_name(item: ItemKind) -> &'static str {
    match item {
        ItemKind::Stone => "Stone",
        ItemKind::Ore => "Ore",
        ItemKind::Timber => "Timber",
        ItemKind::CutStone => "Cut Stone",
        ItemKind::Planks => "Planks",
        ItemKind::Rations => "Rations",
        ItemKind::Tool => "Tools",
    }
}

#[must_use]
pub(crate) const fn work_short_name(work: WorkKind) -> &'static str {
    match work {
        WorkKind::Mining => "Mining",
        WorkKind::Build => "Build",
        WorkKind::Haul => "Haul",
        WorkKind::Forage => "Forage",
        WorkKind::Craft => "Craft",
    }
}
