//! A placeholder heads-up display showing the version and the local server's status.

use bevy::prelude::*;

use crate::LatestServerStatus;

/// Spawns a 2D camera and a status text, and keeps the text current.
pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_hud)
            .add_systems(Update, update_hud);
    }
}

#[derive(Component)]
struct HudText;

fn hud_line(status: Option<String>) -> String {
    let status = status.unwrap_or_else(|| "starting…".to_owned());
    format!("Noumena v{} — {status}", env!("CARGO_PKG_VERSION"))
}

fn setup_hud(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((Text::new(hud_line(None)), HudText));
}

fn update_hud(latest: Res<LatestServerStatus>, mut texts: Query<&mut Text, With<HudText>>) {
    if !latest.is_changed() {
        return;
    }
    let line = hud_line(latest.0.map(|s| s.to_string()));
    for mut text in &mut texts {
        text.0.clone_from(&line);
    }
}
