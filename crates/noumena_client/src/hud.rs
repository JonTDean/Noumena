//! A heads-up display showing the version and the local server's status.

use bevy::prelude::*;

use crate::LatestServerStatus;
use crate::camera::{CameraState, CameraUpdate};
use crate::menu::settings::{
    ClientSettings, FontRole, HudDensity, PaletteRgba, ThemeBg, ThemeBorder, ThemeText,
};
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
    let p = ClientSettings::default().palette();
    commands.spawn((
        Text::new(hud_line(None)),
        TextFont {
            font_size: FontSize::Px(15.0),
            ..default()
        },
        TextColor(PaletteRgba::color(p.ink_primary)),
        ThemeText::Primary,
        FontRole::Body,
        Node {
            position_type: PositionType::Absolute,
            left: px(16),
            top: px(16),
            max_width: percent(58),
            padding: UiRect::axes(px(14), px(9)),
            border: UiRect::new(px(2), px(1), px(1), px(1)),
            ..default()
        },
        BackgroundColor(PaletteRgba::color(p.surface_hud)),
        BorderColor::all(PaletteRgba::color(p.border_strong)),
        ThemeBg::Hud,
        ThemeBorder::Strong,
        HudText,
    ));
}

#[allow(clippy::too_many_arguments)]
fn update_hud(
    latest: Res<LatestServerStatus>,
    mods: Res<crate::ClientModStatus>,
    camera: Res<CameraState>,
    view: Res<RenderView>,
    settings: Option<Res<ClientSettings>>,
    title: Option<Res<crate::menu::TitleState>>,
    mut texts: Query<(&mut Text, &mut Node), With<HudText>>,
) {
    let settings_changed = settings.as_ref().is_some_and(|s| s.is_changed());
    let title_changed = title.as_ref().is_some_and(|t| t.is_changed());
    if !mods.is_changed()
        && !latest.is_changed()
        && !camera.is_changed()
        && !view.is_changed()
        && !settings_changed
        && !title_changed
    {
        return;
    }
    let in_title = title.as_ref().is_some_and(|t| t.is_title());
    let density = settings
        .as_ref()
        .map_or(HudDensity::Full, |s| s.hud_density);
    let status = latest.0.zip(camera.seed).map(|(status, seed)| {
        let speed = match status.speed.multiplier() {
            0 => "paused".to_owned(),
            n => format!("{n}x"),
        };
        if density == HudDensity::Compact {
            format!("Tick {} | {speed} | Z {}", status.tick, view.level)
        } else {
            format!(
                "Tick {} | {speed} | level {} | seed {seed}\n{} plants | {} animals",
                status.tick, view.level, status.plants, status.grazers
            )
        }
    });
    let mut line = hud_line(status);
    if !mods.0.is_empty() && density != HudDensity::Minimal {
        line.push('\n');
        line.push_str(&mods.0);
    }
    let display = if in_title || density == HudDensity::Minimal {
        Display::None
    } else {
        Display::Flex
    };
    for (mut text, mut node) in &mut texts {
        if node.display != display {
            node.display = display;
        }
        if text.0 != line {
            text.0.clone_from(&line);
        }
    }
}
