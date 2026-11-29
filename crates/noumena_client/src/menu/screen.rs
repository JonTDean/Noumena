//! Native Bevy widgets and menu layout.

use bevy::input_focus::InputFocus;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;

use super::actions::{Action, Field};
use super::widgets::{BUTTON, HOVER, INK, MUTED, PANEL, column, label, spawn_button, spawn_input};
use super::{MenuState, Page};

#[derive(Component)]
pub(super) enum Element {
    Panel,
    Main,
    Load,
    Selection,
    Notice,
}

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

    commands.spawn((
        Node {
            position_type: PositionType::Absolute, right: px(12), top: px(64),
            width: px(370), max_width: percent(92), padding: px(18).all(),
            ..column(10)
        },
        BackgroundColor(PANEL),
        GlobalZIndex(1),
        Element::Panel,
    )).with_children(|panel| {
        panel.spawn(label("World menu", 23.0, INK));
        panel.spawn((column(8), Element::Main)).with_children(|main| {
            main.spawn(label("World seed", 15.0, MUTED));
            spawn_input(main, "World seed", Field::Seed, "");
            spawn_button(main, "New world", Action::New);
            main.spawn(label("Save name", 15.0, MUTED));
            spawn_input(main, "Save name", Field::Filename, "colony");
            main.spawn(Node { column_gap: px(8), ..default() }).with_children(|row| {
                spawn_button(row, "Save", Action::Save);
                spawn_button(row, "Load", Action::Browse);
                spawn_button(row, "Quit", Action::Quit);
            });
            main.spawn(label("WASD or arrows to pan · Wheel to zoom\nPgUp / > to rise · PgDn / < to descend\nSpace to pause · 1 / 2 / 3 for speed", 14.0, MUTED));
            #[cfg(feature = "dev")]
            main.spawn(label("Dev · B opens a shaft at the cursor", 14.0, MUTED));
        });
        panel.spawn((Node { display: Display::None, ..column(8) }, Element::Load)).with_children(|load| {
            load.spawn((label("", 17.0, INK), Element::Selection));
            load.spawn(Node { column_gap: px(8), flex_wrap: FlexWrap::Wrap, ..default() }).with_children(|row| {
                spawn_button(row, "Previous", Action::Previous);
                spawn_button(row, "Next", Action::Next);
                spawn_button(row, "Load selected", Action::Load);
            });
            spawn_button(load, "Back", Action::Back);
        });
    });

    commands.spawn((
        label("", 15.0, INK),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(12),
            left: px(12),
            max_width: percent(62),
            padding: px(10).all(),
            display: Display::None,
            ..default()
        },
        BackgroundColor(PANEL),
        GlobalZIndex(1),
        Element::Notice,
    ));
}

pub(super) fn update(
    menu: Res<MenuState>,
    mut focus: ResMut<InputFocus>,
    mut elements: Query<(&Element, &mut Node, Option<&mut Text>)>,
    mut buttons: Query<(&Hovered, Has<Pressed>, &mut BackgroundColor), With<Action>>,
    mut last_page: Local<Page>,
) {
    for (hovered, pressed, mut fill) in &mut buttons {
        fill.set_if_neq(BackgroundColor(if pressed || hovered.0 {
            HOVER
        } else {
            BUTTON
        }));
    }
    if !menu.is_changed() {
        return;
    }
    if *last_page != menu.page {
        focus.clear();
        *last_page = menu.page;
    }
    for (element, mut node, text) in &mut elements {
        let visible = match element {
            Element::Panel => menu.captures_input(),
            Element::Main => menu.page == Page::Main,
            Element::Load => menu.page == Page::Load,
            Element::Selection => {
                if let Some(mut text) = text {
                    text.0 = match menu.files.get(menu.selected) {
                        Some(path) => format!(
                            "{} of {}  ·  {}",
                            menu.selected + 1,
                            menu.files.len(),
                            path.file_name().unwrap_or_default().to_string_lossy()
                        ),
                        None => "No saved worlds".into(),
                    };
                }
                true
            }
            Element::Notice => {
                if let Some(mut text) = text {
                    text.0.clone_from(&menu.notice);
                }
                !menu.notice.is_empty()
            }
        };
        let display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
}
