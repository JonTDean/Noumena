//! Live application of theme tokens, bundled fonts, UI scale, and window flags.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::window::{MonitorSelection, PresentMode, PrimaryWindow, WindowMode};

use super::ClientSettings;
use super::theme::{PaletteRgba, UiFonts};
use crate::menu::widgets::ButtonVisual;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum ThemeBg {
    Scrim,
    Hud,
    Panel,
    Card,
    Field,
    AccentSoft,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum ThemeText {
    Primary,
    Muted,
    Accent,
    OnAccent,
    Positive,
    Danger,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum ThemeBorder {
    Subtle,
    Strong,
    Accent,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum FontRole {
    Display,
    Body,
    Mono,
}

pub(crate) fn init_fonts(mut commands: Commands, fonts: Option<ResMut<Assets<Font>>>) {
    let loaded = fonts
        .map(|mut assets| UiFonts::load_embedded(&mut assets))
        .unwrap_or_default();
    commands.insert_resource(loaded);
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn apply_settings(
    settings: Res<ClientSettings>,
    ui_fonts: Option<Res<UiFonts>>,
    mut ui_scale: Option<ResMut<UiScale>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut bgs: Query<(&ThemeBg, &mut BackgroundColor)>,
    mut texts: Query<(&ThemeText, &mut TextColor)>,
    mut borders: Query<(&ThemeBorder, &mut BorderColor)>,
    mut font_nodes: Query<(&FontRole, &mut TextFont)>,
    mut initialized: Local<bool>,
) {
    if !settings.is_changed() && *initialized {
        return;
    }
    *initialized = true;
    let p = settings.palette();
    if let Some(scale) = ui_scale.as_mut()
        && (scale.0 - settings.ui_scale).abs() > f32::EPSILON
    {
        scale.0 = settings.ui_scale;
    }
    apply_window(&settings, &mut windows);
    for (role, mut bg) in &mut bgs {
        let rgba = match role {
            ThemeBg::Scrim => p.scrim,
            ThemeBg::Hud => p.surface_hud,
            ThemeBg::Panel => p.surface_panel,
            ThemeBg::Card => p.surface_card,
            ThemeBg::Field => p.surface_field,
            ThemeBg::AccentSoft => p.accent_soft,
        };
        bg.set_if_neq(BackgroundColor(PaletteRgba::color(rgba)));
    }
    for (role, mut color) in &mut texts {
        let rgba = match role {
            ThemeText::Primary => p.ink_primary,
            ThemeText::Muted => p.ink_muted,
            ThemeText::Accent => p.accent,
            ThemeText::OnAccent => p.ink_on_accent,
            ThemeText::Positive => p.positive,
            ThemeText::Danger => p.danger,
        };
        color.set_if_neq(TextColor(PaletteRgba::color(rgba)));
    }
    for (role, mut border) in &mut borders {
        let rgba = match role {
            ThemeBorder::Subtle => p.border,
            ThemeBorder::Strong => p.border_strong,
            ThemeBorder::Accent => p.accent,
        };
        border.set_if_neq(BorderColor::all(PaletteRgba::color(rgba)));
    }
    if let Some(fonts) = ui_fonts {
        let set = fonts.for_pairing(settings.font_pairing);
        for (role, mut tf) in &mut font_nodes {
            let source = match role {
                FontRole::Display => &set.display,
                FontRole::Body => &set.body,
                FontRole::Mono => &set.mono,
            };
            if tf.font != *source {
                tf.font = source.clone();
            }
        }
    }
}

fn apply_window(settings: &ClientSettings, windows: &mut Query<&mut Window, With<PrimaryWindow>>) {
    let Ok(mut window) = windows.single_mut() else {
        return;
    };
    let mode = if settings.fullscreen {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    };
    if window.mode != mode {
        window.mode = mode;
    }
    let present = if settings.vsync {
        PresentMode::AutoVsync
    } else {
        PresentMode::AutoNoVsync
    };
    if window.present_mode != present {
        window.present_mode = present;
    }
}

pub(crate) fn sync_button_fills(
    p: PaletteRgba,
    buttons: &mut Query<(&ButtonVisual, &Hovered, Has<Pressed>, &mut BackgroundColor)>,
) {
    for (visual, hovered, pressed, mut fill) in buttons {
        let color = if visual.ghost {
            if pressed || hovered.0 {
                PaletteRgba::color(p.accent_soft)
            } else {
                Color::NONE
            }
        } else if visual.accent || visual.active {
            PaletteRgba::color(if hovered.0 { p.accent_hover } else { p.accent })
        } else if pressed {
            PaletteRgba::color(p.button_pressed)
        } else if hovered.0 {
            PaletteRgba::color(p.button_hover)
        } else {
            PaletteRgba::color(p.button)
        };
        fill.set_if_neq(BackgroundColor(color));
    }
}
