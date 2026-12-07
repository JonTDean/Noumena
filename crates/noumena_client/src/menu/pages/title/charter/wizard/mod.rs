//! New Game 4-step wizard actions and markers.

pub(crate) mod shell;
mod steps;
pub(crate) mod sync;

use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::{Calling, CharterFocus, ControlMode, NewGameStep, PlayOrigin, SessionCharter};
use crate::menu::pages::title::{TitleState, TitleView};
use crate::menu::settings::{FontRole, PaletteRgba};
use crate::menu::widgets::{ButtonVisual, btn_shell, text_bundle};

#[derive(Component, Clone, Copy)]
pub enum CharterAction {
    Step(NewGameStep),
    NextStep,
    PrevStep,
    Origin(PlayOrigin),
    Focus(CharterFocus),
    CycleSite,
    RerollRoster,
    PrevFounder,
    NextFounder,
    SetCalling(Calling),
    DesignateHero,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WizardSection {
    Origin,
    FocusRow,
    WorldSite,
    Roster,
    Manifest,
    NextBtn,
    EmbarkBtn,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WizardReadout {
    OriginSummary,
    SiteTitle,
    SiteTelemetry,
    FounderHeader,
    FounderStats,
    ManifestOrigin,
    ManifestWorld,
    ManifestRoster,
}

pub(crate) fn activate_charter(
    event: On<Activate>,
    actions: Query<&CharterAction>,
    mut charter: ResMut<SessionCharter>,
    mut title: ResMut<TitleState>,
) {
    let Ok(&action) = actions.get(event.entity) else {
        return;
    };
    let word = title.draft.word.clone();
    let cfg = title.draft.world_config();
    match action {
        CharterAction::Step(step) => charter.step = step,
        CharterAction::NextStep => {
            charter.step = match (charter.step, charter.origin) {
                (NewGameStep::WorldSite, PlayOrigin::WorldSurvey) => NewGameStep::Manifest,
                (s, _) => s.next(),
            };
        }
        CharterAction::PrevStep => match charter.step.prev() {
            Some(NewGameStep::Roster) if charter.origin == PlayOrigin::WorldSurvey => {
                charter.step = NewGameStep::WorldSite;
            }
            Some(prev) => charter.step = prev,
            None => title.view = TitleView::Home,
        },
        CharterAction::Origin(origin) => {
            charter.origin = origin;
            charter.control_mode = match origin {
                PlayOrigin::LoneFounder => ControlMode::Avatar,
                PlayOrigin::ColonyCharter | PlayOrigin::WorldSurvey => ControlMode::Colony,
            };
            charter.rebuild_roster(&word);
        }
        CharterAction::Focus(focus) => {
            charter.focus = focus;
            charter.rebuild_roster(&word);
        }
        CharterAction::CycleSite => {
            charter.site_nonce = charter.site_nonce.wrapping_add(1);
            charter.refresh_embark_site(&word, &cfg);
        }
        CharterAction::RerollRoster => {
            charter.roster_nonce = charter.roster_nonce.wrapping_add(1);
            charter.rebuild_roster(&word);
        }
        CharterAction::PrevFounder => {
            let n = charter.roster.len();
            if n > 0 {
                charter.selected_idx = (charter.selected_idx + n - 1) % n;
            }
        }
        CharterAction::NextFounder => {
            let n = charter.roster.len();
            if n > 0 {
                charter.selected_idx = (charter.selected_idx + 1) % n;
            }
        }
        CharterAction::SetCalling(calling) => {
            let idx = charter.selected_idx;
            if let Some(unit) = charter.roster.get_mut(idx) {
                unit.calling = calling;
                super::roster::apply_calling_attire(&mut unit.appearance, calling);
            }
        }
        CharterAction::DesignateHero => {
            let idx = charter.selected_idx;
            for (i, unit) in charter.roster.iter_mut().enumerate() {
                unit.is_hero = i == idx;
            }
            charter.avatar_idx = idx;
        }
    }
}

pub(crate) fn spawn_charter_btn(
    parent: &mut ChildSpawnerCommands,
    caption: &'static str,
    action: CharterAction,
    visual: ButtonVisual,
    p: PaletteRgba,
) {
    let (shell, role) = btn_shell(caption, visual, p);
    parent
        .spawn((shell, action))
        .observe(activate_charter)
        .with_children(|b| {
            b.spawn((
                text_bundle(caption, 13.5, role, FontRole::Mono, p),
                Pickable::IGNORE,
            ));
        });
}
