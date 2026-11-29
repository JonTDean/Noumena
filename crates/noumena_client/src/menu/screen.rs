//! The main menu shell.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;

use super::MenuState;
use super::actions::Action;
use super::widgets::{BUTTON, HOVER, INK, PANEL, column, label, spawn_button};

#[derive(Component)]
pub(super) struct Panel;

pub(super) fn setup(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(12),
                right: px(12),
                ..default()
            },
            GlobalZIndex(2),
        ))
        .with_children(|parent| {
            spawn_button(parent, "Menu · Esc", Action::Toggle);
        });
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(12),
                top: px(64),
                width: px(370),
                max_width: percent(92),
                padding: px(18).all(),
                ..column(10)
            },
            BackgroundColor(PANEL),
            GlobalZIndex(1),
            Panel,
        ))
        .with_children(|panel| {
            panel.spawn(label("World menu", 23.0, INK));
            spawn_button(panel, "Quit", Action::Quit);
        });
}

pub(super) fn update(
    menu: Res<MenuState>,
    mut panel: Single<&mut Node, With<Panel>>,
    mut buttons: Query<(&Hovered, Has<Pressed>, &mut BackgroundColor), With<Action>>,
) {
    for (hovered, pressed, mut fill) in &mut buttons {
        fill.set_if_neq(BackgroundColor(if pressed || hovered.0 {
            HOVER
        } else {
            BUTTON
        }));
    }
    let display = if menu.captures_input() {
        Display::Flex
    } else {
        Display::None
    };
    if panel.display != display {
        panel.display = display;
    }
}
