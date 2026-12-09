//! New Game wizard folio shell, step tab bar, and footer navigation.

use bevy::prelude::*;

use super::steps::{roster, spawn_origin_step, world};
use super::{CharterAction, WizardSection, spawn_charter_btn};
use crate::menu::pages::title::TitleAction;
use crate::menu::pages::title::charter::NewGameStep;
use crate::menu::pages::title::ui::TitleElement;
use crate::menu::settings::{FontRole, PaletteRgba, ThemeBg, ThemeBorder, ThemeText};
use crate::menu::widgets::{ButtonVisual, column, row, spawn_title_btn, text_bundle};

pub(crate) fn spawn_new_game_wizard(parent: &mut ChildSpawnerCommands, p: PaletteRgba) {
    parent
        .spawn((
            Node {
                width: px(880),
                max_width: percent(95),
                height: percent(100),
                padding: px(28).all(),
                border: UiRect::right(px(1)),
                overflow: Overflow::scroll_y(),
                display: Display::None,
                ..column(14)
            },
            BackgroundColor(PaletteRgba::color(p.surface_panel)),
            BorderColor::all(PaletteRgba::color(p.border_strong)),
            ThemeBg::Panel,
            ThemeBorder::Strong,
            TitleElement::NewWorldSheet,
        ))
        .with_children(|s| {
            s.spawn((
                Node {
                    width: percent(100),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::FlexEnd,
                    padding: UiRect::bottom(px(12)),
                    border: UiRect::bottom(px(1)),
                    ..row(12)
                },
                BorderColor::all(PaletteRgba::color(p.border_strong)),
                ThemeBorder::Strong,
            ))
            .with_children(|h| {
                h.spawn(column(4)).with_children(|t| {
                    t.spawn(text_bundle(
                        "NEW EXPEDITION",
                        11.0,
                        ThemeText::Accent,
                        FontRole::Mono,
                        p,
                    ));
                    t.spawn(text_bundle(
                        "NEW WORLD",
                        28.0,
                        ThemeText::Primary,
                        FontRole::Display,
                        p,
                    ));
                });
                spawn_title_btn(h, "Close (Esc)", TitleAction::BackHome, default(), p);
            });
            s.spawn((
                Node {
                    width: percent(100),
                    padding: UiRect::bottom(px(8)),
                    border: UiRect::bottom(px(1)),
                    ..row(16)
                },
                BorderColor::all(PaletteRgba::color(p.border)),
                ThemeBorder::Subtle,
            ))
            .with_children(|tabs| {
                for (step, lbl) in [
                    (NewGameStep::Origin, "Origin"),
                    (NewGameStep::WorldSite, "World & Site"),
                    (NewGameStep::Roster, "Roster"),
                    (NewGameStep::Manifest, "Manifest"),
                ] {
                    spawn_charter_btn(
                        tabs,
                        lbl,
                        CharterAction::Step(step),
                        ButtonVisual {
                            ghost: true,
                            ..default()
                        },
                        p,
                    );
                }
            });
            spawn_origin_step(s, p);
            world::spawn_world_step(s, p);
            roster::spawn_roster_step(s, p);
            roster::spawn_manifest_step(s, p);
            s.spawn((
                Node {
                    width: percent(100),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    padding: UiRect::top(px(14)),
                    border: UiRect::top(px(1)),
                    ..row(12)
                },
                BorderColor::all(PaletteRgba::color(p.border_strong)),
                ThemeBorder::Strong,
            ))
            .with_children(|foot| {
                spawn_charter_btn(foot, "Previous", CharterAction::PrevStep, default(), p);
                foot.spawn((row(8), WizardSection::NextBtn))
                    .with_children(|n| {
                        spawn_charter_btn(
                            n,
                            "Next Step",
                            CharterAction::NextStep,
                            ButtonVisual {
                                accent: true,
                                ..default()
                            },
                            p,
                        );
                    });
                foot.spawn((
                    Node {
                        display: Display::None,
                        ..row(8)
                    },
                    WizardSection::EmbarkBtn,
                ))
                .with_children(|e| {
                    spawn_title_btn(
                        e,
                        "Generate & Enter World",
                        TitleAction::GenerateWorld,
                        ButtonVisual {
                            accent: true,
                            ..default()
                        },
                        p,
                    );
                });
            });
        });
}
