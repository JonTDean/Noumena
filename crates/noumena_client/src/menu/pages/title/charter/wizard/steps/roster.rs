//! Roster customization and Expedition Manifest steps for the New Game wizard.

use bevy::prelude::*;

use crate::menu::pages::title::charter::Calling;
use crate::menu::pages::title::charter::wizard::{
    CharterAction, WizardReadout, WizardSection, spawn_charter_btn,
};
use crate::menu::settings::{FontRole, PaletteRgba, ThemeText};
use crate::menu::widgets::{column, ledger_header, ledger_row, text_bundle};

pub(in crate::menu::pages::title::charter::wizard) fn spawn_roster_step(
    s: &mut ChildSpawnerCommands,
    p: PaletteRgba,
) {
    s.spawn((
        Node {
            display: Display::None,
            ..column(10)
        },
        WizardSection::Roster,
    ))
    .with_children(|r| {
        ledger_header(r, "FOUNDING ROSTER", p);
        r.spawn((
            text_bundle("", 18.0, ThemeText::Primary, FontRole::Display, p),
            WizardReadout::FounderHeader,
        ));
        r.spawn((
            text_bundle("", 12.5, ThemeText::Muted, FontRole::Mono, p),
            WizardReadout::FounderStats,
        ));
        ledger_row(
            r,
            "Select & Customize",
            "Navigate founders, reroll traits, or designate Hero",
            p,
            |c| {
                spawn_charter_btn(c, "Prev Founder", CharterAction::PrevFounder, default(), p);
                spawn_charter_btn(c, "Next Founder", CharterAction::NextFounder, default(), p);
                spawn_charter_btn(
                    c,
                    "Designate Hero",
                    CharterAction::DesignateHero,
                    default(),
                    p,
                );
                spawn_charter_btn(
                    c,
                    "Reroll Roster",
                    CharterAction::RerollRoster,
                    default(),
                    p,
                );
            },
        );
        ledger_row(
            r,
            "Calling",
            "Specialization and starter affinity",
            p,
            |c| {
                for calling in Calling::ALL {
                    spawn_charter_btn(
                        c,
                        calling.label(),
                        CharterAction::SetCalling(calling),
                        default(),
                        p,
                    );
                }
            },
        );
    });
}

pub(in crate::menu::pages::title::charter::wizard) fn spawn_manifest_step(
    s: &mut ChildSpawnerCommands,
    p: PaletteRgba,
) {
    s.spawn((
        Node {
            display: Display::None,
            ..column(10)
        },
        WizardSection::Manifest,
    ))
    .with_children(|m| {
        ledger_header(m, "EXPEDITION MANIFEST", p);
        ledger_row(
            m,
            "Origin & Control",
            "Toggle Avatar and Colony Mode anytime with Tab",
            p,
            |c| {
                c.spawn((
                    text_bundle("", 12.5, ThemeText::Accent, FontRole::Mono, p),
                    WizardReadout::ManifestOrigin,
                ));
            },
        );
        ledger_row(
            m,
            "World & Embark Site",
            "Seed word, dimensions & chosen biome",
            p,
            |c| {
                c.spawn((
                    text_bundle("", 12.5, ThemeText::Primary, FontRole::Mono, p),
                    WizardReadout::ManifestWorld,
                ));
            },
        );
        ledger_row(
            m,
            "Founding Roster",
            "Active hero and starting colonists",
            p,
            |c| {
                c.spawn((
                    text_bundle("", 12.5, ThemeText::Primary, FontRole::Mono, p),
                    WizardReadout::ManifestRoster,
                ));
            },
        );
    });
}
