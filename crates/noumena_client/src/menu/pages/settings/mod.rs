//! Settings actions, readout sync, and editorial horizontal tab header.

mod controls;
mod tabs;

use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::PageSection;
use super::debug::spawn_debug_tab;
use crate::menu::settings::{
    ClientSettings, FontPairingId, FontRole, PaletteRgba, ThemeBorder, ThemeId, ThemeText,
};
use crate::menu::widgets::{ButtonVisual, column, row, spawn_settings_btn, text_bundle};
use crate::menu::{MenuState, SettingsTab};

#[derive(Component, Clone, Copy)]
pub(crate) enum SettingsAction {
    Tab(SettingsTab),
    Theme(ThemeId),
    Font(FontPairingId),
    ScaleDown,
    ScaleUp,
    CycleDensity,
    ToggleCursorInspector,
    ToggleControlsHint,
    ToggleFullscreen,
    ToggleVsync,
    PanDown,
    PanUp,
    ZoomDown,
    ZoomUp,
    ToggleInvertZoom,
    TogglePauseOnMenu,
    CycleLocale,
    CycleColorVision,
    CycleKeyPreset,
    ResetDefaults,
}

#[derive(Component, Clone, Copy)]
pub(crate) enum SettingsReadout {
    Theme,
    Font,
    Scale,
    Density,
    CursorInspector,
    ControlsHint,
    Fullscreen,
    Vsync,
    PanSpeed,
    ZoomSensitivity,
    InvertZoom,
    PauseOnMenu,
    Locale,
    ColorVision,
    KeyPreset,
}

pub(crate) fn activate_settings(
    event: On<Activate>,
    actions: Query<&SettingsAction>,
    mut menu: ResMut<MenuState>,
    mut settings: ResMut<ClientSettings>,
) {
    let Ok(&action) = actions.get(event.entity) else {
        return;
    };
    match action {
        SettingsAction::Tab(tab) => {
            menu.settings_tab = tab;
            return;
        }
        SettingsAction::Theme(id) => settings.theme = id,
        SettingsAction::Font(id) => settings.font_pairing = id,
        SettingsAction::ScaleDown => settings.ui_scale -= 0.1,
        SettingsAction::ScaleUp => settings.ui_scale += 0.1,
        SettingsAction::CycleDensity => settings.hud_density = settings.hud_density.next(),
        SettingsAction::ToggleCursorInspector => {
            settings.show_cursor_inspector = !settings.show_cursor_inspector;
        }
        SettingsAction::ToggleControlsHint => {
            settings.show_controls_hint = !settings.show_controls_hint;
        }
        SettingsAction::ToggleFullscreen => settings.fullscreen = !settings.fullscreen,
        SettingsAction::ToggleVsync => settings.vsync = !settings.vsync,
        SettingsAction::PanDown => settings.pan_speed -= 8.0,
        SettingsAction::PanUp => settings.pan_speed += 8.0,
        SettingsAction::ZoomDown => settings.zoom_sensitivity -= 0.25,
        SettingsAction::ZoomUp => settings.zoom_sensitivity += 0.25,
        SettingsAction::ToggleInvertZoom => settings.invert_zoom = !settings.invert_zoom,
        SettingsAction::TogglePauseOnMenu => settings.pause_on_menu = !settings.pause_on_menu,
        SettingsAction::CycleLocale => settings.locale = settings.locale.next(),
        SettingsAction::CycleColorVision => settings.color_vision = settings.color_vision.next(),
        SettingsAction::CycleKeyPreset => {
            let next = settings.key_bindings.preset.next();
            settings.key_bindings = crate::menu::settings::KeyBindings::for_preset(next);
        }
        SettingsAction::ResetDefaults => {
            *settings = ClientSettings::default();
            menu.notice = "Settings restored to defaults.".into();
        }
    }
    settings.clamp_ranges();
    settings.persist();
}

pub(crate) fn spawn_settings_page(parent: &mut ChildSpawnerCommands, p: PaletteRgba) {
    parent
        .spawn((
            Node {
                display: Display::None,
                ..column(12)
            },
            PageSection::Settings,
        ))
        .with_children(|page| {
            page.spawn(column(4)).with_children(|head| {
                head.spawn(text_bundle(
                    "INSTRUMENTATION & PREFERENCES",
                    11.0,
                    ThemeText::Accent,
                    FontRole::Mono,
                    p,
                ));
                head.spawn(text_bundle(
                    "SETTINGS",
                    26.0,
                    ThemeText::Primary,
                    FontRole::Display,
                    p,
                ));
            });
            page.spawn((
                Node {
                    width: percent(100),
                    padding: UiRect::bottom(px(8)),
                    border: UiRect::bottom(px(1)),
                    ..row(14)
                },
                BorderColor::all(PaletteRgba::color(p.border_strong)),
                ThemeBorder::Strong,
            ))
            .with_children(|r| {
                for (tab, label) in [
                    (SettingsTab::Display, "Display"),
                    (SettingsTab::Camera, "Camera"),
                    (SettingsTab::Simulation, "Simulation"),
                    (SettingsTab::Debug, "Debug"),
                ] {
                    spawn_settings_btn(
                        r,
                        label,
                        SettingsAction::Tab(tab),
                        (),
                        ButtonVisual {
                            ghost: true,
                            ..default()
                        },
                        p,
                    );
                }
            });
            tabs::spawn_display_tab(page, p);
            controls::spawn_camera_tab(page, p);
            controls::spawn_sim_tab(page, p);
            spawn_debug_tab(page, p);
        });
}

pub(crate) fn sync_settings_readouts(
    settings: Res<ClientSettings>,
    mut readouts: Query<(&SettingsReadout, &mut Text)>,
) {
    let on = |b: bool| if b { "On" } else { "Off" };
    for (kind, mut text) in &mut readouts {
        let next = match kind {
            SettingsReadout::Theme => format!("ACTIVE PALETTE // {}", settings.theme.name()),
            SettingsReadout::Font => {
                format!("ACTIVE TYPOGRAPHY // {}", settings.font_pairing.name())
            }
            SettingsReadout::Scale => format!("{}%", (settings.ui_scale * 100.0).round() as i32),
            SettingsReadout::Density => format!("HUD: {}", settings.hud_density.label()),
            SettingsReadout::CursorInspector => {
                format!("Inspector: {}", on(settings.show_cursor_inspector))
            }
            SettingsReadout::ControlsHint => {
                format!("Hints: {}", on(settings.show_controls_hint))
            }
            SettingsReadout::Fullscreen => format!("Fullscreen: {}", on(settings.fullscreen)),
            SettingsReadout::Vsync => format!("VSync: {}", on(settings.vsync)),
            SettingsReadout::PanSpeed => format!("{:.0} t/s", settings.pan_speed),
            SettingsReadout::ZoomSensitivity => format!("{:.2}x", settings.zoom_sensitivity),
            SettingsReadout::InvertZoom => format!("Invert: {}", on(settings.invert_zoom)),
            SettingsReadout::PauseOnMenu => format!("Pause: {}", on(settings.pause_on_menu)),
            SettingsReadout::Locale => format!("Lang: {}", settings.locale.label()),
            SettingsReadout::ColorVision => format!("Vision: {}", settings.color_vision.label()),
            SettingsReadout::KeyPreset => format!("Keys: {}", settings.key_bindings.preset.label()),
        };
        if text.0 != next {
            text.0 = next;
        }
    }
}
