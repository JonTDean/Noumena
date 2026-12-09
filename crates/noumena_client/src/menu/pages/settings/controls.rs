//! Camera and Simulation ruled field-ledger tabs inside Settings.

use bevy::prelude::*;

use super::tabs::spawn_stepper;
use super::{SettingsAction, SettingsReadout};
use crate::menu::pages::PageSection;
use crate::menu::settings::PaletteRgba;
use crate::menu::widgets::{ButtonVisual, column, ledger_header, ledger_row, spawn_settings_btn};

fn hidden_col(section: PageSection) -> (Node, PageSection) {
    (
        Node {
            display: Display::None,
            ..column(4)
        },
        section,
    )
}

pub(super) fn spawn_camera_tab(parent: &mut ChildSpawnerCommands, p: PaletteRgba) {
    parent
        .spawn(hidden_col(PageSection::SettingsCamera))
        .with_children(|tab| {
            ledger_header(tab, "NAVIGATION & INPUT", p);
            ledger_row(
                tab,
                "Camera Pan Velocity",
                "Tiles per second at 1.0x zoom",
                p,
                |r| {
                    spawn_stepper(
                        r,
                        ("Pan -", SettingsAction::PanDown),
                        SettingsReadout::PanSpeed,
                        ("Pan +", SettingsAction::PanUp),
                        p,
                    );
                },
            );
            ledger_row(
                tab,
                "Scroll Zoom",
                "Sensitivity and wheel direction",
                p,
                |r| {
                    spawn_stepper(
                        r,
                        ("Zoom -", SettingsAction::ZoomDown),
                        SettingsReadout::ZoomSensitivity,
                        ("Zoom +", SettingsAction::ZoomUp),
                        p,
                    );
                    spawn_settings_btn(
                        r,
                        "Invert Zoom",
                        SettingsAction::ToggleInvertZoom,
                        SettingsReadout::InvertZoom,
                        default(),
                        p,
                    );
                },
            );
        });
}

pub(super) fn spawn_sim_tab(parent: &mut ChildSpawnerCommands, p: PaletteRgba) {
    parent
        .spawn(hidden_col(PageSection::SettingsSim))
        .with_children(|tab| {
            ledger_header(tab, "SIMULATION PACING", p);
            ledger_row(
                tab,
                "Pause on Esc Menu",
                "Freeze ticks while the folio is open",
                p,
                |r| {
                    spawn_settings_btn(
                        r,
                        "Pause on Esc",
                        SettingsAction::TogglePauseOnMenu,
                        SettingsReadout::PauseOnMenu,
                        default(),
                        p,
                    );
                },
            );
            ledger_row(
                tab,
                "Restore Defaults",
                "Reset all preferences to defaults",
                p,
                |r| {
                    spawn_settings_btn(
                        r,
                        "Reset Defaults",
                        SettingsAction::ResetDefaults,
                        (),
                        ButtonVisual {
                            danger: true,
                            ..default()
                        },
                        p,
                    );
                },
            );
        });
}
