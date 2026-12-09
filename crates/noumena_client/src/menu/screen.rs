//! HUD action bar, cursor tile inspector, Start Screen spawn, and live visibility sync.

use bevy::input_focus::InputFocus;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use noumena_sim::SimSpeed;

use super::actions::Action;
use super::debug::DebugState;
use super::pages::title::{TitleState, ui::spawn_title_screen};
use super::pages::world::{LoadSelectionText, format_save_entry};
use super::pages::{PageSection, spawn_modal_shell};
use super::settings::{
    ClientSettings, FontRole, PaletteRgba, ThemeBg, ThemeBorder, ThemeText, sync_button_fills,
};
use super::widgets::{ButtonVisual, row, spawn_nav_btn, text_bundle};
use super::{MenuState, Page, SettingsTab};
use crate::LatestServerStatus;

#[derive(Component)]
pub(super) enum ShellElement {
    HudBar,
    Scrim,
    Notice,
    InspectorBar,
    InspectorText,
}

pub(super) fn setup(mut commands: Commands, settings: Res<ClientSettings>) {
    let p = settings.palette();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(16),
                right: px(16),
                padding: UiRect::axes(px(10), px(6)),
                border: px(1).all(),
                ..row(6)
            },
            BackgroundColor(PaletteRgba::color(p.surface_hud)),
            BorderColor::all(PaletteRgba::color(p.border_strong)),
            ThemeBg::Hud,
            ThemeBorder::Strong,
            GlobalZIndex(2),
            ShellElement::HudBar,
        ))
        .with_children(|bar| {
            for (label, speed) in [
                ("||", SimSpeed::Paused),
                ("1x", SimSpeed::X1),
                ("2x", SimSpeed::X2),
                ("3x", SimSpeed::X3),
            ] {
                spawn_nav_btn(bar, label, Action::SetSpeed(speed), default(), p);
            }
            for (label, act) in [
                ("Z-", Action::LevelDelta(-1)),
                ("Z+", Action::LevelDelta(1)),
                ("Mods", Action::OpenMods),
                ("Settings", Action::OpenSettings),
            ] {
                spawn_nav_btn(bar, label, act, default(), p);
            }
            spawn_nav_btn(
                bar,
                "Menu (Esc)",
                Action::Toggle,
                ButtonVisual {
                    accent: true,
                    ..default()
                },
                p,
            );
        });

    spawn_title_screen(&mut commands, p);
    spawn_modal_shell(&mut commands, p, ShellElement::Scrim);

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: px(16),
                left: px(16),
                padding: UiRect::axes(px(12), px(7)),
                border: px(1).all(),
                display: Display::None,
                ..default()
            },
            BackgroundColor(PaletteRgba::color(p.surface_hud)),
            BorderColor::all(PaletteRgba::color(p.border_strong)),
            ThemeBg::Hud,
            ThemeBorder::Strong,
            GlobalZIndex(2),
            ShellElement::InspectorBar,
        ))
        .with_children(|bar| {
            bar.spawn((
                text_bundle("", 12.5, ThemeText::Primary, FontRole::Mono, p),
                ShellElement::InspectorText,
            ));
        });

    commands.spawn((
        text_bundle("", 14.0, ThemeText::Primary, FontRole::Body, p),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(16),
            right: px(16),
            max_width: percent(54),
            padding: px(10).all(),
            border: px(1).all(),
            display: Display::None,
            ..default()
        },
        BackgroundColor(PaletteRgba::color(p.surface_panel)),
        BorderColor::all(PaletteRgba::color(p.border_strong)),
        ThemeBg::Panel,
        ThemeBorder::Strong,
        GlobalZIndex(12),
        ShellElement::Notice,
    ));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update(
    menu: Res<MenuState>,
    title: Res<TitleState>,
    settings: Res<ClientSettings>,
    debug: Res<DebugState>,
    latest: Res<LatestServerStatus>,
    mut focus: ResMut<InputFocus>,
    mut shell: Query<(&ShellElement, &mut Node, Option<&mut Text>)>,
    mut sections: Query<(&PageSection, &mut Node), Without<ShellElement>>,
    mut load_sel: Query<&mut Text, (With<LoadSelectionText>, Without<ShellElement>)>,
    mut buttons: Query<(&ButtonVisual, &Hovered, Has<Pressed>, &mut BackgroundColor)>,
    mut last_page: Local<Page>,
) {
    sync_button_fills(settings.palette(), &mut buttons);
    if *last_page != menu.page {
        focus.clear();
        *last_page = menu.page;
    }
    for (section, mut node) in &mut sections {
        let visible = match section {
            PageSection::World => menu.page == Page::Main,
            PageSection::Load => menu.page == Page::Load,
            PageSection::Mods => menu.page == Page::Mods,
            PageSection::Settings => menu.page == Page::Settings,
            PageSection::SettingsDisplay => menu.settings_tab == SettingsTab::Display,
            PageSection::SettingsCamera => menu.settings_tab == SettingsTab::Camera,
            PageSection::SettingsSim => menu.settings_tab == SettingsTab::Simulation,
            PageSection::SettingsDebug => menu.settings_tab == SettingsTab::Debug,
            PageSection::ControlsHint => settings.show_controls_hint,
        };
        set_display(&mut node, visible);
    }
    if menu.is_changed() {
        for mut text in &mut load_sel {
            text.0 = match menu.files.get(menu.selected) {
                Some(path) => format_save_entry(menu.selected, menu.files.len(), path),
                None => "No saved worlds".into(),
            };
        }
    }
    let in_title = title.is_title();
    let inspector_line = debug.format_inspector(&settings, &latest);
    for (elem, mut node, text) in &mut shell {
        let visible = match elem {
            ShellElement::HudBar => !in_title,
            ShellElement::Scrim => menu.captures_input(),
            ShellElement::Notice => {
                if let Some(mut t) = text
                    && t.0 != menu.notice
                {
                    t.0.clone_from(&menu.notice);
                }
                !menu.notice.is_empty()
            }
            ShellElement::InspectorBar => {
                !in_title && !menu.captures_input() && !inspector_line.is_empty()
            }
            ShellElement::InspectorText => {
                if let Some(mut t) = text
                    && t.0 != inspector_line
                {
                    t.0.clone_from(&inspector_line);
                }
                true
            }
        };
        set_display(&mut node, visible);
    }
}

fn set_display(node: &mut Node, visible: bool) {
    let target = if visible {
        Display::Flex
    } else {
        Display::None
    };
    if node.display != target {
        node.display = target;
    }
}
