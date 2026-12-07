//! Ruled two-column editorial ledger rows, hairline section headers, and inputs.

use bevy::input_focus::tab_navigation::TabIndex;
use bevy::prelude::*;
use bevy::text::{EditableText, TextCursorStyle};
use bevy::ui_widgets::TextInput;

use super::{FontRole, PaletteRgba, ThemeBg, ThemeBorder, ThemeText};
use crate::menu::actions::Field;
use crate::menu::widgets::{column, row, text_bundle};

pub(crate) fn ledger_header(parent: &mut ChildSpawnerCommands, title: &str, p: PaletteRgba) {
    parent
        .spawn((
            Node {
                width: percent(100),
                padding: UiRect::new(px(0), px(0), px(12), px(6)),
                border: UiRect::bottom(px(1)),
                ..default()
            },
            BorderColor::all(PaletteRgba::color(p.border_strong)),
            ThemeBorder::Strong,
        ))
        .with_children(|h| {
            h.spawn(text_bundle(
                title,
                11.0,
                ThemeText::Accent,
                FontRole::Mono,
                p,
            ));
        });
}

pub(crate) fn ledger_row(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    desc: &str,
    p: PaletteRgba,
    controls: impl FnOnce(&mut ChildSpawnerCommands),
) {
    parent
        .spawn((
            Node {
                width: percent(100),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect::vertical(px(11)),
                border: UiRect::bottom(px(1)),
                ..row(14)
            },
            BorderColor::all(PaletteRgba::color(p.border)),
            ThemeBorder::Subtle,
        ))
        .with_children(|line| {
            line.spawn(column(2)).with_children(|lbl| {
                lbl.spawn(text_bundle(
                    label,
                    15.0,
                    ThemeText::Primary,
                    FontRole::Body,
                    p,
                ));
                if !desc.is_empty() {
                    lbl.spawn(text_bundle(desc, 12.5, ThemeText::Muted, FontRole::Body, p));
                }
            });
            line.spawn(row(6)).with_children(controls);
        });
}

pub(crate) fn spawn_input(
    parent: &mut ChildSpawnerCommands,
    name: &'static str,
    field: Field,
    value: &str,
    p: PaletteRgba,
) {
    parent.spawn((
        (
            Name::new(name),
            field,
            TextInput,
            TabIndex(0),
            EditableText {
                max_characters: Some(128),
                ..EditableText::new(value)
            },
            TextFont {
                font_size: FontSize::Px(15.0),
                ..default()
            },
            TextColor(PaletteRgba::color(p.ink_primary)),
            ThemeText::Primary,
            FontRole::Mono,
            TextCursorStyle::default(),
            TextLayout::no_wrap(),
        ),
        (
            Node {
                width: percent(100),
                min_height: px(34),
                padding: px(8).all(),
                border: UiRect::bottom(px(1)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(PaletteRgba::color(p.surface_field)),
            BorderColor::all(PaletteRgba::color(p.border_strong)),
            ThemeBg::Field,
            ThemeBorder::Strong,
        ),
    ));
}
