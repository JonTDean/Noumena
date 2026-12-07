//! World Genesis and live Continent Embark Site picker step.

use bevy::prelude::*;
use noumena_sim::SimSpeed;

use crate::menu::actions::Field;
use crate::menu::pages::title::charter::site::ContinentPreviewImage;
use crate::menu::pages::title::charter::wizard::{
    CharterAction, WizardReadout, WizardSection, spawn_charter_btn,
};
use crate::menu::pages::title::ui::TitleReadout;
use crate::menu::pages::title::{TitleAction, WorldDepth, WorldScale};
use crate::menu::settings::{FontRole, PaletteRgba, ThemeBg, ThemeBorder, ThemeText};
use crate::menu::widgets::{
    ButtonVisual, column, ledger_header, ledger_row, row, spawn_input, spawn_title_btn, text_bundle,
};

pub(in crate::menu::pages::title::charter::wizard) fn spawn_world_step(
    s: &mut ChildSpawnerCommands,
    p: PaletteRgba,
) {
    s.spawn((
        Node {
            display: Display::None,
            ..column(10)
        },
        WizardSection::WorldSite,
    ))
    .with_children(|w| {
        ledger_header(w, "WORLD GENESIS & EMBARK SITE", p);
        w.spawn((
            text_bundle("", 11.5, ThemeText::Muted, FontRole::Mono, p),
            TitleReadout::DraftHash,
        ));
        spawn_input(w, "Title seed", Field::TitleSeed, "verdanthallow", p);
        w.spawn(row(10)).with_children(|r| {
            spawn_title_btn(r, "Weave Word", TitleAction::WeaveWord, default(), p);
            spawn_charter_btn(
                r,
                "Cycle Embark Site",
                CharterAction::CycleSite,
                ButtonVisual {
                    accent: true,
                    ..default()
                },
                p,
            );
        });
        w.spawn((
            Node {
                padding: px(10).all(),
                border: px(1).all(),
                ..row(16)
            },
            BackgroundColor(PaletteRgba::color(p.surface_field)),
            BorderColor::all(PaletteRgba::color(p.border_strong)),
            ThemeBg::Field,
            ThemeBorder::Strong,
        ))
        .with_children(|box_el| {
            box_el.spawn((
                ImageNode::default(),
                Node {
                    width: px(140),
                    height: px(140),
                    ..default()
                },
                ContinentPreviewImage,
            ));
            box_el.spawn(column(6)).with_children(|info| {
                info.spawn(text_bundle(
                    "EMBARK SITE",
                    11.0,
                    ThemeText::Accent,
                    FontRole::Mono,
                    p,
                ));
                info.spawn((
                    text_bundle("", 20.0, ThemeText::Primary, FontRole::Display, p),
                    WizardReadout::SiteTitle,
                ));
                info.spawn((
                    text_bundle("", 12.0, ThemeText::Muted, FontRole::Mono, p),
                    WizardReadout::SiteTelemetry,
                ));
                info.spawn((
                    text_bundle("", 11.5, ThemeText::Muted, FontRole::Mono, p),
                    TitleReadout::DraftExtent,
                ));
            });
        });
        ledger_row(w, "Continental Footprint", "Horizontal tile span", p, |r| {
            for (l, sc) in [
                ("512x512", WorldScale::Pocket),
                ("2048x2048", WorldScale::Valley),
                ("4096x4096", WorldScale::Continent),
            ] {
                spawn_title_btn(r, l, TitleAction::SetScale(sc), default(), p);
            }
        });
        ledger_row(
            w,
            "Strata Depth & Pace",
            "Vertical Z levels and initial speed",
            p,
            |r| {
                for (l, dp) in [
                    ("32 Z", WorldDepth::Shallow),
                    ("64 Z", WorldDepth::Standard),
                    ("96 Z", WorldDepth::Deep),
                ] {
                    spawn_title_btn(r, l, TitleAction::SetDepth(dp), default(), p);
                }
                spawn_title_btn(
                    r,
                    "1x Living",
                    TitleAction::SetStartSpeed(SimSpeed::X1),
                    default(),
                    p,
                );
                spawn_title_btn(
                    r,
                    "Paused",
                    TitleAction::SetStartSpeed(SimSpeed::Paused),
                    default(),
                    p,
                );
            },
        );
    });
}
