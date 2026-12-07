//! Load Chronicle and Entering World folio sheets for the Start Screen.

use bevy::prelude::*;

use super::sheets::sheet_frame;
use super::{TitleElement, TitleReadout};
use crate::menu::actions::Action;
use crate::menu::pages::title::TitleAction;
use crate::menu::settings::{FontRole, PaletteRgba, ThemeText};
use crate::menu::widgets::{ButtonVisual, row, spawn_nav_btn, spawn_title_btn, text_bundle};

pub(super) fn spawn_load_sheet(parent: &mut ChildSpawnerCommands, p: PaletteRgba) {
    parent
        .spawn(sheet_frame(p, TitleElement::LoadSheet))
        .with_children(|s| {
            s.spawn(row(12)).with_children(|h| {
                h.spawn(text_bundle(
                    "LOAD CHRONICLE",
                    28.0,
                    ThemeText::Primary,
                    FontRole::Display,
                    p,
                ));
                spawn_title_btn(h, "Close (Esc)", TitleAction::BackHome, default(), p);
            });
            s.spawn((
                text_bundle(
                    "No saved worlds",
                    15.0,
                    ThemeText::Primary,
                    FontRole::Mono,
                    p,
                ),
                TitleReadout::LoadSelection,
            ));
            s.spawn(row(8)).with_children(|r| {
                spawn_nav_btn(r, "Previous Save", Action::Previous, default(), p);
                spawn_nav_btn(r, "Next Save", Action::Next, default(), p);
                spawn_nav_btn(
                    r,
                    "Load Archive",
                    Action::Load,
                    ButtonVisual {
                        accent: true,
                        ..default()
                    },
                    p,
                );
            });
            s.spawn((row(8), TitleElement::DeleteIdle))
                .with_children(|r| {
                    spawn_title_btn(
                        r,
                        "Delete Archive",
                        TitleAction::ArmDelete,
                        ButtonVisual {
                            danger: true,
                            ..default()
                        },
                        p,
                    );
                });
            s.spawn((
                Node {
                    display: Display::None,
                    ..row(8)
                },
                TitleElement::DeleteConfirm,
            ))
            .with_children(|r| {
                spawn_title_btn(
                    r,
                    "Confirm Delete",
                    TitleAction::ConfirmDelete,
                    ButtonVisual {
                        danger: true,
                        ..default()
                    },
                    p,
                );
                spawn_title_btn(r, "Cancel", TitleAction::CancelDelete, default(), p);
            });
        });
}

pub(super) fn spawn_entering_sheet(parent: &mut ChildSpawnerCommands, p: PaletteRgba) {
    parent
        .spawn(sheet_frame(p, TitleElement::EnteringSheet))
        .with_children(|s| {
            s.spawn(text_bundle(
                "ENTERING WORLD",
                28.0,
                ThemeText::Accent,
                FontRole::Display,
                p,
            ));
            s.spawn((
                text_bundle(
                    "Weaving strata...",
                    14.0,
                    ThemeText::Muted,
                    FontRole::Mono,
                    p,
                ),
                TitleReadout::EnteringStatus,
            ));
        });
}
