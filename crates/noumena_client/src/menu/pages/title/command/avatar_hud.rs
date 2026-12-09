//! Factorio-style Avatar Mode HUD (10-slot picture Toolbelt, Craft/Pack button drawers, Dossier).

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

use super::world_input::drawers::{spawn_avatar_drawers, spawn_avatar_toolbelt, spawn_icon_btn};
use super::{AvatarDrawer, CommandAction, spawn_cmd_btn};
use crate::menu::settings::{FontRole, PaletteRgba, ThemeBg, ThemeBorder, ThemeText};
use crate::menu::widgets::{ButtonVisual, column, row, text_bundle};
use crate::render::life::icons::IconId;

pub(crate) use super::colony_hud::{
    CommandReadout, DossierPortraitImage, HudPart, RosterChipNode, ToolSlotNode,
};

pub(crate) fn spawn_avatar_and_dossier(commands: &mut Commands, p: PaletteRgba) {
    let hud_bg = BackgroundColor(PaletteRgba::color(p.surface_hud));
    let field_bg = BackgroundColor(PaletteRgba::color(p.surface_field));
    let strong_bd = BorderColor::all(PaletteRgba::color(p.border_strong));
    let subtle_bd = BorderColor::all(PaletteRgba::color(p.border));
    let accent = ButtonVisual {
        accent: true,
        ..default()
    };

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(16),
                bottom: px(54),
                width: px(286),
                padding: px(12).all(),
                border: UiRect::new(px(1), px(1), px(2), px(1)),
                display: Display::None,
                ..column(6)
            },
            hud_bg,
            strong_bd,
            ThemeBg::Hud,
            ThemeBorder::Strong,
            Hovered::default(),
            GlobalZIndex(3),
            HudPart::Dossier,
        ))
        .with_children(|d| {
            d.spawn(Node {
                align_items: AlignItems::Center,
                ..row(10)
            })
            .with_children(|top| {
                top.spawn((
                    Node {
                        width: px(56),
                        height: px(56),
                        border: px(1).all(),
                        ..default()
                    },
                    Button,
                    Hovered::default(),
                    CommandAction::FocusSelected,
                    field_bg,
                    subtle_bd,
                    ThemeBg::Field,
                    ThemeBorder::Subtle,
                ))
                .observe(super::activate_command)
                .with_children(|frame| {
                    frame.spawn((
                        Node {
                            width: px(54),
                            height: px(54),
                            ..default()
                        },
                        ImageNode::default(),
                        DossierPortraitImage,
                        Pickable::IGNORE,
                    ));
                });
                top.spawn(column(2)).with_children(|meta| {
                    meta.spawn((
                        text_bundle("PRIMARY AVATAR", 10.5, ThemeText::Accent, FontRole::Mono, p),
                        CommandReadout::DossierKicker,
                    ));
                    meta.spawn((
                        text_bundle("ALDEN", 18.0, ThemeText::Primary, FontRole::Display, p),
                        CommandReadout::DossierName,
                    ));
                });
            });
            d.spawn((
                text_bundle("", 11.5, ThemeText::Muted, FontRole::Mono, p),
                CommandReadout::DossierVitals,
            ));
            d.spawn((
                text_bundle("", 11.0, ThemeText::Muted, FontRole::Mono, p),
                CommandReadout::DossierSkills,
            ));
            d.spawn(row(6)).with_children(|b| {
                spawn_cmd_btn(
                    b,
                    "Switch Mode (Tab)",
                    CommandAction::ToggleControlMode,
                    CommandReadout::ModeToggleLabel,
                    accent,
                    p,
                );
                spawn_icon_btn(
                    b,
                    IconId::FocusColony,
                    "Find",
                    CommandAction::FocusSelected,
                    (),
                    (),
                    p,
                );
            });
        });

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: px(16),
                left: percent(50),
                margin: UiRect::left(px(-370)),
                width: px(740),
                padding: px(8).all(),
                border: px(1).all(),
                display: Display::None,
                ..column(6)
            },
            hud_bg,
            strong_bd,
            ThemeBg::Hud,
            ThemeBorder::Strong,
            Hovered::default(),
            GlobalZIndex(3),
            HudPart::AvatarBar,
        ))
        .with_children(|bar| {
            bar.spawn((
                Node {
                    width: percent(100),
                    padding: px(8).all(),
                    border: px(1).all(),
                    display: Display::None,
                    ..column(6)
                },
                field_bg,
                subtle_bd,
                ThemeBg::Field,
                ThemeBorder::Subtle,
                HudPart::AvatarDrawerBox,
            ))
            .with_children(|box_el| spawn_avatar_drawers(box_el, p));
            bar.spawn(Node {
                width: percent(100),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..row(8)
            })
            .with_children(|hdr| {
                hdr.spawn(text_bundle(
                    "AVATAR ACTIONS // L-CLICK MOVE+ACT · R-CLICK MOVE",
                    10.5,
                    ThemeText::Accent,
                    FontRole::Mono,
                    p,
                ));
                hdr.spawn(row(6)).with_children(|r| {
                    spawn_icon_btn(
                        r,
                        IconId::Craft,
                        "Craft [E]",
                        CommandAction::ToggleAvatarDrawer(AvatarDrawer::Craft),
                        (),
                        (),
                        p,
                    );
                    spawn_icon_btn(
                        r,
                        IconId::Pack,
                        "Pack [I]",
                        CommandAction::ToggleAvatarDrawer(AvatarDrawer::Inventory),
                        (),
                        (),
                        p,
                    );
                });
            });
            spawn_avatar_toolbelt(bar, p);
        });
}
