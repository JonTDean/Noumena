//! Dual-mode in-game command HUD state, actions, and picture-backed button tables.

pub(crate) mod avatar_hud;
pub(crate) mod colony_hud;
pub(crate) mod extensions;
pub mod net;
pub(crate) mod sync;
pub(crate) mod world_input;

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use noumena_mod_sdk::schema::{DesignationKind, ItemKind, WorkKind};

use crate::camera::CameraState;
use crate::menu::MenuState;
use crate::menu::pages::title::charter::SessionCharter;
use crate::menu::settings::{FontRole, PaletteRgba};
use crate::menu::widgets::{ButtonVisual, btn_shell, text_bundle};
use crate::render::life::icons::IconId;
use world_input::drawers::ArmedWorldAction;

pub const TOOLBELT_LABELS: [(&str, &str); 10] = [
    ("1", "Pick"),
    ("2", "Axe"),
    ("3", "Wall"),
    ("4", "Floor"),
    ("5", "Track"),
    ("6", "Door"),
    ("7", "Bench"),
    ("8", "Hearth"),
    ("9", "Chest"),
    ("0", "Inspect"),
];

pub const TOOLBELT_ICONS: [IconId; 10] = [
    IconId::Pickaxe,
    IconId::Axe,
    IconId::Wall,
    IconId::Floor,
    IconId::Track,
    IconId::Door,
    IconId::Workbench,
    IconId::Hearth,
    IconId::Chest,
    IconId::Inspect,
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

pub const WC3_ICONS: [IconId; 9] = [
    IconId::Move,
    IconId::Stop,
    IconId::Hold,
    IconId::Attack,
    IconId::Patrol,
    IconId::Gather,
    IconId::Build,
    IconId::RallyBanner,
    IconId::Ability,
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
    pub armed_action: Option<ArmedWorldAction>,
    pub architect_tab: Option<ArchitectTab>,
    pub avatar_drawer: Option<AvatarDrawer>,
    pub hovered_tile: Option<IVec3>,
    pub last_target: Option<IVec3>,
    pub auto_focused_tick: Option<u64>,
}

#[derive(Component, Clone, Copy)]
pub enum CommandAction {
    ToggleControlMode,
    SelectUnit(usize),
    SelectTool(usize),
    ToggleAvatarDrawer(AvatarDrawer),
    ToggleArchitectTab(ArchitectTab),
    IssueWc3Command(usize),
    CraftItem(ItemKind),
    UsePackItem(ItemKind),
    ArmDesignate(DesignationKind),
    CycleWorkPriority(WorkKind),
    FocusColony,
    FocusSelected,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn activate_command(
    event: On<Activate>,
    actions: Query<&CommandAction>,
    mut charter: ResMut<SessionCharter>,
    mut hud: ResMut<CommandHudState>,
    mut menu: ResMut<MenuState>,
    mut camera: Option<ResMut<CameraState>>,
    colony: Option<Res<crate::render::life::pawns::ColonyView>>,
    server: Option<Res<crate::LocalServerHandle>>,
) {
    if let Ok(&action) = actions.get(event.entity) {
        world_input::dispatch_action(
            action,
            &mut charter,
            &mut hud,
            &mut menu,
            camera.as_deref_mut(),
            colony.as_deref(),
            server.as_deref(),
        );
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
                text_bundle(caption, 12.0, role, FontRole::Mono, p),
                tag,
                Pickable::IGNORE,
            ));
        });
}
