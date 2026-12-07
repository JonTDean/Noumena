//! Mods page and Settings -> Debug suite entrypoint (editorial ruled ledger).

mod controls;
mod readouts;

use bevy::prelude::*;

pub(crate) use readouts::{DebugReadout, sync_debug_readouts};

use crate::menu::debug::actions::DebugAction;
use crate::menu::pages::PageSection;
use crate::menu::settings::{FontRole, PaletteRgba, ThemeText};
use crate::menu::widgets::{
    ButtonVisual, column, ledger_header, ledger_row, spawn_debug_btn, text_bundle,
};

pub(crate) fn spawn_mods_page(parent: &mut ChildSpawnerCommands, p: PaletteRgba) {
    parent
        .spawn((
            Node {
                display: Display::None,
                ..column(10)
            },
            PageSection::Mods,
        ))
        .with_children(|mods| {
            mods.spawn(column(4)).with_children(|h| {
                h.spawn(text_bundle(
                    "CONTENT MANIFEST",
                    11.0,
                    ThemeText::Accent,
                    FontRole::Mono,
                    p,
                ));
                h.spawn(text_bundle(
                    "MODS & PACKAGES",
                    26.0,
                    ThemeText::Primary,
                    FontRole::Display,
                    p,
                ));
            });
            ledger_header(mods, "ACTIVE GRAPH", p);
            mods.spawn((
                text_bundle(
                    "Loading package manifest...",
                    13.5,
                    ThemeText::Primary,
                    FontRole::Mono,
                    p,
                ),
                DebugReadout::ModsSummary,
            ));
            ledger_row(
                mods,
                "Package Actions",
                "Reload WASM rules or refresh server baseline",
                p,
                |r| {
                    spawn_debug_btn(
                        r,
                        "Hot Reload (F5)",
                        DebugAction::ReloadMods,
                        (),
                        ButtonVisual {
                            accent: true,
                            ..default()
                        },
                        p,
                    );
                    spawn_debug_btn(
                        r,
                        "Refresh View",
                        DebugAction::RefreshView,
                        (),
                        default(),
                        p,
                    );
                },
            );
        });
}

pub(crate) fn spawn_debug_tab(parent: &mut ChildSpawnerCommands, p: PaletteRgba) {
    parent
        .spawn((
            Node {
                display: Display::None,
                ..column(4)
            },
            PageSection::SettingsDebug,
        ))
        .with_children(|tab| {
            controls::spawn_master_and_overlays(tab, p);
            controls::spawn_sim_and_tools(tab, p);
        });
}
