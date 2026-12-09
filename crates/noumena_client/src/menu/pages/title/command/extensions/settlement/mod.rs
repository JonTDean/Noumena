//! Editorial 0px ruled-ledger Living Settlements drawer (People, Places, Production, Transit).

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use noumena_server::ServerMessage;

use crate::ServerMessages;
use crate::menu::pages::title::TitleState;
use crate::menu::settings::{FontRole, PaletteRgba, ThemeBg, ThemeBorder, ThemeText};
use crate::menu::widgets::{btn_shell, column, text_bundle};
use crate::menu::{MenuState, Page};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SettlementTab {
    #[default]
    People,
    Places,
    Production,
    Transit,
}

impl SettlementTab {
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::People => Self::Places,
            Self::Places => Self::Production,
            Self::Production => Self::Transit,
            Self::Transit => Self::People,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::People => "PEOPLE & COMMUNITY",
            Self::Places => "PLACES & ROOMS",
            Self::Production => "GOODS & WORKSHOPS",
            Self::Transit => "POWER & TRANSIT",
        }
    }
}

/// Live client mirror of v0.5 Living Settlements projections for keyboard-accessible drawers.
#[derive(Resource, Default, Clone, Debug)]
pub struct SettlementView {
    pub tick: u64,
    pub active_tab: SettlementTab,
    pub people_bytes: usize,
    pub places_bytes: usize,
    pub economy_bytes: usize,
    pub has_data: bool,
}

#[derive(Component)]
pub(crate) struct SettlementPanelRoot;

#[derive(Component)]
pub(crate) struct SettlementPanelTitle;

#[derive(Component)]
pub(crate) struct SettlementPanelBody;

pub(crate) fn receive_settlement_snapshot(
    messages: Res<ServerMessages>,
    mut view: ResMut<SettlementView>,
) {
    for msg in &messages.0 {
        match msg {
            ServerMessage::WorldReset { .. } => {
                *view = SettlementView::default();
            }
            ServerMessage::SettlementSnapshot(snap) => {
                view.tick = snap.tick;
                view.people_bytes = snap.people_bytes.as_ref().map_or(0, Vec::len);
                view.places_bytes = snap.places_bytes.as_ref().map_or(0, Vec::len);
                view.economy_bytes = snap.economy_bytes.as_ref().map_or(0, Vec::len);
                view.has_data = true;
            }
            _ => {}
        }
    }
}

pub(crate) fn spawn_settlement_panel(commands: &mut Commands, p: PaletteRgba) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(312),
                right: px(16),
                width: px(264),
                padding: px(10).all(),
                border: UiRect::new(px(1), px(1), px(2), px(1)),
                display: Display::None,
                ..column(5)
            },
            BackgroundColor(PaletteRgba::color(p.surface_hud)),
            BorderColor::all(PaletteRgba::color(p.border_strong)),
            ThemeBg::Hud,
            ThemeBorder::Strong,
            GlobalZIndex(3),
            SettlementPanelRoot,
        ))
        .with_children(|root| {
            root.spawn((
                text_bundle(
                    "SETTLEMENT // PEOPLE",
                    10.5,
                    ThemeText::Accent,
                    FontRole::Mono,
                    p,
                ),
                SettlementPanelTitle,
            ));
            root.spawn((
                text_bundle(
                    "Awaiting charter.",
                    11.0,
                    ThemeText::Primary,
                    FontRole::Mono,
                    p,
                ),
                SettlementPanelBody,
            ));
            let (shell, role) = btn_shell("Cycle Ledger [L]", default(), p);
            root.spawn(shell)
                .observe(cycle_settlement_tab)
                .with_children(|b| {
                    b.spawn((
                        text_bundle("Cycle Ledger [L]", 11.0, role, FontRole::Mono, p),
                        Pickable::IGNORE,
                    ));
                });
        });
}

fn cycle_settlement_tab(_: On<Activate>, mut view: ResMut<SettlementView>) {
    view.active_tab = view.active_tab.next();
}

pub(crate) fn sync_settlement_panel(
    title: Res<TitleState>,
    menu: Res<MenuState>,
    keys: Res<ButtonInput<KeyCode>>,
    mut view: ResMut<SettlementView>,
    mut roots: Query<&mut Node, With<SettlementPanelRoot>>,
    mut titles: Query<&mut Text, (With<SettlementPanelTitle>, Without<SettlementPanelBody>)>,
    mut bodies: Query<&mut Text, (With<SettlementPanelBody>, Without<SettlementPanelTitle>)>,
) {
    let show = !title.is_title() && menu.page == Page::Closed && view.has_data;
    for mut node in &mut roots {
        node.display = if show { Display::Flex } else { Display::None };
    }
    if !show {
        return;
    }
    if keys.just_pressed(KeyCode::KeyL) {
        view.active_tab = view.active_tab.next();
    }
    let heading = format!("SETTLEMENT // {}", view.active_tab.label());
    for mut t in &mut titles {
        t.0.clone_from(&heading);
    }
    let body = match view.active_tab {
        SettlementTab::People => format!(
            "TICK {} · PEOPLE {} B\nOrders prevail · Pinned 128-row ledger",
            view.tick, view.people_bytes
        ),
        SettlementTab::Places => format!(
            "TICK {} · PLACES {} B\nRooms, beds, shelter & habitability",
            view.tick, view.places_bytes
        ),
        SettlementTab::Production => format!(
            "TICK {} · ECONOMY {} B\nConserved lots, recipes & freshness",
            view.tick, view.economy_bytes
        ),
        SettlementTab::Transit => format!(
            "TICK {} · GRID & RAIL {} B\nPower allocation, roads & block leases",
            view.tick, view.economy_bytes
        ),
    };
    for mut t in &mut bodies {
        t.0.clone_from(&body);
    }
}
