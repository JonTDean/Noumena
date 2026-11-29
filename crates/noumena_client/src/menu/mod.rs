//! Open and close the local game menu.

pub mod actions;
mod screen;
mod widgets;

use bevy::prelude::*;

use crate::camera::CameraUpdate;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(MenuState { open: true })
            .add_systems(Startup, screen::setup)
            .add_systems(
                Update,
                (toggle_with_escape, screen::update)
                    .chain()
                    .before(CameraUpdate),
            );
    }
}

#[derive(Resource)]
pub(crate) struct MenuState {
    open: bool,
}

impl MenuState {
    pub(crate) fn captures_input(&self) -> bool {
        self.open
    }

    fn toggle(&mut self) {
        self.open = !self.open;
    }
}

fn toggle_with_escape(keys: Res<ButtonInput<KeyCode>>, mut menu: ResMut<MenuState>) {
    if keys.just_pressed(KeyCode::Escape) {
        menu.toggle();
    }
}
