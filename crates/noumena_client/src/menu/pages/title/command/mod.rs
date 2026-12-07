//! Dual-mode in-game command HUD state, actions, and Tab/1..0 hotkeys.

pub(crate) mod avatar_hud;
pub(crate) mod colony_hud;
pub(crate) mod extensions;
pub mod net;
pub(crate) mod sync;
pub(crate) mod world_input;

use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::menu::MenuState;
use crate::menu::pages::title::charter::{ControlMode, SessionCharter};
use crate::menu::settings::{FontRole, PaletteRgba};
use crate::menu::widgets::{ButtonVisual, btn_shell, text_bundle};

pub const TOOLBELT_LABELS: [(&str, &str); 10] = [
    ("1", "Pick"),
    ("2", "Axe"),
    ("3", "Wall"),
    ("4", "Hearth"),
    ("5", "Chest"),
    ("6", "Torch"),
    ("7", "Path"),
    ("8", "Zone"),
    ("9", "Rally"),
    ("0", "Inspect"),
];

pub const WC3_COMMANDS: [(&str, &str); 9] = [
    ("M", "Move"),
    ("S", "Stop"),
    ("H", "Hold"),
    ("A", "Attack"),
    ("P", "Patrol"),
    ("G", "Gather"),
    ("B", "Build"),
    ("R", "Rally"),
    ("Q", "Ability"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArchitectTab {
    Orders,
    Build,
    Zones,
    Work,
    Logistics,
}

impl ArchitectTab {
    pub const ALL: [Self; 5] = [
        Self::Orders,
        Self::Build,
        Self::Zones,
        Self::Work,
        Self::Logistics,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Orders => "Orders",
            Self::Build => "Build",
            Self::Zones => "Zones",
            Self::Work => "Work",
            Self::Logistics => "Logistics",
        }
    }

    #[must_use]
    pub const fn summary(self) -> &'static str {
        match self {
            Self::Orders => {
                "DESIGNATIONS // Mine Vein · Chop Timber · Harvest · Haul · Deconstruct"
            }
            Self::Build => {
                "STRUCTURES // Stone Wall · Timber Door · Hearth · Storage Chest · Bench"
            }
            Self::Zones => "ZONES // Stockpile · Growing Plot · Dumping Ground · Home Area",
            Self::Work => "PRIORITIES // Mining · Masonry · Logistics · Foraging · Hauling",
            Self::Logistics => "NETWORK // Supply Route · Runner Relay · Stockpile Link · Restock",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AvatarDrawer {
    Craft,
    Inventory,
}

#[derive(Resource, Default, Clone, Debug)]
pub struct CommandHudState {
    pub active_tool: usize,
    pub active_command: Option<usize>,
    pub architect_tab: Option<ArchitectTab>,
    pub avatar_drawer: Option<AvatarDrawer>,
}

#[derive(Component, Clone, Copy)]
pub enum CommandAction {
    ToggleControlMode,
    SelectUnit(usize),
    SelectTool(usize),
    ToggleAvatarDrawer(AvatarDrawer),
    ToggleArchitectTab(ArchitectTab),
    IssueWc3Command(usize),
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn activate_command(
    event: On<Activate>,
    actions: Query<&CommandAction>,
    mut charter: ResMut<SessionCharter>,
    mut hud: ResMut<CommandHudState>,
    mut menu: ResMut<MenuState>,
    colony: Option<Res<crate::render::life::pawns::ColonyView>>,
    server: Option<Res<crate::LocalServerHandle>>,
) {
    let Ok(&action) = actions.get(event.entity) else {
        return;
    };
    match action {
        CommandAction::ToggleControlMode => {
            charter.toggle_control_mode();
            hud.architect_tab = None;
            hud.avatar_drawer = None;
            if let Some(u) = charter.active_unit() {
                menu.notice = match charter.control_mode {
                    ControlMode::Avatar => format!("Avatar Mode: controlling {}", u.name),
                    ControlMode::Colony => "Colony Mode active.".into(),
                };
            }
        }
        CommandAction::SelectUnit(idx) => {
            if idx < charter.roster.len() {
                charter.selected_idx = idx;
                if charter.control_mode == ControlMode::Avatar {
                    charter.avatar_idx = idx;
                }
            }
        }
        CommandAction::SelectTool(slot) => {
            hud.active_tool = slot.min(9);
            let (k, lbl) = TOOLBELT_LABELS[hud.active_tool];
            menu.notice = format!("Toolbelt [{k}]: {lbl}");
        }
        CommandAction::ToggleAvatarDrawer(drawer) => {
            hud.avatar_drawer = if hud.avatar_drawer == Some(drawer) {
                None
            } else {
                Some(drawer)
            };
        }
        CommandAction::ToggleArchitectTab(tab) => {
            hud.architect_tab = if hud.architect_tab == Some(tab) {
                None
            } else {
                Some(tab)
            };
        }
        CommandAction::IssueWc3Command(idx) => {
            hud.active_command = Some(idx);
            let (hk, lbl) = WC3_COMMANDS[idx.min(8)];
            menu.notice = format!("Order [{hk}]: {lbl}");
            world_input::send_wc3_order(idx, &charter, colony.as_deref(), server.as_deref());
        }
    }
}

pub(super) fn spawn_cmd_btn<T: Bundle>(
    parent: &mut ChildSpawnerCommands,
    caption: &'static str,
    action: CommandAction,
    tag: T,
    visual: ButtonVisual,
    p: PaletteRgba,
) {
    let (shell, role) = btn_shell(caption, visual, p);
    parent
        .spawn((shell, action))
        .observe(activate_command)
        .with_children(|b| {
            b.spawn((
                text_bundle(caption, 12.5, role, FontRole::Mono, p),
                tag,
                Pickable::IGNORE,
            ));
        });
}
