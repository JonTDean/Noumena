use bevy::prelude::IVec3;
use noumena_mod_sdk::{
    Coord, SpeciesId,
    abi::{Command, encode_commands},
    schema::{Activity, Animal},
};
use std::{fs, path::Path};

#[allow(dead_code)]
#[path = "../../../../noumena_mod_host/tests/runtime/fixtures/wat.rs"]
mod wat;

pub(super) fn install(root: &Path, position: IVec3, entity: u64) -> (u32, u32) {
    let manifest = "id='z.fauna'\napi={major=0,minor=1}\nversion='1.0.0'\ndata=['species.toml']\nassets=['body.toml']\ndependencies={'noumena.base'='*'}\n";
    fs::write(root.join("package.toml"), manifest).unwrap();
    fs::write(
        root.join("body.toml"),
        "[[quad]]\nbounds=[0.1,0.2,0.8,0.9]\nrgba=[255,0,255,255]\n",
    )
    .unwrap();
    let mut data = (0..260)
        .map(|i| format!("[[definitions]]\nid='z.fauna:a{i}'\nkind='event'\n"))
        .collect::<String>();
    let base = include_str!("../../../../../content/base/data/ecology.toml");
    let (_, profile) = base
        .split_once("[definitions.profile]\nname = \"noumena.base:meadow_grazer\"")
        .unwrap();
    data.push_str("[[definitions]]\nid='z.fauna:body'\nkind='appearance'\nasset='body.toml'\n[[definitions]]\nid='z.fauna:fox'\nkind='species'\ncomponent='noumena.base:animal'\nappearance='z.fauna:body'\n[definitions.profile]\nname='noumena.base:meadow_grazer'\n");
    data.push_str(profile);
    fs::write(root.join("species.toml"), data).unwrap();
    let set = noumena_sim::base_packages(&[root.into()]).unwrap();
    let id = |name| set.registry().id(name).unwrap();
    let species = id("z.fauna:fox");
    let animal = Animal {
        species: SpeciesId(species),
        position: Coord {
            x: position.x,
            y: position.y,
            z: position.z,
        },
        hunger: 17,
        fatigue: 420,
        age_ticks: 27,
        reproduce_after: 512,
        activity: Activity::Resting,
        last_accounted: 0,
        next_update: 1,
    };
    let commands = encode_commands(&[Command::Spawn {
        component: noumena_mod_sdk::ComponentId(id("noumena.base:animal")),
        payload: &animal.encode().unwrap(),
    }])
    .unwrap();
    let bytes = commands
        .iter()
        .map(|b| format!("\\{b:02x}"))
        .collect::<String>();
    let body = wat::CORE_STUB_ENTRYPOINTS.replace("(func (export \"initialize\") (result i32)", &format!("(data (i32.const 2048) \"{bytes}\") (func (export \"initialize\") (result i32) (call $submit (i32.const 2048) (i32.const {}) (i32.const 1000)) (if (i32.load8_u (i32.const 1000)) (then unreachable))", commands.len()));
    let body = body.replacen(
        "(call $pub_state (i32.const 0) (i32.const 0))",
        "(call $pub_state (i32.const 900) (i32.const 14))",
        1,
    );
    let body = format!(
        "(data (i32.const 900) \"private marker\") {body} (func (export \"run-system\") (param i32 i32 i32 i32) (result i32) unreachable)"
    );
    fs::write(
        root.join("server.wasm"),
        wat::core_server_wat(
            r#"(import "noumena:api/server@0.1.0" "submit" (func $submit (param i32 i32 i32)))"#,
            &body,
        ),
    )
    .unwrap();
    let client = include_str!("input.wat").replace("ENTITY", &entity.to_string());
    fs::write(root.join("client.wasm"), wat::core_client_wat("", &client)).unwrap();
    fs::write(
        root.join("package.toml"),
        format!("server='server.wasm'\nclient='client.wasm'\n{manifest}"),
    )
    .unwrap();
    (species, id("z.fauna:body"))
}

pub(super) fn change_client(root: &Path, entity: u64) {
    let body = include_str!("input.wat")
        .replace("ENTITY", &entity.to_string())
        .replace("i32.const 65535", "i32.const 0xff0000ff");
    fs::write(root.join("client.wasm"), wat::core_client_wat("", &body)).unwrap();
}
