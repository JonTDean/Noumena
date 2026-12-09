//! Clickable button action dispatcher and WC3/designation command senders.

pub(crate) mod colony;
pub(crate) mod send;

pub(crate) use send::{send_designation_at, send_wc3_at};

use noumena_mod_sdk::{
    Coord,
    schema::{ItemKind, PawnCommand},
};
use noumena_server::ClientMessage;

use super::drawers::ArmedWorldAction;
use crate::LocalServerHandle;
use crate::camera::CameraState;
use crate::menu::MenuState;
use crate::menu::pages::title::charter::{ControlMode, SessionCharter};
use crate::menu::pages::title::command::{
    CommandAction, CommandHudState, TOOLBELT_LABELS, WC3_COMMANDS,
};
use crate::render::life::pawns::{ColonyView, PawnView};

#[allow(clippy::too_many_arguments)]
pub(crate) fn dispatch_action(
    action: CommandAction,
    charter: &mut SessionCharter,
    hud: &mut CommandHudState,
    menu: &mut MenuState,
    camera: Option<&mut CameraState>,
    colony: Option<&ColonyView>,
    server: Option<&LocalServerHandle>,
) {
    let active_pawn: Option<&PawnView> = colony.and_then(|c| {
        let idx = if charter.control_mode == ControlMode::Avatar {
            charter.avatar_idx
        } else {
            charter.selected_idx
        };
        c.pawns.get(idx).or_else(|| c.pawns.first())
    });
    match action {
        CommandAction::ToggleControlMode => {
            charter.toggle_control_mode();
            (
                hud.architect_tab,
                hud.avatar_drawer,
                hud.armed_action,
                hud.active_command,
            ) = (None, None, None, None);
            if let (Some(p), Some(srv)) = (active_pawn, server) {
                let cmd = PawnCommand::SetControlMode {
                    avatar_mode: charter.control_mode == ControlMode::Avatar,
                    avatar_entity: p.id,
                }
                .encode();
                let _ = srv.send(ClientMessage::PlayerCommand(cmd));
            }
            if let Some(u) = charter.active_unit() {
                menu.notice = match charter.control_mode {
                    ControlMode::Avatar => format!("Avatar Mode: controlling {}", u.name),
                    ControlMode::Colony => "Colony Mode active.".into(),
                };
            }
        }
        CommandAction::SelectUnit(idx) if idx < charter.roster.len() => {
            charter.selected_idx = idx;
            if charter.control_mode == ControlMode::Avatar {
                charter.avatar_idx = idx;
            }
            if let (Some(c), Some(cam)) = (colony, camera)
                && let Some(p) = c.pawns.get(idx)
            {
                cam.focus_tile(p.pos);
            }
        }
        CommandAction::SelectTool(slot) => {
            hud.active_tool = slot.min(9);
            let (k, lbl) = TOOLBELT_LABELS[hud.active_tool];
            menu.notice = format!("Action [{k}]: {lbl} — click map to move & act");
        }
        CommandAction::ToggleAvatarDrawer(d) => {
            hud.avatar_drawer = (hud.avatar_drawer != Some(d)).then_some(d);
        }
        CommandAction::ToggleArchitectTab(t) => {
            hud.architect_tab = (hud.architect_tab != Some(t)).then_some(t);
        }
        CommandAction::IssueWc3Command(idx) => {
            let i = idx.min(8);
            let (hk, lbl) = WC3_COMMANDS[i];
            if i == 1 || i == 2 {
                (hud.armed_action, hud.active_command) = (None, None);
                let pos = active_pawn.map_or(Coord { x: 0, y: 0, z: 0 }, |p| Coord {
                    x: p.pos.x,
                    y: p.pos.y,
                    z: p.pos.z,
                });
                send_wc3_at(i, pos, charter, colony, server);
                menu.notice = format!("Order [{hk}]: {lbl} issued.");
            } else {
                let arm = ArmedWorldAction::Wc3Order(i);
                let off = hud.armed_action == Some(arm);
                hud.armed_action = (!off).then_some(arm);
                hud.active_command = (!off).then_some(i);
                menu.notice = if off {
                    "Order cancelled.".into()
                } else {
                    format!("Armed [{hk}] {lbl} — click tile")
                };
            }
        }
        CommandAction::CraftItem(item) => {
            if let (Some(p), Some(srv)) = (active_pawn, server) {
                let _ = srv.send(ClientMessage::PlayerCommand(
                    PawnCommand::AvatarHandCraft { entity: p.id, item }.encode(),
                ));
                menu.notice = format!("Hand-crafting {item:?}...");
            }
        }
        CommandAction::UsePackItem(item) => {
            if item == ItemKind::Rations {
                if let (Some(p), Some(srv)) = (active_pawn, server) {
                    let target = Coord {
                        x: p.pos.x,
                        y: p.pos.y,
                        z: p.pos.z,
                    };
                    let _ = srv.send(ClientMessage::PlayerCommand(
                        PawnCommand::AvatarToolUse {
                            entity: p.id,
                            slot: 250,
                            target,
                        }
                        .encode(),
                    ));
                    menu.notice = "Ate Field Ration.".into();
                }
            } else {
                hud.active_tool = match item {
                    ItemKind::Stone | ItemKind::CutStone => 2,
                    ItemKind::Timber | ItemKind::Planks => 5,
                    ItemKind::Ore => 4,
                    _ => 0,
                };
                menu.notice = format!(
                    "Equipped {} — click map",
                    TOOLBELT_LABELS[hud.active_tool].1
                );
            }
        }
        CommandAction::ArmDesignate(kind) => {
            let arm = ArmedWorldAction::Designate(kind);
            let off = hud.armed_action == Some(arm);
            (hud.armed_action, hud.active_command) = ((!off).then_some(arm), None);
            menu.notice = if off {
                "Tool disarmed.".into()
            } else {
                "Click map tiles to place/designate".into()
            };
        }
        CommandAction::CycleWorkPriority(work) => {
            if let (Some(p), Some(srv)) = (active_pawn, server) {
                let next = (p.work_priorities[work as usize] + 1) % 5;
                let _ = srv.send(ClientMessage::PlayerCommand(
                    PawnCommand::SetWorkPriority {
                        entity: p.id,
                        work,
                        priority: next,
                    }
                    .encode(),
                ));
                menu.notice = format!("{work:?} priority -> P{next}");
            }
        }
        CommandAction::FocusColony => {
            if let (Some(c), Some(cam)) = (colony, camera)
                && let Some(p) = c.pawns.iter().find(|p| p.is_hero).or(c.pawns.first())
            {
                cam.focus_tile(p.pos);
            }
        }
        CommandAction::FocusSelected => {
            if let (Some(p), Some(cam)) = (active_pawn, camera) {
                cam.focus_tile(p.pos);
            }
        }
        CommandAction::SelectUnit(_) => {}
    }
}
