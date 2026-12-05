//! A heads-up display showing the version and the local server's status.

use bevy::prelude::*;

use crate::LatestServerStatus;
use crate::camera::{CameraState, CameraUpdate};
use crate::render::RenderView;

/// Displays the current world and simulation status.
pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_hud).add_systems(
            Update,
            update_hud.after(CameraUpdate).after(crate::LocalServerPoll),
        );
    }
}

#[derive(Component)]
struct HudText;

fn hud_line(status: Option<String>) -> String {
    let status = status.unwrap_or_else(|| "starting...".to_owned());
    format!("Noumena v{} | {status}", env!("CARGO_PKG_VERSION"))
}

fn setup_hud(mut commands: Commands) {
    commands.spawn((
        Text::new(hud_line(None)),
        TextFont {
            font_size: FontSize::Px(15.0),
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            left: px(12),
            top: px(12),
            max_width: percent(72),
            padding: px(9).all(),
            ..default()
        },
        BackgroundColor(Color::srgb(0.10, 0.15, 0.17)),
        HudText,
    ));
}

fn update_hud(
    latest: Res<LatestServerStatus>,
    mods: Res<crate::ClientModStatus>,
    camera: Res<CameraState>,
    view: Res<RenderView>,
    mut texts: Query<&mut Text, With<HudText>>,
) {
    if !mods.is_changed() && !latest.is_changed() && !camera.is_changed() && !view.is_changed() {
        return;
    }
    let status = latest.0.zip(camera.seed).map(|(status, seed)| {
        let speed = match status.speed.multiplier() {
            0 => "paused".to_owned(),
            n => format!("{n}x"),
        };
        format!(
            "Tick {} | {speed} | level {} | seed {seed}\n{} plants | {} animals",
            status.tick, view.level, status.plants, status.grazers
        )
    });
    let mut line = hud_line(status);
    if !mods.0.is_empty() {
        line.push('\n');
        line.push_str(&mods.0);
    }
    for mut text in &mut texts {
        if text.0 != line {
            text.0.clone_from(&line);
        }
    }
}
