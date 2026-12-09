//! Editorial 0px ruled-ledger Gate & Atlas panel for v0.7 Many-worlds management.

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use noumena_mod_sdk::schema::worlds::{
    BackgroundWorldRecord, GateState, WorldCommand, decode_world_record, encode_world_command,
};
use noumena_server::{ClientMessage, ServerMessage};

use crate::menu::pages::title::TitleState;
use crate::menu::settings::{FontRole, PaletteRgba, ThemeBg, ThemeBorder, ThemeText};
use crate::menu::widgets::{btn_shell, column, text_bundle};
use crate::menu::{MenuState, Page};
use crate::{LocalServerHandle, ServerMessages};

/// Live client mirror of v0.7 Gate progression, discovered words, and living worlds.
#[derive(Resource, Default, Clone, Debug)]
pub struct WorldsView {
    pub tick: u64,
    pub gate_state: GateState,
    pub research_progress: u16,
    pub focused_world: u32,
    pub discovered_words: Vec<String>,
    pub worlds: Vec<BackgroundWorldRecord>,
}

#[derive(serde::Deserialize)]
struct AtlasMetaWire {
    gate_state: u8,
    research_progress: u16,
    _build_stone: u32,
    _build_ore: u32,
    focused_world: u32,
    _next_world_id: u32,
    discovered_words: Vec<String>,
}

#[derive(Component)]
pub(crate) struct GatePanelRoot;

#[derive(Component)]
pub(crate) struct GatePanelBody;

pub(crate) fn receive_worlds_snapshot(messages: Res<ServerMessages>, mut view: ResMut<WorldsView>) {
    for msg in &messages.0 {
        match msg {
            ServerMessage::WorldReset { .. } => {
                *view = WorldsView::default();
            }
            ServerMessage::WorldsSnapshot(snap) => {
                view.tick = snap.tick;
                if let Some(raw) = &snap.meta_bytes
                    && let Ok(meta) = postcard::from_bytes::<AtlasMetaWire>(raw)
                {
                    view.gate_state = GateState::from_u8(meta.gate_state).unwrap_or_default();
                    view.research_progress = meta.research_progress;
                    view.focused_world = meta.focused_world;
                    view.discovered_words = meta.discovered_words;
                }
                view.worlds = snap
                    .worlds
                    .iter()
                    .filter_map(|(_, raw)| decode_world_record(raw))
                    .collect();
                view.worlds.sort_by_key(|w| w.world_id);
            }
            _ => {}
        }
    }
}

pub(crate) fn spawn_gate_panel(commands: &mut Commands, p: PaletteRgba) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(164),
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
            GatePanelRoot,
        ))
        .with_children(|root| {
            root.spawn(text_bundle(
                "GATE // MANY WORLDS",
                10.5,
                ThemeText::Accent,
                FontRole::Mono,
                p,
            ));
            root.spawn((
                text_bundle("Gate dormant.", 11.0, ThemeText::Primary, FontRole::Mono, p),
                GatePanelBody,
            ));
            let (shell, role) = btn_shell("Advance Gate", default(), p);
            root.spawn(shell)
                .observe(activate_gate_step)
                .with_children(|b| {
                    b.spawn((
                        text_bundle("Advance Gate", 11.0, role, FontRole::Mono, p),
                        Pickable::IGNORE,
                    ));
                });
        });
}

fn activate_gate_step(
    _: On<Activate>,
    view: Res<WorldsView>,
    server: Option<Res<LocalServerHandle>>,
) {
    let Some(server) = server else { return };
    let cmd = match view.gate_state {
        GateState::Unresearched => WorldCommand::ResearchGate { progress: 100 },
        GateState::Researched | GateState::UnderConstruction => WorldCommand::BuildGate {
            stone_spent: 100,
            ore_spent: 40,
        },
        GateState::Active => {
            let words = if view.discovered_words.is_empty() {
                vec!["verdant".into(), "spire".into()]
            } else {
                view.discovered_words.iter().take(3).cloned().collect()
            };
            WorldCommand::OpenWorld { words }
        }
    };
    let _ = server.send(ClientMessage::WorldCommand(encode_world_command(&cmd)));
}

pub(crate) fn sync_gate_panel(
    title: Res<TitleState>,
    menu: Res<MenuState>,
    view: Res<WorldsView>,
    mut roots: Query<&mut Node, With<GatePanelRoot>>,
    mut bodies: Query<&mut Text, With<GatePanelBody>>,
) {
    let show = !title.is_title() && menu.page == Page::Closed && !view.worlds.is_empty();
    for mut node in &mut roots {
        node.display = if show { Display::Flex } else { Display::None };
    }
    if !show {
        return;
    }
    let mut lines = vec![format!(
        "GATE {} ({}%)  WORDS {}",
        view.gate_state.label().to_uppercase(),
        view.research_progress,
        view.discovered_words.len()
    )];
    for w in view.worlds.iter().take(4) {
        let marker = if w.focused { ">" } else { "·" };
        lines.push(format!(
            "{marker} #{} [{}] P:{} F:{} O:{}",
            w.world_id,
            w.words.join(" "),
            w.pawn_count,
            w.food_stock,
            w.ore_stock
        ));
    }
    let body = lines.join("\n");
    for mut text in &mut bodies {
        text.0.clone_from(&body);
    }
}
