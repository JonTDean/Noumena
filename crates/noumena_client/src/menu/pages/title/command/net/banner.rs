//! Editorial AGPL §13 server source-code URL banner rendered during multiplayer sessions.

use bevy::prelude::*;

use super::RemoteSession;
use crate::menu::settings::{FontRole, PaletteRgba, ThemeBg, ThemeBorder, ThemeText};
use crate::menu::widgets::{column, text_bundle};

#[derive(Component)]
pub(crate) struct SourceUrlBannerRoot;

#[derive(Component)]
pub(crate) struct SourceUrlBannerText;

pub(crate) fn spawn_source_url_banner(commands: &mut Commands, p: PaletteRgba) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(16),
                left: px(16),
                padding: UiRect::axes(px(10), px(6)),
                border: px(1).all(),
                display: Display::None,
                ..column(2)
            },
            BackgroundColor(PaletteRgba::color(p.surface_hud)),
            BorderColor::all(PaletteRgba::color(p.border_strong)),
            ThemeBg::Hud,
            ThemeBorder::Strong,
            GlobalZIndex(4),
            SourceUrlBannerRoot,
        ))
        .with_children(|root| {
            root.spawn((
                text_bundle("", 10.5, ThemeText::Accent, FontRole::Mono, p),
                SourceUrlBannerText,
            ));
        });
}

pub(crate) fn sync_source_url_banner(
    remote: Res<RemoteSession>,
    mut roots: Query<&mut Node, With<SourceUrlBannerRoot>>,
    mut texts: Query<&mut Text, With<SourceUrlBannerText>>,
) {
    let label = if let Some(info) = &remote.info {
        Some(format!(
            "SERVER SOURCE (AGPL §13): {}  //  P{} F{}",
            info.source_url, info.player_id.0, info.faction_id.0
        ))
    } else {
        remote
            .last_error
            .as_ref()
            .map(|e| format!("MULTIPLAYER: {e}"))
    };
    for mut node in &mut roots {
        node.display = if label.is_some() {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Some(line) = label {
        for mut t in &mut texts {
            t.0.clone_from(&line);
        }
    }
}
