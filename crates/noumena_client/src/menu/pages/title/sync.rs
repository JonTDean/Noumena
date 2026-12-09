//! Live visibility, save refresh, draft readouts, and Entering->InGame transition sync.

use bevy::prelude::*;
use noumena_server::ClientMessage;

use super::charter::SessionCharter;
use super::ui::{TitleElement, TitleReadout};
use super::{AppPhase, TitleState, TitleView};
use crate::LocalServerHandle;
use crate::menu::actions::seed_from_text;
use crate::menu::pages::world::format_save_entry;
use crate::menu::{MenuState, Page};

pub(crate) fn install_title_systems(app: &mut App) {
    app.init_resource::<SessionCharter>()
        .init_resource::<super::charter::site::ContinentPreview>()
        .init_resource::<super::charter::preview::CharacterPreviewState>()
        .init_resource::<super::command::CommandHudState>()
        .init_resource::<super::command::extensions::EventsView>()
        .init_resource::<super::command::extensions::realm::gate::WorldsView>()
        .init_resource::<super::command::extensions::realm::diplomacy::FactionsView>()
        .init_resource::<super::command::extensions::settlement::SettlementView>()
        .init_resource::<super::command::net::RemoteSession>()
        .add_systems(
            Update,
            (
                super::command::net::poll_remote_session,
                super::command::net::banner::sync_source_url_banner,
                sync_title_screen,
                super::charter::wizard::sync::sync_wizard,
                super::charter::site::sync_continent_preview,
                super::charter::preview::sync_character_preview,
                super::command::sync::command_hotkeys,
                super::command::world_input::drive_dual_mode_world,
                super::command::world_input::handle_world_clicks,
                super::command::sync::sync_command_huds,
                super::command::extensions::receive_events_snapshot,
                super::command::extensions::panel::sync_extension_panel,
                super::command::extensions::realm::gate::receive_worlds_snapshot,
                super::command::extensions::realm::gate::sync_gate_panel,
                super::command::extensions::realm::diplomacy::receive_factions_snapshot,
                super::command::extensions::realm::diplomacy::sync_diplomacy_panel,
                super::command::extensions::settlement::receive_settlement_snapshot,
                super::command::extensions::settlement::sync_settlement_panel,
                super::diorama::drive_diorama_camera,
            )
                .chain()
                .after(crate::LocalServerPoll)
                .after(crate::render::RenderReceipt)
                .before(crate::camera::CameraUpdate),
        )
        .add_systems(
            Update,
            (
                super::command::world_input::draw_colony_overlays,
                super::command::extensions::overlay::draw_event_overlays,
            )
                .run_if(resource_exists::<GizmoConfigStore>)
                .after(crate::render::RenderUpdate),
        );
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_title_screen(
    mut title: ResMut<TitleState>,
    mut charter: ResMut<SessionCharter>,
    mut menu: ResMut<MenuState>,
    server: Res<LocalServerHandle>,
    mut elements: Query<(&TitleElement, &mut Node)>,
    mut readouts: Query<(&TitleReadout, &mut Text)>,
    mut initialized: Local<bool>,
) {
    if !*initialized {
        *initialized = true;
        if title.is_title() {
            title.refresh_saves(&mut menu);
        }
    }

    // Complete Entering -> InGame once NewWorld / LoadWorld finishes without error.
    if title.is_title() && title.view == TitleView::Entering && menu.pending.is_none() {
        if menu.page == Page::Closed {
            title.phase = AppPhase::InGame;
            title.view = TitleView::Home;
            let _ = charter.pending_embark.take();
            if let Some(speed) = title.pending_speed.take() {
                let _ = server.send(ClientMessage::SetSpeed(speed));
            }
        } else {
            title.view = TitleView::Home;
            title.pending_speed = None;
            charter.pending_embark = None;
        }
    }

    let in_title = title.is_title();
    let modal_over_title = in_title && menu.captures_input();
    let show_home = in_title && title.view == TitleView::Home && !modal_over_title;
    let show_sheet = in_title && title.view != TitleView::Home && !modal_over_title;

    for (elem, mut node) in &mut elements {
        let visible = match elem {
            TitleElement::Veil => in_title,
            TitleElement::HomeColumn | TitleElement::SpecimenPlate => show_home,
            TitleElement::ContinueRow => show_home && title.latest_save.is_some(),
            TitleElement::SheetBackdrop => show_sheet,
            TitleElement::NewWorldSheet => show_sheet && title.view == TitleView::NewWorld,
            TitleElement::LoadSheet => show_sheet && title.view == TitleView::Load,
            TitleElement::EnteringSheet => show_sheet && title.view == TitleView::Entering,
            TitleElement::DeleteIdle => !title.confirm_delete && !menu.files.is_empty(),
            TitleElement::DeleteConfirm => title.confirm_delete && !menu.files.is_empty(),
        };
        let target = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != target {
            node.display = target;
        }
    }

    let seed = seed_from_text(&title.draft.word);
    let cfg = title.draft.world_config();
    let chunks = cfg.chunk_extent();
    for (kind, mut text) in &mut readouts {
        let next = match kind {
            TitleReadout::ContinueMeta => title
                .latest_save
                .as_ref()
                .map_or_else(String::new, |s| format!("{} · {} KB", s.name, s.size_kb)),
            TitleReadout::LoadCountMeta => format!("{} ARCHIVES", menu.files.len()),
            TitleReadout::VistaTitle => title
                .active_vista
                .map_or("SURVEYING WORLD", |v| v.kind.name())
                .to_uppercase(),
            TitleReadout::VistaCoords => title.active_vista.map_or_else(
                || "GENERATING CONTINENT...".into(),
                |v| format!("ELEV Z {}  ·  SEED {}", v.pos.z, v.seed),
            ),
            TitleReadout::DraftHash => format!("SEED WORD  //  XXH3-64 = {seed}"),
            TitleReadout::DraftExtent => format!(
                "EXTENT {}x{}x{} CHUNKS  ·  SURFACE Z {}  ·  PACE {:?}",
                chunks.x, chunks.y, chunks.z, cfg.surface_level, title.draft.start_speed
            ),
            TitleReadout::LoadSelection => match menu.files.get(menu.selected) {
                Some(path) => format_save_entry(menu.selected, menu.files.len(), path),
                None => "No archived worlds found.".into(),
            },
            TitleReadout::EnteringStatus => {
                if menu.notice.is_empty() {
                    "Streaming world chunks...".into()
                } else {
                    menu.notice.clone()
                }
            }
        };
        if text.0 != next {
            text.0 = next;
        }
    }
}
