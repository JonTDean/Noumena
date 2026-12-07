//! Architectural 0px editorial buttons, layout primitives, and themed text bundles.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

use super::actions::{Action, activate};
use super::debug::actions::{DebugAction, activate_debug};
use super::pages::settings::{SettingsAction, activate_settings};
use super::pages::title::{TitleAction, activate_title};
pub(super) use super::settings::ledger::{ledger_header, ledger_row, spawn_input};
use super::settings::{FontRole, PaletteRgba, ThemeBorder, ThemeText};

#[derive(Component, Clone, Copy, Default)]
pub(crate) struct ButtonVisual {
    pub active: bool,
    pub accent: bool,
    pub danger: bool,
    pub ghost: bool,
}

pub(crate) fn column(gap_px: u32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap_px),
        ..default()
    }
}

pub(crate) fn row(gap_px: u32) -> Node {
    Node {
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: px(gap_px),
        row_gap: px(gap_px),
        flex_wrap: FlexWrap::Wrap,
        ..default()
    }
}

pub(crate) fn text_bundle(
    text: &str,
    size: f32,
    role: ThemeText,
    font_role: FontRole,
    p: PaletteRgba,
) -> impl Bundle {
    let color = match role {
        ThemeText::Primary => p.ink_primary,
        ThemeText::Muted => p.ink_muted,
        ThemeText::Accent => p.accent,
        ThemeText::OnAccent => p.ink_on_accent,
        ThemeText::Positive => p.positive,
        ThemeText::Danger => p.danger,
    };
    (
        Text::new(text),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(PaletteRgba::color(color)),
        role,
        font_role,
    )
}

pub(crate) fn btn_shell(
    caption: &'static str,
    visual: ButtonVisual,
    p: PaletteRgba,
) -> (impl Bundle, ThemeText) {
    let text_role = if visual.accent {
        ThemeText::OnAccent
    } else if visual.danger {
        ThemeText::Danger
    } else {
        ThemeText::Primary
    };
    let border = if visual.ghost {
        UiRect::bottom(px(1))
    } else {
        px(1).all()
    };
    let padding = if visual.ghost {
        UiRect::axes(px(4), px(10))
    } else {
        UiRect::axes(px(10), px(6))
    };
    let bg = if visual.ghost {
        Color::NONE
    } else {
        PaletteRgba::color(p.button)
    };
    (
        (
            Name::new(caption),
            visual,
            Button,
            Hovered::default(),
            Node {
                padding,
                border,
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(PaletteRgba::color(p.border)),
            ThemeBorder::Subtle,
        ),
        text_role,
    )
}

pub(super) fn spawn_nav_btn(
    parent: &mut ChildSpawnerCommands,
    caption: &'static str,
    action: Action,
    visual: ButtonVisual,
    p: PaletteRgba,
) {
    let (shell, role) = btn_shell(caption, visual, p);
    let font = if visual.ghost {
        FontRole::Display
    } else {
        FontRole::Body
    };
    parent
        .spawn((shell, action))
        .observe(activate)
        .with_children(|b| {
            b.spawn((text_bundle(caption, 14.5, role, font, p), Pickable::IGNORE));
        });
}

pub(super) fn spawn_settings_btn<T: Bundle>(
    parent: &mut ChildSpawnerCommands,
    caption: &'static str,
    action: SettingsAction,
    tag: T,
    visual: ButtonVisual,
    p: PaletteRgba,
) {
    let (shell, role) = btn_shell(caption, visual, p);
    parent
        .spawn((shell, action))
        .observe(activate_settings)
        .with_children(|b| {
            b.spawn((
                text_bundle(caption, 13.5, role, FontRole::Mono, p),
                tag,
                Pickable::IGNORE,
            ));
        });
}

pub(super) fn spawn_debug_btn<T: Bundle>(
    parent: &mut ChildSpawnerCommands,
    caption: &'static str,
    action: DebugAction,
    tag: T,
    visual: ButtonVisual,
    p: PaletteRgba,
) {
    let (shell, role) = btn_shell(caption, visual, p);
    parent
        .spawn((shell, action))
        .observe(activate_debug)
        .with_children(|b| {
            b.spawn((
                text_bundle(caption, 13.5, role, FontRole::Mono, p),
                tag,
                Pickable::IGNORE,
            ));
        });
}

pub(super) fn spawn_title_btn(
    parent: &mut ChildSpawnerCommands,
    caption: &'static str,
    action: TitleAction,
    visual: ButtonVisual,
    p: PaletteRgba,
) {
    let (shell, role) = btn_shell(caption, visual, p);
    parent
        .spawn((shell, action))
        .observe(activate_title)
        .with_children(|b| {
            b.spawn((
                text_bundle(caption, 13.5, role, FontRole::Mono, p),
                Pickable::IGNORE,
            ));
        });
}
