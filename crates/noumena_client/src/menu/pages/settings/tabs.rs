//! Display & UI ruled field-ledger tab and shared stepper helper inside Settings.

use bevy::prelude::*;

use super::{SettingsAction, SettingsReadout};
use crate::menu::pages::PageSection;
use crate::menu::settings::{FontPairingId, FontRole, PaletteRgba, ThemeId, ThemeText};
use crate::menu::widgets::{column, ledger_header, ledger_row, spawn_settings_btn, text_bundle};

pub(super) fn spawn_stepper(
    r: &mut ChildSpawnerCommands,
    dec: (&'static str, SettingsAction),
    readout: SettingsReadout,
    inc: (&'static str, SettingsAction),
    p: PaletteRgba,
) {
    spawn_settings_btn(r, dec.0, dec.1, (), default(), p);
    r.spawn((
        text_bundle("", 13.5, ThemeText::Accent, FontRole::Mono, p),
        readout,
    ));
    spawn_settings_btn(r, inc.0, inc.1, (), default(), p);
}

pub(super) fn spawn_display_tab(parent: &mut ChildSpawnerCommands, p: PaletteRgba) {
    parent
        .spawn((column(4), PageSection::SettingsDisplay))
        .with_children(|tab| {
            ledger_header(tab, "ATMOSPHERE & TYPOGRAPHY", p);
            tab.spawn((
                text_bundle("", 11.5, ThemeText::Muted, FontRole::Mono, p),
                SettingsReadout::Theme,
            ));
            ledger_row(
                tab,
                "Color Palette",
                "Surface, ink & botanical accents",
                p,
                |r| {
                    for id in ThemeId::ALL {
                        spawn_settings_btn(
                            r,
                            id.name(),
                            SettingsAction::Theme(id),
                            (),
                            default(),
                            p,
                        );
                    }
                },
            );
            tab.spawn((
                text_bundle("", 11.5, ThemeText::Muted, FontRole::Mono, p),
                SettingsReadout::Font,
            ));
            ledger_row(
                tab,
                "Typographic Pairing",
                "Bundled SIL OFL-1.1 faces",
                p,
                |r| {
                    for id in FontPairingId::ALL {
                        spawn_settings_btn(
                            r,
                            id.name(),
                            SettingsAction::Font(id),
                            (),
                            default(),
                            p,
                        );
                    }
                },
            );
            ledger_header(tab, "ACCESSIBILITY & LANGUAGE", p);
            ledger_row(
                tab,
                "Locale, Vision & Keys",
                "Translations, colour-blind modes & key presets",
                p,
                |r| {
                    spawn_settings_btn(
                        r,
                        "Language",
                        SettingsAction::CycleLocale,
                        SettingsReadout::Locale,
                        default(),
                        p,
                    );
                    spawn_settings_btn(
                        r,
                        "Color Vision",
                        SettingsAction::CycleColorVision,
                        SettingsReadout::ColorVision,
                        default(),
                        p,
                    );
                    spawn_settings_btn(
                        r,
                        "Key Preset",
                        SettingsAction::CycleKeyPreset,
                        SettingsReadout::KeyPreset,
                        default(),
                        p,
                    );
                },
            );
            ledger_header(tab, "INTERFACE & DISPLAY", p);
            ledger_row(
                tab,
                "Scale & Density",
                "UI scale and HUD telemetry density",
                p,
                |r| {
                    spawn_stepper(
                        r,
                        ("Scale -", SettingsAction::ScaleDown),
                        SettingsReadout::Scale,
                        ("Scale +", SettingsAction::ScaleUp),
                        p,
                    );
                    spawn_settings_btn(
                        r,
                        "HUD",
                        SettingsAction::CycleDensity,
                        SettingsReadout::Density,
                        default(),
                        p,
                    );
                },
            );
            ledger_row(
                tab,
                "Viewport & Window",
                "Inspector, hints, fullscreen & VSync",
                p,
                |r| {
                    for (name, act, tag) in [
                        (
                            "Inspector",
                            SettingsAction::ToggleCursorInspector,
                            SettingsReadout::CursorInspector,
                        ),
                        (
                            "Hints",
                            SettingsAction::ToggleControlsHint,
                            SettingsReadout::ControlsHint,
                        ),
                        (
                            "Fullscreen",
                            SettingsAction::ToggleFullscreen,
                            SettingsReadout::Fullscreen,
                        ),
                        ("VSync", SettingsAction::ToggleVsync, SettingsReadout::Vsync),
                    ] {
                        spawn_settings_btn(r, name, act, tag, default(), p);
                    }
                },
            );
        });
}
