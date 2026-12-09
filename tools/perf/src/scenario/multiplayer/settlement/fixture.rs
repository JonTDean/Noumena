//! Deterministic S10 scale settlement fixture: people, social graph, rooms, workshops, power & lots.

use super::transit::seed_transit;
use noumena_base_rules::settlement::{
    SettlementEngine,
    economy::power::PowerNodeData,
    people::{EdgeData, HouseholdData, InstitutionData},
    places::{CellKind, DEFAULT_REBUILD_BUDGET},
};
use noumena_mod_sdk::{
    Coord, EntityId,
    schema::settlement::{ColonyId, economy::LotLocation, people::LifeStage},
};

pub(super) fn build_s10_settlement(seed: u64) -> SettlementEngine {
    let mut eng = SettlementEngine::new(seed);
    let col = ColonyId(1);
    // 250 households + 1,000 pawns.
    for h in 0..250u64 {
        let mut members = Vec::with_capacity(4);
        for m in 0..4u64 {
            let idx = h * 4 + m;
            let pid = eng.people.spawn_resident(
                col,
                &format!("P{idx}"),
                LifeStage::Adult,
                (idx % 5) as u8,
                [
                    16 + (idx % 64) as i32,
                    16 + ((idx / 64) % 64) as i32,
                    16 + (idx % 4) as i32,
                ],
                idx == 0,
            );
            members.push(pid);
        }
        eng.people.households.insert(
            h + 1,
            HouseholdData {
                id: h + 1,
                colony: 1,
                name: format!("HH{h}"),
                guardians: vec![members[0]],
                members,
                capacity: 6,
            },
        );
    }
    // 100 institutions.
    for i in 0..100u64 {
        eng.people.institutions.insert(
            i + 1,
            InstitutionData {
                id: i + 1,
                colony: 1,
                name: format!("Inst{i}"),
                doctrine_def: Some("noumena.base:hearth".into()),
                members: vec![(i * 10 + 1, "member".into())],
                pending_proposals: Vec::new(),
                practice_hour: 18,
            },
        );
    }
    // 20,000 directed social edges (20/pawn).
    for a in 1..=1000u64 {
        for off in 1..=20u64 {
            let b = ((a + off - 1) % 1000) + 1;
            eng.people.edges.insert(
                (a, b),
                EdgeData {
                    from: a,
                    to: b,
                    affection: 150,
                    trust: 120,
                    distinct_episodes: 2,
                    importance: 250,
                    ..Default::default()
                },
            );
        }
    }
    // 500 rooms across 4 levels (125 per level).
    for r in 0..500i32 {
        let z = 16 + (r % 4);
        let idx = r / 4;
        let x0 = (idx % 16) * 4;
        let y0 = (idx / 16) * 4;
        for dx in 0..=3 {
            for dy in 0..=3 {
                let wall = dx == 0 || dx == 3 || dy == 0 || dy == 3;
                eng.places.room_index.set_cell(
                    (x0 + dx, y0 + dy, z),
                    if wall { CellKind::Wall } else { CellKind::Open },
                );
                if !wall {
                    eng.places.room_index.set_roof((x0 + dx, y0 + dy, z), true);
                }
            }
        }
    }
    let b = eng.places.sdk_buildings();
    while !eng.places.room_index.dirty_seeds.is_empty() {
        eng.places.room_index.rebuild(&b, DEFAULT_REBUILD_BUDGET);
    }
    // 100 workshops + 50 powered machines (10 generators, 10 batteries, 30 consumers).
    for w in 0..100i32 {
        eng.places.place_building(
            col,
            "noumena.base:workbench",
            Coord {
                x: 4 + (w % 20) * 2,
                y: 4 + (w / 20) * 2,
                z: 16,
            },
            0,
        );
    }
    for m in 0..50u64 {
        let kind = if m < 10 {
            0
        } else if m < 20 {
            2
        } else {
            1
        };
        eng.economy.power.add_node(PowerNodeData {
            entity: 5000 + m,
            network_id: (m % 5) + 1,
            kind,
            capacity: if kind == 0 { 1000 } else { 200 },
            stored: if kind == 2 { 500 } else { 0 },
            max_storage: if kind == 2 { 1000 } else { 0 },
            priority: 1,
            condition: 1000,
            fueled: true,
            powered_last_tick: true,
        });
    }
    // 10,000 physical goods lots across 100 containers.
    for c in 0..100i32 {
        let cid = eng.economy.add_container(
            col,
            Coord { x: c, y: 0, z: 16 },
            1000,
            c % 4 == 0,
            Vec::new(),
        );
        for l in 0..100 {
            let def = if l % 3 == 0 {
                "noumena.base:raw_grain"
            } else {
                "noumena.base:stone"
            };
            eng.economy.seed_lot(
                def,
                2,
                LotLocation::Container(EntityId::new(cid).expect("non-zero entity id")),
            );
        }
    }
    seed_transit(&mut eng, col);
    eng
}
