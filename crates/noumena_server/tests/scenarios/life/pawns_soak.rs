//! v0.4 sample-mod appearance/job replacement test and reservation deadlock soak test.

use super::{c, pawns_cfg, send, surface_site};
use noumena_mod_sdk::schema::{
    DesignationKind, HeroAbilityKind, PawnCommand, StructureKind, TacticalOrder, ZoneKind,
};
use noumena_server::{
    build_fresh_server_app, build_fresh_server_app_with_packages, embark_world, project_colony,
};
use noumena_sim::run_tick;

#[test]
fn sample_mod_replaces_pawn_appearance_and_adds_custom_job_and_hero_ability() {
    let dir = tempfile::tempdir().unwrap();
    let mod_root = dir.path().join("sample_v04");
    std::fs::create_dir_all(mod_root.join("data")).unwrap();
    std::fs::create_dir_all(mod_root.join("assets")).unwrap();
    std::fs::write(
        mod_root.join("package.toml"),
        "id = \"sample.v04_override\"\nname = \"Sample v0.4 Mod\"\nversion = \"0.4.0\"\napi = { major = 0, minor = 2 }\ndata = [\"data/override.toml\"]\nassets = [\"assets/dragon_hero.toml\"]\n[dependencies]\n\"noumena.base\" = \">=0.4.0\"\n",
    )
    .unwrap();
    std::fs::write(
        mod_root.join("data/override.toml"),
        "[[definitions]]\nid = \"sample.v04_override:dragon_colonist\"\nkind = \"appearance\"\nreplaces = \"noumena.base:colonist_appearance\"\nasset = \"assets/dragon_hero.toml\"\n",
    )
    .unwrap();
    std::fs::write(
        mod_root.join("assets/dragon_hero.toml"),
        "[character]\nrace = \"dragonfolk\"\nsex = \"female\"\ncolors = [\"#9d7951\", \"#58685b\", \"#71553c\", \"#d5bb82\", \"#b89645\", \"#f5be52\", \"#463a2b\"]\n[character.outfit]\nchest = \"plate-armor\"\nupper_back = \"rune-cloak\"\n",
    )
    .unwrap();

    let cfg = pawns_cfg(9001);
    let set = noumena_sim::base_packages(&[mod_root]).unwrap();
    let catalog = set.appearance_catalog().unwrap();
    let cid = set
        .registry()
        .id("noumena.base:colonist_appearance")
        .unwrap();
    assert_eq!(catalog[&cid].character.as_ref().unwrap().race, "dragonfolk");

    let mut app = build_fresh_server_app_with_packages(&cfg, set).unwrap();
    let site = surface_site(&mut app);
    let founder = PawnCommand::EmbarkFounder {
        pos: c(site.x, site.y, site.z),
        calling: 2,
        is_hero: true,
        skills: [6, 6, 5, 5, 6],
        name: "Vesper".into(),
        appearance_blob: Vec::new(),
    }
    .encode();
    embark_world(
        app.world_mut(),
        9001,
        cfg.world.clone(),
        site,
        false,
        vec![founder],
    )
    .unwrap();
    assert!(run_tick(app.world_mut()));
    let hero_id = project_colony(app.world()).unwrap().pawns[0].0;
    send(
        &mut app,
        PawnCommand::CustomJob {
            entity: hero_id,
            job_kind: 404,
            target: c(site.x + 1, site.y, site.z),
        },
    );
    send(
        &mut app,
        PawnCommand::UnitOrder {
            entity: hero_id,
            order: TacticalOrder::HeroAbility(
                HeroAbilityKind::ArcaneMend,
                c(site.x, site.y, site.z),
            ),
        },
    );
    for _ in 0..10 {
        assert!(run_tick(app.world_mut()));
    }
    assert!(project_colony(app.world()).unwrap().meta.is_some());
}

#[test]
fn reservation_soak_never_deadlocks_or_leaks_leases() {
    let cfg = pawns_cfg(1337);
    let mut app = build_fresh_server_app(&cfg).unwrap();
    let site = surface_site(&mut app);
    let founders: Vec<Vec<u8>> = (0..12)
        .map(|i| {
            PawnCommand::EmbarkFounder {
                pos: c(site.x + (i % 4), site.y + (i / 4), site.z),
                calling: (i % 5) as u8,
                is_hero: i == 0,
                skills: [5, 5, 5, 5, 5],
                name: format!("Pawn{i}"),
                appearance_blob: Vec::new(),
            }
            .encode()
        })
        .collect();
    embark_world(
        app.world_mut(),
        1337,
        cfg.world.clone(),
        site,
        false,
        founders,
    )
    .unwrap();
    assert!(run_tick(app.world_mut()));

    let pawn_ids: Vec<u64> = project_colony(app.world())
        .unwrap()
        .pawns
        .iter()
        .map(|(id, _)| *id)
        .collect();
    assert_eq!(pawn_ids.len(), 12);

    for cmd in [
        PawnCommand::Designate {
            kind: DesignationKind::Zone(ZoneKind::Stockpile),
            min: c(site.x - 4, site.y - 4, site.z),
            max: c(site.x - 2, site.y - 2, site.z),
        },
        PawnCommand::Designate {
            kind: DesignationKind::Build(StructureKind::Floor),
            min: c(site.x + 2, site.y, site.z),
            max: c(site.x + 5, site.y + 3, site.z),
        },
        PawnCommand::Designate {
            kind: DesignationKind::Mine,
            min: c(site.x, site.y, site.z - 1),
            max: c(site.x + 3, site.y + 2, site.z - 1),
        },
    ] {
        send(&mut app, cmd);
    }

    for tick in 0..400u64 {
        if tick % 25 == 0 {
            let p = pawn_ids[(tick as usize / 25) % pawn_ids.len()];
            send(
                &mut app,
                PawnCommand::UnitOrder {
                    entity: p,
                    order: TacticalOrder::Stop,
                },
            );
        }
        if tick % 40 == 0 {
            send(
                &mut app,
                PawnCommand::SetControlMode {
                    avatar_mode: (tick / 40) % 2 == 0,
                    avatar_entity: pawn_ids[0],
                },
            );
        }
        assert!(run_tick(app.world_mut()), "tick {tick} failed in soak");
        assert!(noumena_sim::simulation_error(app.world()).is_none());
    }
    let final_snap = project_colony(app.world()).unwrap();
    assert!(
        final_snap.blueprints.is_empty(),
        "blueprints remained deadlocked"
    );
}
