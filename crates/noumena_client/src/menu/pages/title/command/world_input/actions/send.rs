//! Authoritative WC3 order and RimWorld designation packet senders.

use bevy::prelude::IVec3;
use noumena_mod_sdk::{
    Coord,
    schema::{DesignationKind, HeroAbilityKind, PawnCommand, StructureKind, TacticalOrder},
};
use noumena_server::ClientMessage;

use crate::LocalServerHandle;
use crate::menu::pages::title::charter::SessionCharter;
use crate::render::life::pawns::ColonyView;

pub(crate) fn send_wc3_at(
    idx: usize,
    target: Coord,
    charter: &SessionCharter,
    colony: Option<&ColonyView>,
    server: Option<&LocalServerHandle>,
) {
    let (Some(colony), Some(server)) = (colony, server) else {
        return;
    };
    let Some(p) = colony
        .pawns
        .get(charter.selected_idx)
        .or_else(|| colony.pawns.first())
    else {
        return;
    };
    let order = match idx {
        0 => TacticalOrder::Move(target),
        1 => TacticalOrder::Stop,
        2 => TacticalOrder::Hold,
        3 => TacticalOrder::AttackMove(target),
        4 => TacticalOrder::Patrol(target),
        5 => TacticalOrder::Gather(target),
        6 => TacticalOrder::Build(target, StructureKind::Wall),
        7 => TacticalOrder::Rally(target),
        _ => TacticalOrder::HeroAbility(
            HeroAbilityKind::from_u8(p.calling % 5).unwrap_or(HeroAbilityKind::SurveyPulse),
            target,
        ),
    };
    let _ = server.send(ClientMessage::PlayerCommand(
        PawnCommand::UnitOrder {
            entity: p.id,
            order,
        }
        .encode(),
    ));
}

pub(crate) fn send_designation_at(kind: DesignationKind, tile: IVec3, server: &LocalServerHandle) {
    let (min, max) = match kind {
        DesignationKind::Zone(_) => (
            Coord {
                x: tile.x - 1,
                y: tile.y - 1,
                z: tile.z,
            },
            Coord {
                x: tile.x + 1,
                y: tile.y + 1,
                z: tile.z,
            },
        ),
        _ => {
            let c = Coord {
                x: tile.x,
                y: tile.y,
                z: tile.z,
            };
            (c, c)
        }
    };
    let _ = server.send(ClientMessage::PlayerCommand(
        PawnCommand::Designate { kind, min, max }.encode(),
    ));
}
