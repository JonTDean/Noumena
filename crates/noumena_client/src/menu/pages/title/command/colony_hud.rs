//! WC3 x RimWorld Colony Mode HUD: Colonist Roster bar, picture Architect drawers, and 3x3 Card.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use super::world_input::drawers::{Wc3BtnNode, spawn_colony_drawers, spawn_icon_btn};
use super::{ArchitectTab, CommandAction, WC3_COMMANDS, WC3_ICONS, spawn_cmd_btn};
use crate::menu::settings::{FontRole, PaletteRgba, ThemeBg, ThemeBorder, ThemeText};
use crate::menu::widgets::{column, row, text_bundle};
use crate::render::life::icons::IconId;

pub const MAX_ROSTER_CHIPS: usize = 5;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HudPart {
    Dossier,
    AvatarBar,
    AvatarDrawerBox,
    ColonyRoster,
    ColonyArchitect,
    ArchitectDrawerBox,
    ColonyWc3Card,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CommandReadout {
    DossierKicker,
    DossierName,
    DossierVitals,
    DossierSkills,
    ModeToggleLabel,
    RosterChip(usize),
}

#[derive(Component, Clone, Copy)]
pub(crate) struct RosterChipNode(pub usize);

#[derive(Component, Clone, Copy)]
pub(crate) struct ToolSlotNode(pub usize);

#[derive(Component, Clone, Copy)]
pub(crate) struct ArchitectTabBtn(pub ArchitectTab);

#[derive(Component)]
pub(crate) struct DossierPortraitImage;

pub(crate) fn spawn_colony_hud(commands: &mut Commands, p: PaletteRgba) {
    // Top-center RimWorld Colonist Roster bar + Focus Colony button.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(16),
                left: percent(50),
                margin: UiRect::left(px(-280)),
                padding: px(4).all(),
                border: px(1).all(),
                display: Display::None,
                ..row(4)
            },
            BackgroundColor(PaletteRgba::color(p.surface_hud)),
            BorderColor::all(PaletteRgba::color(p.border_strong)),
            ThemeBg::Hud,
            ThemeBorder::Strong,
            Hovered::default(),
            GlobalZIndex(3),
            HudPart::ColonyRoster,
        ))
        .with_children(|bar| {
            for i in 0..MAX_ROSTER_CHIPS {
                let (shell, role) = crate::menu::widgets::btn_shell("Founder", default(), p);
                bar.spawn((shell, CommandAction::SelectUnit(i), RosterChipNode(i)))
                    .observe(super::activate_command)
                    .with_children(|b| {
                        b.spawn((
                            text_bundle("", 11.5, role, FontRole::Mono, p),
                            CommandReadout::RosterChip(i),
                            Pickable::IGNORE,
                        ));
                    });
            }
            spawn_icon_btn(
                bar,
                IconId::FocusColony,
                "Colony",
                CommandAction::FocusColony,
                (),
                (),
                p,
            );
        });

    // Bottom-center RimWorld Architect strip + picture-backed clickable button drawer.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: px(16),
                left: percent(50),
                margin: UiRect::left(px(-270)),
                width: px(540),
                display: Display::None,
                ..column(6)
            },
            GlobalZIndex(3),
            Hovered::default(),
            HudPart::ColonyArchitect,
        ))
        .with_children(|wrap| {
            wrap.spawn((
                Node {
                    width: percent(100),
                    padding: px(8).all(),
                    border: px(1).all(),
                    display: Display::None,
                    ..column(6)
                },
                BackgroundColor(PaletteRgba::color(p.surface_hud)),
                BorderColor::all(PaletteRgba::color(p.border_strong)),
                ThemeBg::Hud,
                ThemeBorder::Strong,
                HudPart::ArchitectDrawerBox,
            ))
            .with_children(|dr| {
                spawn_colony_drawers(dr, p);
            });

            wrap.spawn((
                Node {
                    padding: px(4).all(),
                    border: px(1).all(),
                    justify_content: JustifyContent::Center,
                    ..row(4)
                },
                BackgroundColor(PaletteRgba::color(p.surface_hud)),
                BorderColor::all(PaletteRgba::color(p.border_strong)),
                ThemeBg::Hud,
                ThemeBorder::Strong,
            ))
            .with_children(|strip| {
                for tab in ArchitectTab::ALL {
                    let (shell, role) = crate::menu::widgets::btn_shell(tab.label(), default(), p);
                    strip
                        .spawn((
                            shell,
                            CommandAction::ToggleArchitectTab(tab),
                            ArchitectTabBtn(tab),
                        ))
                        .observe(super::activate_command)
                        .with_children(|b| {
                            b.spawn((
                                text_bundle(tab.label(), 12.0, role, FontRole::Mono, p),
                                Pickable::IGNORE,
                            ));
                        });
                }
            });
        });

    // Bottom-right Warcraft III 3x3 Command Card with picture buttons.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(16),
                bottom: px(16),
                width: px(312),
                padding: px(8).all(),
                border: UiRect::new(px(1), px(1), px(2), px(1)),
                display: Display::None,
                ..column(6)
            },
            BackgroundColor(PaletteRgba::color(p.surface_hud)),
            BorderColor::all(PaletteRgba::color(p.border_strong)),
            ThemeBg::Hud,
            ThemeBorder::Strong,
            Hovered::default(),
            GlobalZIndex(3),
            HudPart::ColonyWc3Card,
        ))
        .with_children(|card| {
            card.spawn(text_bundle(
                "COMMAND CARD // R-CLICK MOVE",
                10.5,
                ThemeText::Accent,
                FontRole::Mono,
                p,
            ));
            card.spawn(Node {
                display: Display::Grid,
                grid_template_columns: RepeatedGridTrack::flex(3, 1.0),
                column_gap: px(4),
                row_gap: px(4),
                ..default()
            })
            .with_children(|grid| {
                for (i, ((hk, lbl), icon)) in WC3_COMMANDS.into_iter().zip(WC3_ICONS).enumerate() {
                    let caption: &'static str = Box::leak(format!("[{hk}] {lbl}").into_boxed_str());
                    spawn_icon_btn(
                        grid,
                        icon,
                        caption,
                        CommandAction::IssueWc3Command(i),
                        (),
                        Wc3BtnNode(i),
                        p,
                    );
                }
            });
        });
    let _ = spawn_cmd_btn::<()>;
}
