//! Editorial 0px ruled-ledger World Events & Mod UI Extension panel + control dispatcher.

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use noumena_mod_sdk::{Coord, schema::EventCommand};
use noumena_server::ClientMessage;

use super::EventsView;
use crate::LocalServerHandle;
use crate::menu::pages::title::TitleState;
use crate::menu::settings::{FontRole, PaletteRgba, ThemeBg, ThemeBorder, ThemeText};
use crate::menu::widgets::{btn_shell, column, text_bundle};
use crate::menu::{MenuState, Page};

#[derive(Component)]
pub(crate) struct ExtensionPanelRoot;

#[derive(Component)]
pub(crate) struct ExtensionPanelBody;

#[derive(Component)]
pub(crate) struct ExtensionControlBtn;

pub(crate) fn spawn_extension_panel(commands: &mut Commands, p: PaletteRgba) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(16),
                right: px(16),
                width: px(264),
                padding: px(10).all(),
                border: UiRect::new(px(1), px(1), px(2), px(1)),
                display: Display::None,
                ..column(5)
            },
            BackgroundColor(PaletteRgba::color(p.surface_hud)),
            BorderColor::all(PaletteRgba::color(p.border_strong)),
            ThemeBg::Hud,
            ThemeBorder::Strong,
            GlobalZIndex(3),
            ExtensionPanelRoot,
        ))
        .with_children(|root| {
            root.spawn(text_bundle(
                "WORLD EVENTS // WEAVER",
                10.5,
                ThemeText::Accent,
                FontRole::Mono,
                p,
            ));
            root.spawn((
                text_bundle("Calm skies.", 11.0, ThemeText::Primary, FontRole::Mono, p),
                ExtensionPanelBody,
            ));
            let (shell, role) = btn_shell("Signal Shelter", default(), p);
            root.spawn((shell, ExtensionControlBtn))
                .observe(activate_extension_control)
                .with_children(|b| {
                    b.spawn((
                        text_bundle("Signal Shelter", 11.0, role, FontRole::Mono, p),
                        Pickable::IGNORE,
                    ));
                });
        });
}

fn activate_extension_control(
    _: On<Activate>,
    view: Res<EventsView>,
    server: Option<Res<LocalServerHandle>>,
) {
    let Some(server) = server else { return };
    let (ext_id, code) = view
        .ui_extensions
        .iter()
        .find_map(|ext| {
            ext.controls
                .first()
                .map(|(_, _, code)| (ext.id.clone(), *code))
        })
        .unwrap_or_else(|| ("noumena.base:events_panel".into(), 1));
    let cmd = EventCommand::UiAction {
        extension_id: ext_id,
        action_code: code,
        target: Coord { x: 0, y: 0, z: 0 },
    }
    .encode();
    let _ = server.send(ClientMessage::EventCommand(cmd));
}

pub(crate) fn sync_extension_panel(
    title: Res<TitleState>,
    menu: Res<MenuState>,
    view: Res<EventsView>,
    mut roots: Query<&mut Node, With<ExtensionPanelRoot>>,
    mut bodies: Query<&mut Text, With<ExtensionPanelBody>>,
) {
    let show = !title.is_title()
        && menu.page == Page::Closed
        && (!view.events.is_empty() || !view.ui_extensions.is_empty());
    for mut node in &mut roots {
        node.display = if show { Display::Flex } else { Display::None };
    }
    if !show {
        return;
    }
    let mut lines = vec![format!(
        "TENSION {}  CHAINS {}  ACTIVE {}",
        view.director.tension,
        view.director.chain_count,
        view.events.len()
    )];
    for (_, ev) in view.events.iter().take(4) {
        lines.push(format!(
            "· {} (I{} · {}t)",
            ev.kind.label(),
            ev.intensity,
            ev.remaining_ticks
        ));
    }
    for ext in view
        .ui_extensions
        .iter()
        .filter(|e| e.surface == "panel" && e.id != "noumena.base:events_panel")
        .take(3)
    {
        lines.push(format!("[MOD] {}", ext.title));
    }
    let body = lines.join("\n");
    for mut text in &mut bodies {
        text.0.clone_from(&body);
    }
}
