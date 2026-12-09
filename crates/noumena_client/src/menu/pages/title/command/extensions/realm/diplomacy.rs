//! Editorial 0px ruled-ledger Diplomacy & Conflict panel for v0.9 Factions & Raids.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use noumena_mod_sdk::{
    Coord,
    schema::factions::{
        FactionCommand, FactionRecord, RaidSummary, RelationRecord, Stance, TradeOffer,
    },
};
use noumena_server::{ClientMessage, ServerMessage};

use crate::menu::pages::title::TitleState;
use crate::menu::settings::{FontRole, PaletteRgba, ThemeBg, ThemeBorder, ThemeText};
use crate::menu::widgets::{btn_shell, column, row, text_bundle};
use crate::menu::{MenuState, Page};
use crate::{LocalServerHandle, ServerMessages};

/// Live client mirror of v0.9 factions, relations, trade offers, and active raids.
#[derive(Resource, Default, Clone, Debug)]
pub struct FactionsView {
    pub tick: u64,
    pub factions: Vec<FactionRecord>,
    pub relations: Vec<RelationRecord>,
    pub trades: Vec<TradeOffer>,
    pub raids: Vec<RaidSummary>,
}

#[derive(serde::Deserialize)]
struct FactionsWire {
    _initialized: bool,
    _next_offer_id: u64,
    _next_raid_id: u64,
    _next_unit_id: u64,
    factions: Vec<Vec<u8>>,
    relations: Vec<Vec<u8>>,
    trades: Vec<Vec<u8>>,
    raids: Vec<Vec<u8>>,
}

#[derive(Component)]
pub(crate) struct DiplomacyPanelRoot;

#[derive(Component)]
pub(crate) struct DiplomacyPanelBody;

#[derive(Component, Clone, Copy)]
enum DiplomacyAction {
    ProposeGuildTrade,
    RallyDefenders,
}

pub(crate) fn receive_factions_snapshot(
    messages: Res<ServerMessages>,
    mut view: ResMut<FactionsView>,
) {
    for msg in &messages.0 {
        match msg {
            ServerMessage::WorldReset { .. } => *view = FactionsView::default(),
            ServerMessage::FactionsSnapshot(snap) => {
                view.tick = snap.tick;
                if let Ok(w) = postcard::from_bytes::<FactionsWire>(&snap.state_bytes) {
                    view.factions = w
                        .factions
                        .iter()
                        .filter_map(|b| FactionRecord::decode(b).ok())
                        .collect();
                    view.relations = w
                        .relations
                        .iter()
                        .filter_map(|b| RelationRecord::decode(b).ok())
                        .collect();
                    view.trades = w
                        .trades
                        .iter()
                        .filter_map(|b| TradeOffer::decode(b).ok())
                        .collect();
                    view.raids = w
                        .raids
                        .iter()
                        .filter_map(|b| RaidSummary::decode(b).ok())
                        .collect();
                }
            }
            _ => {}
        }
    }
}

pub(crate) fn spawn_diplomacy_panel(commands: &mut Commands, p: PaletteRgba) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(16),
                top: px(320),
                width: px(280),
                padding: px(10).all(),
                border: px(1).all(),
                display: Display::None,
                ..column(6)
            },
            BackgroundColor(PaletteRgba::color(p.surface_hud)),
            BorderColor::all(PaletteRgba::color(p.border_strong)),
            ThemeBg::Hud,
            ThemeBorder::Strong,
            Hovered::default(),
            GlobalZIndex(3),
            DiplomacyPanelRoot,
        ))
        .with_children(|panel| {
            panel.spawn(text_bundle(
                "DIPLOMACY & CONFLICT",
                10.5,
                ThemeText::Accent,
                FontRole::Mono,
                p,
            ));
            panel.spawn((
                text_bundle("", 11.0, ThemeText::Primary, FontRole::Mono, p),
                DiplomacyPanelBody,
            ));
            panel.spawn(row(6)).with_children(|r| {
                for (lbl, act) in [
                    ("Trade Guild", DiplomacyAction::ProposeGuildTrade),
                    ("Rally Defense", DiplomacyAction::RallyDefenders),
                ] {
                    let (shell, role) = btn_shell(lbl, default(), p);
                    r.spawn((shell, act))
                        .observe(on_diplomacy_action)
                        .with_children(|b| {
                            b.spawn((
                                text_bundle(lbl, 11.0, role, FontRole::Mono, p),
                                Pickable::IGNORE,
                            ));
                        });
                }
            });
        });
}

fn on_diplomacy_action(
    event: On<Activate>,
    actions: Query<&DiplomacyAction>,
    server: Option<Res<LocalServerHandle>>,
) {
    let (Ok(&act), Some(server)) = (actions.get(event.entity), server) else {
        return;
    };
    let cmd = match act {
        DiplomacyAction::ProposeGuildTrade => FactionCommand::ProposeTrade {
            from_faction: 1,
            to_faction: 101,
            offer_item: 0,
            offer_qty: 4,
            want_item: 5,
            want_qty: 4,
        },
        DiplomacyAction::RallyDefenders => FactionCommand::RallyDefenders {
            faction_id: 1,
            target: Coord {
                x: 32,
                y: 32,
                z: 16,
            },
        },
    };
    let _ = server.send(ClientMessage::FactionCommand(cmd.encode()));
}

pub(crate) fn sync_diplomacy_panel(
    title: Res<TitleState>,
    menu: Res<MenuState>,
    view: Res<FactionsView>,
    mut root: Query<&mut Node, With<DiplomacyPanelRoot>>,
    mut body: Query<&mut Text, With<DiplomacyPanelBody>>,
) {
    let show = !title.is_title() && menu.page == Page::Closed && !view.factions.is_empty();
    let target = if show { Display::Flex } else { Display::None };
    for mut node in &mut root {
        if node.display != target {
            node.display = target;
        }
    }
    if !show {
        return;
    }
    let active_raids = view.raids.iter().filter(|r| r.active).count();
    let mut lines = Vec::with_capacity(view.factions.len() + 2);
    for f in view.factions.iter().take(4) {
        let stance = view
            .relations
            .iter()
            .find(|r| (r.a == 1 && r.b == f.id) || (r.b == 1 && r.a == f.id))
            .map_or(Stance::Neutral, |r| r.stance);
        lines.push(format!("{} · {} · W{}", f.name, stance.label(), f.wealth));
    }
    lines.push(format!(
        "Trades: {} · Active Raids: {active_raids}",
        view.trades.len()
    ));
    let summary = lines.join("\n");
    for mut txt in &mut body {
        if txt.0 != summary {
            txt.0 = summary.clone();
        }
    }
}
