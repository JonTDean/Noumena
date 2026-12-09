//! Start Screen UI entrypoint and element/readout markers.

mod home;
mod load_sheet;
mod sheets;

use bevy::prelude::*;

use crate::menu::settings::{PaletteRgba, ThemeBg};

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TitleElement {
    Veil,
    HomeColumn,
    ContinueRow,
    SpecimenPlate,
    SheetBackdrop,
    NewWorldSheet,
    LoadSheet,
    EnteringSheet,
    DeleteIdle,
    DeleteConfirm,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TitleReadout {
    ContinueMeta,
    LoadCountMeta,
    VistaTitle,
    VistaCoords,
    DraftHash,
    DraftExtent,
    LoadSelection,
    EnteringStatus,
}

pub(crate) fn spawn_title_screen(commands: &mut Commands, p: PaletteRgba) {
    commands.spawn((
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
        GlobalZIndex(4),
        TitleElement::Veil,
    ));
    home::spawn_home_column(commands, p);
    home::spawn_specimen_plate(commands, p);
    sheets::spawn_title_sheets(commands, p);
    super::command::avatar_hud::spawn_avatar_and_dossier(commands, p);
    super::command::colony_hud::spawn_colony_hud(commands, p);
    super::command::extensions::panel::spawn_extension_panel(commands, p);
    super::command::extensions::realm::gate::spawn_gate_panel(commands, p);
    super::command::extensions::realm::diplomacy::spawn_diplomacy_panel(commands, p);
    super::command::extensions::settlement::spawn_settlement_panel(commands, p);
    super::command::net::banner::spawn_source_url_banner(commands, p);
}
