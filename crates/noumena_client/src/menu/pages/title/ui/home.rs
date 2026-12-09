//! Unboxed Aristide-style Start Screen column and Maven/Colossal Specimen Plate.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

use super::{TitleElement, TitleReadout};
use crate::menu::actions::Action;
use crate::menu::pages::title::{TitleAction, activate_title};
use crate::menu::settings::{FontRole, PaletteRgba, ThemeBorder, ThemeText};
use crate::menu::widgets::{
    ButtonVisual, column, row, spawn_nav_btn, spawn_title_btn, text_bundle,
};

pub(super) fn spawn_home_column(commands: &mut Commands, p: PaletteRgba) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(44),
                top: px(56),
                bottom: px(40),
                width: px(410),
                max_width: percent(88),
                justify_content: JustifyContent::SpaceBetween,
                display: Display::None,
                ..column(20)
            },
            GlobalZIndex(6),
            TitleElement::HomeColumn,
        ))
        .with_children(|col| {
            col.spawn(column(12)).with_children(|top| {
                top.spawn(text_bundle(
                    "NOUMENA // WORLD ENGINE // REV 0.3.0",
                    11.0,
                    ThemeText::Muted,
                    FontRole::Mono,
                    p,
                ));
                top.spawn(text_bundle("NOUMENA", 46.0, ThemeText::Primary, FontRole::Display, p));
                top.spawn((
                    Node {
                        width: percent(100),
                        height: px(2),
                        border: UiRect::bottom(px(1)),
                        ..default()
                    },
                    BorderColor::all(PaletteRgba::color(p.accent)),
                    ThemeBorder::Accent,
                ));
                top.spawn(text_bundle(
                    "Worlds spoken from seed & stone. Deep strata, living biomes, and deterministic simulation.",
                    14.5,
                    ThemeText::Muted,
                    FontRole::Body,
                    p,
                ));
                top.spawn((
                    Node {
                        margin: UiRect::top(px(18)),
                        border: UiRect::top(px(1)),
                        ..column(0)
                    },
                    BorderColor::all(PaletteRgba::color(p.border)),
                    ThemeBorder::Subtle,
                ))
                .with_children(|nav| {
                    spawn_link(nav, "Continue", TitleAction::Continue, TitleElement::ContinueRow, TitleReadout::ContinueMeta, true, p);
                    spawn_link(nav, "New World", TitleAction::OpenNewWorld, (), (), false, p);
                    spawn_link(nav, "Load Chronicle", TitleAction::OpenLoad, (), TitleReadout::LoadCountMeta, false, p);
                    spawn_link(nav, "Mods & Packages", TitleAction::OpenMods, (), (), false, p);
                    spawn_link(nav, "Settings", TitleAction::OpenSettings, (), (), false, p);
                    spawn_nav_btn(nav, "Quit", Action::Quit, ButtonVisual { danger: true, ghost: true, ..default() }, p);
                });
            });
            col.spawn(text_bundle("LIVE RANDOMIZED BIOME DIORAMA", 11.0, ThemeText::Muted, FontRole::Mono, p));
        });
}

pub(super) fn spawn_specimen_plate(commands: &mut Commands, p: PaletteRgba) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(44),
                bottom: px(40),
                width: px(320),
                padding: UiRect::top(px(12)),
                border: UiRect::top(px(1)),
                display: Display::None,
                ..column(8)
            },
            BorderColor::all(PaletteRgba::color(p.border_strong)),
            ThemeBorder::Strong,
            GlobalZIndex(6),
            TitleElement::SpecimenPlate,
        ))
        .with_children(|plate| {
            plate.spawn(text_bundle(
                "LIVE DIORAMA",
                11.0,
                ThemeText::Accent,
                FontRole::Mono,
                p,
            ));
            plate.spawn((
                text_bundle(
                    "SURVEYING WORLD",
                    22.0,
                    ThemeText::Primary,
                    FontRole::Display,
                    p,
                ),
                TitleReadout::VistaTitle,
            ));
            plate.spawn((
                text_bundle("ELEV Z 40", 11.5, ThemeText::Muted, FontRole::Mono, p),
                TitleReadout::VistaCoords,
            ));
            plate.spawn(row(10)).with_children(|r| {
                spawn_title_btn(r, "New Vista", TitleAction::NewVista, default(), p);
                spawn_title_btn(
                    r,
                    "Enter This World",
                    TitleAction::PlayDiorama,
                    ButtonVisual {
                        accent: true,
                        ..default()
                    },
                    p,
                );
            });
        });
}

fn spawn_link<R: Bundle, M: Bundle>(
    parent: &mut ChildSpawnerCommands,
    caption: &'static str,
    action: TitleAction,
    row_tag: R,
    meta_tag: M,
    primary: bool,
    p: PaletteRgba,
) {
    let role = if primary {
        ThemeText::Accent
    } else {
        ThemeText::Primary
    };
    parent
        .spawn((
            Name::new(caption),
            action,
            ButtonVisual {
                ghost: true,
                ..default()
            },
            Button,
            Hovered::default(),
            Node {
                width: percent(100),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Baseline,
                padding: UiRect::axes(px(4), px(13)),
                border: UiRect::bottom(px(1)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(PaletteRgba::color(p.border)),
            ThemeBorder::Subtle,
            row_tag,
        ))
        .observe(activate_title)
        .with_children(|b| {
            b.spawn((
                text_bundle(caption, 21.0, role, FontRole::Display, p),
                Pickable::IGNORE,
            ));
            b.spawn((
                text_bundle("", 11.5, ThemeText::Muted, FontRole::Mono, p),
                meta_tag,
                Pickable::IGNORE,
            ));
        });
}
