//! Factorio-style Avatar Mode HUD (10-slot Toolbelt, Craft/Bag drawers, and Avatar Dossier).

use bevy::prelude::*;

use super::{AvatarDrawer, CommandAction, TOOLBELT_LABELS, spawn_cmd_btn};
use crate::menu::settings::{FontRole, PaletteRgba, ThemeBg, ThemeBorder, ThemeText};
use crate::menu::widgets::{ButtonVisual, column, row, text_bundle};

pub(crate) use super::colony_hud::{
    CommandReadout, DossierPortraitImage, HudPart, RosterChipNode, ToolSlotNode,
};

pub(crate) fn spawn_avatar_and_dossier(commands: &mut Commands, p: PaletteRgba) {
    let hud_bg = BackgroundColor(PaletteRgba::color(p.surface_hud));
    let field_bg = BackgroundColor(PaletteRgba::color(p.surface_field));
    let strong_bd = BorderColor::all(PaletteRgba::color(p.border_strong));
    let subtle_bd = BorderColor::all(PaletteRgba::color(p.border));
    let accent_btn = ButtonVisual {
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
                    field_bg,
                    subtle_bd,
                    ThemeBg::Field,
                    ThemeBorder::Subtle,
                ))
                .with_children(|frame| {
                    frame.spawn((
                        Node {
                            width: px(54),
                            height: px(54),
                            ..default()
                        },
                        ImageNode::default(),
                        DossierPortraitImage,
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
            spawn_cmd_btn(
                d,
                "Switch Mode (Tab)",
                CommandAction::ToggleControlMode,
                CommandReadout::ModeToggleLabel,
                accent_btn,
                p,
            );
        });

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: px(16),
                left: percent(50),
                margin: UiRect::left(px(-320)),
                width: px(640),
                padding: px(8).all(),
                border: px(1).all(),
                display: Display::None,
                ..column(6)
            },
            hud_bg,
            strong_bd,
            ThemeBg::Hud,
            ThemeBorder::Strong,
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
                    ..default()
                },
                field_bg,
                subtle_bd,
                ThemeBg::Field,
                ThemeBorder::Subtle,
                HudPart::AvatarDrawerBox,
            ))
            .with_children(|box_el| {
                box_el.spawn((
                    text_bundle("", 11.5, ThemeText::Primary, FontRole::Mono, p),
                    CommandReadout::AvatarDrawerText,
                ));
            });

            bar.spawn(Node {
                width: percent(100),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..row(8)
            })
            .with_children(|hdr| {
                hdr.spawn(text_bundle(
                    "AVATAR TOOLBELT // KEYS 1-0",
                    10.5,
                    ThemeText::Accent,
                    FontRole::Mono,
                    p,
                ));
                hdr.spawn(row(8)).with_children(|r| {
                    spawn_cmd_btn(
                        r,
                        "Craft [E]",
                        CommandAction::ToggleAvatarDrawer(AvatarDrawer::Craft),
                        (),
                        default(),
                        p,
                    );
                    spawn_cmd_btn(
                        r,
                        "Pack [I]",
                        CommandAction::ToggleAvatarDrawer(AvatarDrawer::Inventory),
                        (),
                        default(),
                        p,
                    );
                });
            });

            bar.spawn(row(4)).with_children(|slots| {
                for (i, (key, lbl)) in TOOLBELT_LABELS.into_iter().enumerate() {
                    let caption: &'static str = Box::leak(format!("{key} {lbl}").into_boxed_str());
                    let (shell, role) = crate::menu::widgets::btn_shell(caption, default(), p);
                    slots
                        .spawn((shell, CommandAction::SelectTool(i), ToolSlotNode(i)))
                        .observe(super::activate_command)
                        .with_children(|b| {
                            b.spawn((
                                text_bundle(caption, 11.5, role, FontRole::Mono, p),
                                Pickable::IGNORE,
                            ));
                        });
                }
            });
        });
}
