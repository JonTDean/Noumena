//! Native UI for Start Screen, world management, mods, settings, and the debug suite.

pub mod actions;
pub mod debug;
mod pages;
mod screen;
pub mod settings;
mod widgets;

use std::path::PathBuf;

use bevy::gizmos::config::GizmoConfigStore;
use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use noumena_server::ClientMessage;
use noumena_sim::SimSpeed;

pub use pages::title::charter::site::{
    EmbarkSite, PREVIEW_SIZE, pick_embark_site, render_continent_rgba,
};
pub use pages::title::charter::{
    Calling, CharterFocus, ControlMode, FounderUnit, NewGameStep, PlayOrigin, SessionCharter,
    generate_roster,
};
pub use pages::title::command::{ArchitectTab, AvatarDrawer, CommandHudState, net::RemoteSession};
pub use pages::title::diorama::{VistaInfo, VistaKind, pick_random_vista};
pub use pages::title::{AppPhase, NewWorldDraft, TitleState, TitleView, WorldDepth, WorldScale};

use crate::camera::CameraUpdate;
use crate::render::RenderReceipt;
use crate::{LatestServerStatus, LocalServerHandle, LocalServerPoll};
use settings::ClientSettings;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        let initial_settings = ClientSettings::load_persisted();
        let in_title = app
            .world()
            .get_resource::<TitleState>()
            .is_some_and(TitleState::is_title);
        if !app.world().contains_resource::<TitleState>() {
            app.insert_resource(TitleState::for_phase(AppPhase::InGame));
        }
        let initial_page = if in_title { Page::Closed } else { Page::Main };
        app.init_resource::<InputFocus>()
            .insert_resource(MenuState {
                page: initial_page,
                ..default()
            })
            .insert_resource(initial_settings)
            .init_resource::<debug::DebugState>()
            .add_systems(Startup, (settings::init_fonts, screen::setup).chain())
            .add_systems(
                Update,
                (
                    pages::replies::receive_results,
                    debug::update_telemetry,
                    toggle_with_escape,
                    sync_pause_on_menu,
                    debug::actions::apply_mod_reload,
                    debug::overlay::update_hovered_tile,
                    settings::apply_settings,
                    pages::settings::sync_settings_readouts,
                    pages::debug::sync_debug_readouts,
                    screen::update,
                )
                    .chain()
                    .after(LocalServerPoll)
                    .after(RenderReceipt)
                    .before(CameraUpdate),
            );
        pages::title::sync::install_title_systems(app);
        app.add_systems(
            Update,
            debug::overlay::draw_debug_overlays
                .after(CameraUpdate)
                .run_if(resource_exists::<GizmoConfigStore>),
        );
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    Closed,
    #[default]
    Main,
    Load,
    Mods,
    Settings,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SettingsTab {
    #[default]
    Display,
    Camera,
    Simulation,
    Debug,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pending {
    New(u64),
    Save,
    Load { reset_accepted: bool },
}

#[derive(Resource, Default)]
pub struct MenuState {
    pub page: Page,
    pub settings_tab: SettingsTab,
    pub(crate) pending: Option<Pending>,
    pub notice: String,
    pub files: Vec<PathBuf>,
    pub selected: usize,
    pub(crate) progress: Option<(u32, u32)>,
    paused_by_menu: Option<SimSpeed>,
}

impl MenuState {
    #[must_use]
    pub fn captures_input(&self) -> bool {
        self.page != Page::Closed
    }

    pub fn toggle(&mut self) {
        self.page = if self.captures_input() {
            Page::Closed
        } else {
            Page::Main
        };
    }

    pub fn escape_step(&mut self) {
        match self.page {
            Page::Closed => self.page = Page::Main,
            Page::Settings if self.settings_tab == SettingsTab::Debug => {
                self.settings_tab = SettingsTab::Display;
            }
            Page::Load | Page::Mods | Page::Settings => self.page = Page::Main,
            Page::Main => self.page = Page::Closed,
        }
    }

    pub fn escape_with_title(&mut self, title: &mut TitleState) {
        if !title.is_title() {
            self.escape_step();
            return;
        }
        if self.page == Page::Settings && self.settings_tab == SettingsTab::Debug {
            self.settings_tab = SettingsTab::Display;
        } else if self.captures_input() {
            self.page = Page::Closed;
        } else if title.view != TitleView::Home && title.view != TitleView::Entering {
            title.confirm_delete = false;
            title.view = TitleView::Home;
        }
    }

    pub(crate) fn finish(&mut self, notice: String) {
        self.pending = None;
        self.notice = notice;
    }
}

fn toggle_with_escape(
    keys: Res<ButtonInput<KeyCode>>,
    mut menu: ResMut<MenuState>,
    mut title: ResMut<TitleState>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        menu.escape_with_title(&mut title);
    }
}

fn sync_pause_on_menu(
    settings: Res<ClientSettings>,
    latest: Res<LatestServerStatus>,
    server: Res<LocalServerHandle>,
    title: Res<TitleState>,
    mut menu: ResMut<MenuState>,
    mut was_open: Local<bool>,
) {
    if title.is_title() {
        return;
    }
    let open = menu.captures_input();
    if open == *was_open {
        return;
    }
    *was_open = open;
    if open && settings.pause_on_menu {
        if let Some(status) = latest.0
            && status.speed != SimSpeed::Paused
        {
            menu.paused_by_menu = Some(status.speed);
            let _ = server.send(ClientMessage::SetSpeed(SimSpeed::Paused));
        }
    } else if !open && let Some(prev) = menu.paused_by_menu.take() {
        let _ = server.send(ClientMessage::SetSpeed(prev));
    }
}

#[cfg(test)]
#[path = "../../tests/menu/load_replies.rs"]
mod load_replies;
