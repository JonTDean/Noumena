//! Start Screen userflow action dispatcher.

pub mod charter;
pub mod command;
pub mod diorama;
mod state;
pub(crate) mod sync;
pub(crate) mod ui;

use std::fs;

use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui_widgets::Activate;
use noumena_server::ClientMessage;
use noumena_sim::SimSpeed;

pub use state::{AppPhase, NewWorldDraft, TitleState, TitleView, WorldDepth, WorldScale};

use crate::LocalServerHandle;
use crate::menu::actions::{Field, seed_from_text};
use crate::menu::{MenuState, Page, Pending, SettingsTab};
use state::WORLD_WORDS;

#[derive(Component, Clone, Copy)]
pub enum TitleAction {
    Continue,
    OpenNewWorld,
    OpenLoad,
    OpenMods,
    OpenSettings,
    BackHome,
    WeaveWord,
    SetScale(WorldScale),
    SetDepth(WorldDepth),
    SetStartSpeed(SimSpeed),
    GenerateWorld,
    PlayDiorama,
    NewVista,
    ArmDelete,
    ConfirmDelete,
    CancelDelete,
    ReturnToTitle,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn activate_title(
    event: On<Activate>,
    actions: Query<&TitleAction>,
    mut fields: Query<(&Field, &mut EditableText)>,
    mut title: ResMut<TitleState>,
    mut charter: ResMut<charter::SessionCharter>,
    mut menu: ResMut<MenuState>,
    accepted: Option<Res<crate::render::AcceptedWorld>>,
    server: Res<LocalServerHandle>,
) {
    let Ok(&action) = actions.get(event.entity) else {
        return;
    };
    match action {
        TitleAction::Continue => {
            if let Some(save) = title.latest_save.clone()
                && server.send(ClientMessage::Load(save.path)).is_ok()
            {
                menu.pending = Some(Pending::Load {
                    reset_accepted: false,
                });
                menu.notice = format!("Loading {}...", save.name);
                title.view = TitleView::Entering;
            }
        }
        TitleAction::OpenNewWorld => {
            menu.page = Page::Closed;
            title.view = TitleView::NewWorld;
            charter.step = charter::NewGameStep::Origin;
            let cfg = title.draft.world_config();
            charter.refresh_embark_site(&title.draft.word, &cfg);
            charter.rebuild_roster(&title.draft.word);
        }
        TitleAction::OpenLoad => {
            menu.page = Page::Closed;
            title.confirm_delete = false;
            title.refresh_saves(&mut menu);
            title.view = TitleView::Load;
        }
        TitleAction::OpenMods => {
            title.view = TitleView::Home;
            menu.page = Page::Mods;
        }
        TitleAction::OpenSettings => {
            title.view = TitleView::Home;
            menu.page = Page::Settings;
            menu.settings_tab = SettingsTab::Display;
        }
        TitleAction::BackHome => {
            title.confirm_delete = false;
            title.view = TitleView::Home;
            menu.page = Page::Closed;
        }
        TitleAction::WeaveWord => {
            title.draft.word_index = (title.draft.word_index + 1) % WORLD_WORDS.len();
            title.draft.word = WORLD_WORDS[title.draft.word_index].to_owned();
            for (field, mut edit) in &mut fields {
                if *field == Field::TitleSeed {
                    *edit = EditableText {
                        max_characters: Some(128),
                        ..EditableText::new(title.draft.word.clone())
                    };
                }
            }
            let cfg = title.draft.world_config();
            charter.refresh_embark_site(&title.draft.word, &cfg);
            charter.rebuild_roster(&title.draft.word);
        }
        TitleAction::SetScale(scale) => {
            title.draft.scale = scale;
            let cfg = title.draft.world_config();
            charter.refresh_embark_site(&title.draft.word, &cfg);
        }
        TitleAction::SetDepth(depth) => {
            title.draft.depth = depth;
            let cfg = title.draft.world_config();
            charter.refresh_embark_site(&title.draft.word, &cfg);
        }
        TitleAction::SetStartSpeed(speed) => title.draft.start_speed = speed,
        TitleAction::GenerateWorld => {
            let text = fields
                .iter()
                .find_map(|(f, e)| (*f == Field::TitleSeed).then(|| e.value().to_string()))
                .unwrap_or_else(|| title.draft.word.clone());
            let word = if text.trim().is_empty() {
                title.draft.word.clone()
            } else {
                text
            };
            title.draft.word = word.clone();
            let seed = seed_from_text(&word);
            let config = title.draft.world_config();
            charter.pending_embark = charter.embark_site.map(|s| s.pos);
            charter.control_mode = match charter.origin {
                charter::PlayOrigin::LoneFounder => charter::ControlMode::Avatar,
                charter::PlayOrigin::ColonyCharter | charter::PlayOrigin::WorldSurvey => {
                    charter::ControlMode::Colony
                }
            };
            let msg = charter::roster::build_embark_message(&charter, seed, config);
            if server.send(msg).is_ok() {
                menu.pending = Some(Pending::New(seed));
                menu.notice = format!("Weaving \"{word}\"...");
                title.pending_speed = Some(title.draft.start_speed);
                title.view = TitleView::Entering;
            }
        }
        TitleAction::PlayDiorama => {
            let (_seed, msg) =
                diorama::prepare_diorama_embark(&mut title, &mut charter, accepted.as_deref());
            let _ = server.send(msg);
            let _ = server.send(ClientMessage::SetSpeed(SimSpeed::X1));
            title.phase = AppPhase::InGame;
            title.view = TitleView::Home;
            menu.page = Page::Closed;
            menu.notice = "Avatar Mode active — click map to move & act.".into();
        }
        TitleAction::NewVista => {
            title.vista_nonce = title.vista_nonce.wrapping_add(1);
            title.vista_dirty = true;
        }
        TitleAction::ArmDelete => title.confirm_delete = true,
        TitleAction::CancelDelete => title.confirm_delete = false,
        TitleAction::ConfirmDelete => {
            if let Some(path) = menu.files.get(menu.selected).cloned() {
                let _ = fs::remove_file(&path);
                title.confirm_delete = false;
                title.refresh_saves(&mut menu);
                menu.notice = "Archive deleted.".into();
            }
        }
        TitleAction::ReturnToTitle => {
            title.phase = AppPhase::Title;
            title.view = TitleView::Home;
            title.vista_nonce = title.vista_nonce.wrapping_add(1);
            title.vista_dirty = true;
            title.refresh_saves(&mut menu);
            menu.page = Page::Closed;
            menu.notice.clear();
        }
    }
}
