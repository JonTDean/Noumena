//! Origin step and step sub-module index for the New Game wizard.

pub(super) mod roster;
pub(super) mod world;

use bevy::prelude::*;

use crate::menu::pages::title::charter::wizard::{
    CharterAction, WizardReadout, WizardSection, spawn_charter_btn,
};
use crate::menu::pages::title::charter::{CharterFocus, PlayOrigin};
use crate::menu::settings::{FontRole, PaletteRgba, ThemeText};
use crate::menu::widgets::{column, ledger_header, ledger_row, text_bundle};

pub(in crate::menu::pages::title::charter::wizard) fn spawn_origin_step(
    s: &mut ChildSpawnerCommands,
    p: PaletteRgba,
) {
    s.spawn((column(8), WizardSection::Origin))
        .with_children(|o| {
            ledger_header(o, "CHOOSE YOUR CALLING", p);
            o.spawn((
                text_bundle("", 11.5, ThemeText::Accent, FontRole::Mono, p),
                WizardReadout::OriginSummary,
            ));
            ledger_row(
                o,
                "Playstyle Origin",
                "Control 1 Hero directly or command a founding company",
                p,
                |r| {
                    spawn_charter_btn(
                        r,
                        "Lone Founder (1 Hero)",
                        CharterAction::Origin(PlayOrigin::LoneFounder),
                        default(),
                        p,
                    );
                    spawn_charter_btn(
                        r,
                        "Colony Charter",
                        CharterAction::Origin(PlayOrigin::ColonyCharter),
                        default(),
                        p,
                    );
                    spawn_charter_btn(
                        r,
                        "World Survey",
                        CharterAction::Origin(PlayOrigin::WorldSurvey),
                        default(),
                        p,
                    );
                },
            );
            o.spawn((
                Node {
                    display: Display::None,
                    ..column(4)
                },
                WizardSection::FocusRow,
            ))
            .with_children(|f| {
                ledger_row(
                    f,
                    "Charter Focus",
                    "Initial company size and specialization",
                    p,
                    |r| {
                        spawn_charter_btn(
                            r,
                            "Vanguard (4)",
                            CharterAction::Focus(CharterFocus::SettlersVanguard),
                            default(),
                            p,
                        );
                        spawn_charter_btn(
                            r,
                            "Deep Delvers (3)",
                            CharterAction::Focus(CharterFocus::DeepDelvers),
                            default(),
                            p,
                        );
                        spawn_charter_btn(
                            r,
                            "Outpost (5)",
                            CharterAction::Focus(CharterFocus::AutomatedOutpost),
                            default(),
                            p,
                        );
                    },
                );
            });
        });
}
