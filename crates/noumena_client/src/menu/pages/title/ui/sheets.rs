//! Slide-in architectural folio sheet backdrop wiring New Game wizard, Load, and Entering.

use bevy::prelude::*;

use super::TitleElement;
use super::load_sheet::{spawn_entering_sheet, spawn_load_sheet};
use crate::menu::pages::title::charter::wizard::shell::spawn_new_game_wizard;
use crate::menu::settings::{PaletteRgba, ThemeBg, ThemeBorder};
use crate::menu::widgets::column;

pub(super) fn spawn_title_sheets(commands: &mut Commands, p: PaletteRgba) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                display: Display::None,
                ..default()
            },
            BackgroundColor(PaletteRgba::color(p.scrim)),
            ThemeBg::Scrim,
            GlobalZIndex(8),
            TitleElement::SheetBackdrop,
        ))
        .with_children(|bg| {
            spawn_new_game_wizard(bg, p);
            spawn_load_sheet(bg, p);
            spawn_entering_sheet(bg, p);
        });
}

pub(super) fn sheet_frame(p: PaletteRgba, tag: TitleElement) -> impl Bundle {
    (
        Node {
            width: px(660),
            max_width: percent(94),
            height: percent(100),
            padding: px(32).all(),
            border: UiRect::right(px(1)),
            overflow: Overflow::scroll_y(),
            display: Display::None,
            ..column(14)
        },
        BackgroundColor(PaletteRgba::color(p.surface_panel)),
        BorderColor::all(PaletteRgba::color(p.border_strong)),
        ThemeBg::Panel,
        ThemeBorder::Strong,
        tag,
    )
}
