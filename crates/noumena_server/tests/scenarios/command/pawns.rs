//! v0.4 acceptance tests: Lone Founder dual-mode + save/reload hash and multi-storey build/mine.

use super::{c, founder_cmd, pawns_cfg, send, surface_site};
use bevy_ecs::prelude::Mut;
use bevy_math::IVec3;
use noumena_mod_sdk::schema::{
    DesignationKind, HeroAbilityKind, ItemKind, PawnCommand, StructureKind, TacticalOrder,
    WorkKind, ZoneKind,
};
use noumena_server::{
    build_fresh_server_app, embark_world, inject_player_command, load_world, project_colony,
    save_world,
};
use noumena_sim::{run_tick, world_state_hash};
use noumena_world::{ChunkStore, WorldGen};

fn run_lone_founder_script(save_at: Option<&std::path::Path>) -> (u64, usize) {
    let cfg = pawns_cfg(4242);
    let mut app = build_fresh_server_app(&cfg).unwrap();
    let site = surface_site(&mut app);
    embark_world(
        app.world_mut(),
        4242,
        cfg.world.clone(),
        site,
        true,
        vec![founder_cmd(site, "Alden", 1, true)],
    )
    .unwrap();
    assert!(run_tick(app.world_mut()));
    let snap = project_colony(app.world()).expect("hero spawned");
    assert_eq!(snap.pawns.len(), 1);
    let hero_id = snap.pawns[0].0;

    send(
        &mut app,
        PawnCommand::AvatarMove {
            entity: hero_id,
            dx: 1,
            dy: 0,
            dz: 0,
            sprint: false,
        },
    );
    send(
        &mut app,
        PawnCommand::AvatarHandCraft {
            entity: hero_id,
            item: ItemKind::CutStone,
        },
    );
    send(
        &mut app,
        PawnCommand::AvatarToolUse {
            entity: hero_id,
            slot: 2,
            target: c(site.x + 2, site.y, site.z),
        },
    );
    assert!(run_tick(app.world_mut()));

    send(
        &mut app,
        PawnCommand::SetControlMode {
            avatar_mode: false,
            avatar_entity: hero_id,
        },
    );
    inject_player_command(
        app.world_mut(),
        founder_cmd(site + IVec3::Y, "Maren", 0, false),
    )
    .unwrap();
    assert!(run_tick(app.world_mut()));

    if let Some(path) = save_at {
        save_world(app.world_mut(), path, site).unwrap();
        let mut reloaded = build_fresh_server_app(&cfg).unwrap();
        load_world(reloaded.world_mut(), path).unwrap();
        app = reloaded;
    }

    let snap2 = project_colony(app.world()).expect("2 colonists");
    assert_eq!(snap2.pawns.len(), 2);
    let recruit_id = snap2.pawns[1].0;
    send(
        &mut app,
        PawnCommand::UnitOrder {
            entity: recruit_id,
            order: TacticalOrder::Move(c(site.x + 3, site.y + 1, site.z)),
        },
    );
    for _ in 0..8 {
        assert!(run_tick(app.world_mut()));
    }
    let count = project_colony(app.world()).unwrap().pawns.len();
    (world_state_hash(app.world_mut()), count)
}

#[test]
fn lone_founder_dual_mode_embark_toolbelt_colony_and_save_reload_hash() {
    let dir = tempfile::tempdir().unwrap();
    let save_path = dir.path().join("lone_founder.save");
    let (h1, c1) = run_lone_founder_script(None);
    let (h2, c2) = run_lone_founder_script(None);
    assert_eq!((h1, c1), (h2, 2), "lone founder run must be deterministic");
    assert_eq!(c2, 2);
    let (h_reloaded, c_reloaded) = run_lone_founder_script(Some(&save_path));
    assert_eq!((h_reloaded, c_reloaded), (h1, 2));
}

fn run_multi_storey_colony() -> (u64, bool, bool) {
    let cfg = pawns_cfg(777);
    let mut app = build_fresh_server_app(&cfg).unwrap();
    let site = surface_site(&mut app);
    let founders = vec![
        founder_cmd(site, "Alden", 1, true),
        founder_cmd(site + IVec3::X, "Maren", 0, false),
        founder_cmd(site + IVec3::Y, "Torin", 2, false),
    ];
    embark_world(
        app.world_mut(),
        777,
        cfg.world.clone(),
        site,
        false,
        founders,
    )
    .unwrap();
    assert!(run_tick(app.world_mut()));

    let p0 = project_colony(app.world()).unwrap().pawns[0].0;
    let stair_up = c(site.x + 1, site.y + 1, site.z);
    let upper_floor = c(site.x + 1, site.y + 1, site.z + 1);
    let below_mine = c(site.x, site.y, site.z - 1);
    for cmd in [
        PawnCommand::SetWorkPriority {
            entity: p0,
            work: WorkKind::Build,
            priority: 1,
        },
        PawnCommand::Designate {
            kind: DesignationKind::Zone(ZoneKind::Stockpile),
            min: c(site.x - 2, site.y - 2, site.z),
            max: c(site.x - 1, site.y - 1, site.z),
        },
        PawnCommand::Designate {
            kind: DesignationKind::Build(StructureKind::StairUp),
            min: stair_up,
            max: stair_up,
        },
        PawnCommand::Designate {
            kind: DesignationKind::Build(StructureKind::Floor),
            min: upper_floor,
            max: upper_floor,
        },
        PawnCommand::Designate {
            kind: DesignationKind::Mine,
            min: below_mine,
            max: below_mine,
        },
        PawnCommand::UnitOrder {
            entity: p0,
            order: TacticalOrder::HeroAbility(HeroAbilityKind::InspiringBanner, stair_up),
        },
    ] {
        send(&mut app, cmd);
    }

    for _ in 0..32 {
        assert!(run_tick(app.world_mut()));
    }
    let (upper_ok, mined_ok) =
        app.world_mut()
            .resource_scope(|world, mut store: Mut<ChunkStore>| {
                let wg = world.resource::<WorldGen>();
                let u = IVec3::new(upper_floor.x, upper_floor.y, upper_floor.z);
                let m = IVec3::new(below_mine.x, below_mine.y, below_mine.z);
                (
                    store.tile(wg, u).is_walkable(),
                    store.tile(wg, m).is_walkable(),
                )
            });
    (world_state_hash(app.world_mut()), upper_ok, mined_ok)
}

#[test]
fn colony_builds_multi_storey_and_mines_below_with_reproducible_hash() {
    let (h1, upper1, mined1) = run_multi_storey_colony();
    let (h2, upper2, mined2) = run_multi_storey_colony();
    assert!(upper1 && upper2, "second-storey floor must be constructed");
    assert!(
        mined1 && mined2,
        "subterranean level must be mined walkable"
    );
    assert_eq!(h1, h2, "multi-storey build + mine must be deterministic");
}
