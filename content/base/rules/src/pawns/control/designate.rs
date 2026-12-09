//! RimWorld/Factorio designation & blueprint placement command handler.

use crate::pawns::{
    PawnsCatalog,
    jobs::work::structure_tile,
    state::{
        PawnRecord,
        world_objects::{BlueprintRecord, ColonyMetaRecord, DesignationEntry, ZoneRecord},
    },
};
use noumena_mod_sdk::{
    Coord, EntityId, Host, HostResult,
    abi::Command,
    schema::{DesignationKind, ItemKind, PawnAction, StructureKind, WorkKind},
};

pub(super) fn place_adjacent(
    host: &mut dyn Host,
    cat: &PawnsCatalog,
    pawn: &mut PawnRecord,
    structure: StructureKind,
    target: Coord,
    blueprints: &mut Vec<(EntityId, BlueprintRecord)>,
) {
    let cost = if matches!(structure, StructureKind::Floor | StructureKind::Track) {
        1
    } else {
        2
    };
    if pawn.inventory[ItemKind::Stone as usize] >= cost {
        pawn.inventory[ItemKind::Stone as usize] -= cost;
        let _ = host.submit(&[Command::Terrain {
            position: target,
            tile: structure_tile(cat, structure),
        }]);
        if structure.keeps_fixture() && !blueprints.iter().any(|(_, b)| b.pos == target) {
            spawn_bp(
                host,
                cat,
                BlueprintRecord::completed(target, structure),
                blueprints,
            );
        }
        pawn.action = PawnAction::Build;
        pawn.add_xp(WorkKind::Build, 25);
    } else {
        spawn_bp(
            host,
            cat,
            BlueprintRecord::new(target, structure),
            blueprints,
        );
    }
}

fn spawn_bp(
    host: &mut dyn Host,
    cat: &PawnsCatalog,
    bp: BlueprintRecord,
    blueprints: &mut Vec<(EntityId, BlueprintRecord)>,
) {
    let payload = bp.encode();
    if let Ok(r) = host.submit(&[Command::Spawn {
        component: cat.blueprint,
        payload: &payload,
    }]) && let Some(&id) = r.spawned.first()
    {
        blueprints.push((id, bp));
    }
}

pub fn apply_hand_craft(pawn: &mut PawnRecord, item: ItemKind) {
    let inv = &mut pawn.inventory;
    let (st, tm) = (ItemKind::Stone as usize, ItemKind::Timber as usize);
    let ok = match item {
        ItemKind::CutStone if inv[st] >= 2 => {
            inv[st] -= 2;
            true
        }
        ItemKind::Planks if inv[tm] >= 2 => {
            inv[tm] -= 2;
            true
        }
        ItemKind::Rations if inv[tm] >= 1 => {
            inv[tm] -= 1;
            true
        }
        ItemKind::Tool if inv[st] >= 1 && inv[tm] >= 1 => {
            inv[st] -= 1;
            inv[tm] -= 1;
            true
        }
        _ => false,
    };
    if ok {
        inv[item as usize] = inv[item as usize].saturating_add(1);
        pawn.action = PawnAction::Work;
        pawn.add_xp(WorkKind::Craft, 20);
    }
}

pub fn apply_designation(
    host: &mut dyn Host,
    cat: &PawnsCatalog,
    kind: DesignationKind,
    min: Coord,
    max: Coord,
    meta: &mut ColonyMetaRecord,
    blueprints: &mut Vec<(EntityId, BlueprintRecord)>,
) -> HostResult<()> {
    let (x0, x1) = (min.x.min(max.x), min.x.max(max.x));
    let (y0, y1) = (min.y.min(max.y), min.y.max(max.y));
    let (z0, z1) = (min.z.min(max.z), min.z.max(max.z));
    if let DesignationKind::Zone(zk) = kind {
        let z = ZoneRecord {
            min: Coord {
                x: x0,
                y: y0,
                z: z0,
            },
            max: Coord {
                x: x1,
                y: y1,
                z: z1,
            },
            kind: zk,
        };
        let payload = z.encode();
        let _ = host.submit(&[Command::Spawn {
            component: cat.zone,
            payload: &payload,
        }])?;
        return Ok(());
    }
    let mut count = 0usize;
    let mut new_bps: Vec<(BlueprintRecord, Vec<u8>)> = Vec::new();
    for z in z0..=z1 {
        for y in y0..=y1 {
            for x in x0..=x1 {
                if count >= 64 {
                    break;
                }
                count += 1;
                let pos = Coord { x, y, z };
                match kind {
                    DesignationKind::Mine
                        if !meta.designations.iter().any(|d| d.pos == pos)
                            && meta.designations.len() < 120 =>
                    {
                        meta.designations.push(DesignationEntry {
                            pos,
                            kind: 0,
                            reserved_by: 0,
                            lease_until: 0,
                        });
                    }
                    DesignationKind::Harvest
                        if !meta.designations.iter().any(|d| d.pos == pos)
                            && meta.designations.len() < 120 =>
                    {
                        meta.designations.push(DesignationEntry {
                            pos,
                            kind: 1,
                            reserved_by: 0,
                            lease_until: 0,
                        });
                    }
                    DesignationKind::Build(structure)
                        if !blueprints.iter().any(|(_, b)| b.pos == pos) =>
                    {
                        let bp = BlueprintRecord::new(pos, structure);
                        let payload = bp.encode();
                        new_bps.push((bp, payload));
                    }
                    DesignationKind::Cancel => meta.designations.retain(|d| d.pos != pos),
                    _ => {}
                }
            }
        }
    }
    if !new_bps.is_empty() {
        let cmds: Vec<Command<'_>> = new_bps
            .iter()
            .map(|(_, p)| Command::Spawn {
                component: cat.blueprint,
                payload: p,
            })
            .collect();
        let r = host.submit(&cmds)?;
        for (&id, (bp, _)) in r.spawned.iter().zip(new_bps) {
            blueprints.push((id, bp));
        }
    }
    Ok(())
}
