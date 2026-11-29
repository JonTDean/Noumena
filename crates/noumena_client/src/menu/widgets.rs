//! Text, buttons, and editable fields shared by the menu pages.

use bevy::input_focus::tab_navigation::TabIndex;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::{EditableText, TextCursorStyle};
use bevy::ui_widgets::{Button, TextInput};

use super::actions::{Action, Field, activate};

pub(super) const INK: Color = Color::srgb(0.93, 0.95, 0.91);
pub(super) const MUTED: Color = Color::srgb(0.72, 0.79, 0.76);
pub(super) const PANEL: Color = Color::srgb(0.10, 0.15, 0.17);
const FIELD: Color = Color::srgb(0.05, 0.09, 0.11);
pub(super) const BUTTON: Color = Color::srgb(0.22, 0.32, 0.33);
pub(super) const HOVER: Color = Color::srgb(0.29, 0.41, 0.41);

pub(super) fn column(gap_px: u32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap_px),
        ..default()
    }
}

pub(super) fn label(text: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

pub(super) fn spawn_input(
    parent: &mut ChildSpawnerCommands,
    name: &'static str,
    field: Field,
    value: &str,
) {
    parent.spawn((
        Name::new(name),
        field,
        TextInput,
        TabIndex(0),
        EditableText {
            max_characters: Some(128),
            ..EditableText::new(value)
        },
        TextFont {
            font_size: FontSize::Px(17.0),
            ..default()
        },
        TextColor(INK),
        TextCursorStyle::default(),
        TextLayout::no_wrap(),
        Node {
            width: percent(100),
            min_height: px(34),
            padding: px(8).all(),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(FIELD),
    ));
}

pub(super) fn spawn_button(
    parent: &mut ChildSpawnerCommands,
    caption: &'static str,
    action: Action,
) {
    parent
        .spawn((
            Name::new(caption),
            action,
            Button,
            Hovered::default(),
            Node {
                padding: UiRect::axes(px(11), px(8)),
                ..default()
            },
            BackgroundColor(BUTTON),
        ))
        .observe(activate)
        .with_children(|button| {
            button.spawn((label(caption, 16.0, INK), Pickable::IGNORE));
        });
}
