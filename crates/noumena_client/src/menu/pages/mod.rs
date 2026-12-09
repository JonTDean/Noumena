//! Modal folio pages, Start Screen submodule, and sharp 0px Pause Folio shell.

pub(super) mod debug;
pub(super) mod replies;
pub(super) mod settings;
pub mod title;
pub(super) mod world;

use bevy::prelude::*;

use crate::menu::actions::Action;
use crate::menu::settings::{FontRole, PaletteRgba, ThemeBg, ThemeBorder, ThemeText};
use crate::menu::widgets::{ButtonVisual, column, spawn_nav_btn, spawn_title_btn, text_bundle};
use title::TitleAction;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum PageSection {
    World,
    Load,
    Mods,
    Settings,
    SettingsDisplay,
    SettingsCamera,
    SettingsSim,
    SettingsDebug,
    ControlsHint,
}

pub(super) fn spawn_modal_shell(commands: &mut Commands, p: PaletteRgba, scrim_tag: impl Bundle) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(PaletteRgba::color(p.scrim)),
            ThemeBg::Scrim,
            GlobalZIndex(10),
            scrim_tag,
        ))
        .with_children(|scrim| {
            scrim
                .spawn((
                    Node {
                        width: px(960),
                        max_width: percent(94),
                        height: px(660),
                        max_height: percent(88),
                        flex_direction: FlexDirection::Row,
                        border: px(1).all(),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(PaletteRgba::color(p.surface_panel)),
                    BorderColor::all(PaletteRgba::color(p.border_strong)),
                    ThemeBg::Panel,
                    ThemeBorder::Strong,
                ))
                .with_children(|shell| {
                    shell
                        .spawn((
                            Node {
                                width: px(224),
                                padding: px(22).all(),
                                border: UiRect::right(px(1)),
                                justify_content: JustifyContent::SpaceBetween,
                                ..column(12)
                            },
                            BackgroundColor(PaletteRgba::color(p.surface_hud)),
                            BorderColor::all(PaletteRgba::color(p.border_strong)),
                            ThemeBg::Hud,
                            ThemeBorder::Strong,
                        ))
                        .with_children(|rail| {
                            rail.spawn(column(4)).with_children(|top| {
                                top.spawn(text_bundle(
                                    "NOUMENA",
                                    22.0,
                                    ThemeText::Accent,
                                    FontRole::Display,
                                    p,
                                ));
                                top.spawn(text_bundle(
                                    concat!("REV ", env!("CARGO_PKG_VERSION")),
                                    11.0,
                                    ThemeText::Muted,
                                    FontRole::Mono,
                                    p,
                                ));
                                let ghost = ButtonVisual {
                                    ghost: true,
                                    ..default()
                                };
                                for (label, act) in [
                                    ("Resume", Action::Toggle),
                                    ("World", Action::OpenWorld),
                                    ("Load Saves", Action::Browse),
                                    ("Mods", Action::OpenMods),
                                    ("Settings", Action::OpenSettings),
                                ] {
                                    spawn_nav_btn(top, label, act, ghost, p);
                                }
                            });
                            rail.spawn(column(6)).with_children(|bot| {
                                spawn_title_btn(
                                    bot,
                                    "Return to Title",
                                    TitleAction::ReturnToTitle,
                                    ButtonVisual {
                                        ghost: true,
                                        ..default()
                                    },
                                    p,
                                );
                                spawn_nav_btn(
                                    bot,
                                    "Quit to Desktop",
                                    Action::Quit,
                                    ButtonVisual {
                                        danger: true,
                                        ghost: true,
                                        ..default()
                                    },
                                    p,
                                );
                            });
                        });
                    shell
                        .spawn(Node {
                            flex_grow: 1.0,
                            padding: UiRect::axes(px(30), px(24)),
                            overflow: Overflow::scroll_y(),
                            ..column(10)
                        })
                        .with_children(|body| {
                            world::spawn_world_page(body, p);
                            world::spawn_load_page(body, p);
                            debug::spawn_mods_page(body, p);
                            settings::spawn_settings_page(body, p);
                        });
                });
        });
}
