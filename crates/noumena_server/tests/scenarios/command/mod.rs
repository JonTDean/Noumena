use super::*;

#[path = "../life/events.rs"]
mod events;
mod multiplayer;
#[path = "pawns.rs"]
mod pawns;
#[path = "../life/pawns_soak.rs"]
mod pawns_soak;
mod settlement;
mod worlds;

pub(crate) fn pawns_cfg(seed: u64) -> noumena_server::ServerConfig {
    noumena_server::ServerConfig {
        seed,
        pacing: noumena_sim::TickPacing::Unlimited,
        speed: noumena_sim::SimSpeed::X1,
        world: noumena_world::WorldConfig {
            width: 64,
            depth: 64,
            levels: 32,
            surface_level: 16,
            sea_level: 8,
        },
        ..Default::default()
    }
}

pub(crate) fn surface_site(app: &mut bevy_app::App) -> bevy_math::IVec3 {
    app.world_mut().resource_scope(
        |world, mut store: bevy_ecs::prelude::Mut<noumena_world::ChunkStore>| {
            let wg = world.resource::<noumena_world::WorldGen>();
            for dz in (1..wg.config.levels as i32 - 1).rev() {
                let p = bevy_math::IVec3::new(32, 32, dz);
                if store.tile(wg, p).is_walkable()
                    && !store.tile(wg, p - bevy_math::IVec3::Z).is_walkable()
                {
                    return p;
                }
            }
            bevy_math::IVec3::new(32, 32, wg.config.surface_level as i32)
        },
    )
}

pub(crate) fn c(x: i32, y: i32, z: i32) -> noumena_mod_sdk::Coord {
    noumena_mod_sdk::Coord { x, y, z }
}

pub(crate) fn send(app: &mut bevy_app::App, cmd: noumena_mod_sdk::schema::PawnCommand) {
    noumena_server::inject_player_command(app.world_mut(), cmd.encode()).unwrap();
}

pub(crate) fn founder_cmd(
    pos: bevy_math::IVec3,
    name: &str,
    calling: u8,
    is_hero: bool,
) -> Vec<u8> {
    noumena_mod_sdk::schema::PawnCommand::EmbarkFounder {
        pos: c(pos.x, pos.y, pos.z),
        calling,
        is_hero,
        skills: [6, 6, 5, 5, 4],
        name: name.into(),
        appearance_blob: b"human:male".to_vec(),
    }
    .encode()
}

#[test]
fn selected_package_roots_survive_fresh_save_and_configured_load() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(
        root.join("package.toml"),
        "id='test.cli'\nversion='1.0.0'\napi={major=0,minor=1}\n",
    )
    .unwrap();
    let path = root.join("saved");
    let save = path.to_str().unwrap();
    let package = root.to_str().unwrap();
    let fresh = stdout_of(&[
        "--seed",
        "1",
        "--ticks",
        "0",
        "--mod",
        package,
        "--save-on-exit",
        save,
    ]);
    assert_eq!(
        stdout_of(&["--load", save, "--ticks", "0", "--mod", package]),
        fresh
    );
    server()
        .args(["--load", save, "--ticks", "0"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("test.cli"));
}

#[test]
fn dedicated_console_reports_the_tick_boundary_reload_outcome() {
    let mut command = server();
    let result = command
        .args(["--dev-console", "--ticks", "3", "--tps", "20"])
        .write_stdin("reload\n")
        .assert();
    if cfg!(debug_assertions) {
        result
            .success()
            .stderr(predicate::str::contains("reloaded packages at tick"));
    } else {
        result
            .failure()
            .stderr(predicate::str::contains("development build"));
    }
}
