//! A real guest, a WASM component, through the engine's adapter: in one batch it moves, clears
//! and sows base plants, sows a plant of `t.m`'s own species, spawns a generic record and moves
//! an animal, its spawns taking the next IDs of the one space ecology records and mod entities
//! share; then it reads its own species' staged records back, and keeps what it found.
mod wat;

use super::ecology_app;
use super::writes::plants;
use super::writes::writer::{ANIMAL, PLANT, animal_payload, plant_payload};
use crate::fixtures::Inert;
use crate::package::write_test_mod;
use crate::{status, ticks};
use bevy_app::App;
use noumena_mod_host::package::{PackageSet, Registry};
use noumena_mod_host::runtime::{NativeRule, Runtime, SandboxEngine, SystemStatus};
use noumena_mod_sdk::abi::{Command, Records, encode_commands};
use noumena_mod_sdk::{ComponentId, EntityId, SpeciesId};
use noumena_sim::ecology::{Animal, EcologyState, Plant};
use noumena_sim::{ModRuntime, ModStorage, install_mods};
use std::{collections::BTreeMap, fs, path::Path, path::PathBuf, sync::Arc};

/// The base package and `t.m`, whose systems are those of a guest running `body` if given.
fn roots(dir: &Path, server: Option<Vec<u8>>) -> Vec<PathBuf> {
    let root = write_test_mod(dir);
    if let Some(server) = server {
        let manifest = fs::read_to_string(root.join("package.toml")).expect("manifest");
        let manifest = manifest.replacen("data = ", "server = 'server.wasm'\ndata = ", 1);
        fs::write(root.join("package.toml"), manifest).expect("manifest");
        fs::write(root.join("server.wasm"), server).expect("component");
    }
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base");
    vec![base, root]
}

/// A guest whose first run, its package state empty, submits `commands`, then queries the
/// records of `component` and keeps the IDs it spawned and the records' bytes as its state;
/// later runs keep that state.
fn guest(commands: &[u8], component: u32) -> Vec<u8> {
    let imports = r#"
  (import "noumena:api/server@0.1.0" "submit" (func $submit (param i32 i32 i32)))
  (import "noumena:api/server@0.1.0" "query-components"
    (func $query (param i32 i64 i32 i32 i64 i32 i32 i32 i32 i32 i32 i32 i32)))"#;
    let (bytes, len) = (wat::escaped(commands), commands.len());
    // The receipt's spawned IDs at 2052 and their count at 2056; the batch's bytes at 2120 and
    // their length at 2124. State is gathered at 12 KiB.
    let body = format!(
        r#"(data (i32.const 4096) "{bytes}")
  (func (export "run-system") (param i32 i32) (param $state i32) (param $len i32) (result i32)
    (local $ids i32)
    (if (local.get $len)
      (then (return (call $pub_state (local.get $state) (local.get $len)))))
    (call $submit (i32.const 4096) (i32.const {len}) (i32.const 2048))
    (if (i32.load8_u (i32.const 2048)) (then unreachable))
    (call $query (i32.const {component}) (i64.const 0) (i32.const 8) (i32.const 0)
      (i64.const 0) (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 0) (i32.const 0)
      (i32.const 0) (i32.const 0) (i32.const 2112))
    (if (i32.load8_u (i32.const 2112)) (then unreachable))
    (local.set $ids (i32.mul (i32.load (i32.const 2056)) (i32.const 8)))
    (memory.copy (i32.const 12288) (i32.load (i32.const 2052)) (local.get $ids))
    (memory.copy (i32.add (i32.const 12288) (local.get $ids))
      (i32.load (i32.const 2120)) (i32.load (i32.const 2124)))
    (call $pub_state (i32.const 12288) (i32.add (local.get $ids) (i32.load (i32.const 2124)))))"#
    );
    wat::server_component(imports, &body)
}

/// Installs the base package, its rules inert, and `t.m` as `guest`.
fn install(app: &mut App, guest: Vec<u8>) {
    let dir = tempfile::tempdir().expect("temp dir");
    let set = PackageSet::load(&roots(dir.path(), Some(guest))).expect("valid package set");
    let natives = BTreeMap::from([("noumena.base".to_owned(), Box::new(Inert) as NativeRule)]);
    let engine = SandboxEngine::new().expect("sandbox engine");
    let runtime = Runtime::from_package_set(&engine, &set, natives).expect("runtime");
    let faults = install_mods(app.world_mut(), runtime, Arc::new(set)).expect("installed");
    assert!(faults.is_empty(), "{faults:?}");
}

fn id(registry: &Registry, name: &str) -> u32 {
    registry.id(name).expect("a definition")
}

#[test]
fn a_wasm_guest_writes_and_reads_mixed_records_through_the_adapter() {
    let dir = tempfile::tempdir().expect("temp dir");
    let set = PackageSet::load(&roots(dir.path(), None)).expect("valid package set");
    let component = |name| ComponentId(id(set.registry(), name));
    let mut app = ecology_app();
    let ecology = app.world().resource::<EcologyState>();
    // A plant moves onto the tile of one cleared, another is sown where it stood, a bracken
    // takes a third plant's place and an animal walks onto it; and a note is spawned.
    let [(moved, a), (cleared, b), (replaced, c)] = plants(ecology, 1);
    let away = Plant {
        position: b.position,
        ..a
    };
    let bracken = Plant {
        species: SpeciesId(id(set.registry(), "t.m:bracken")),
        ..c
    };
    let not_due = |(_, animal): &(&u64, &Animal)| animal.next_update > 1;
    let (&walker, animal) = ecology.animals().iter().find(not_due).expect("an animal");
    let walked = Animal {
        position: c.position,
        ..*animal
    };
    // The ecology has issued five IDs no record holds now, as of plants born and dead since
    // mods last ran: the guest's spawns take the IDs after them.
    let issued = ecology.last_id() + 5;
    let new = issued + 1;
    let entity = |raw| EntityId::new(raw).expect("an entity");
    let [plant, fern] = [PLANT, "t.m:fern"].map(component);
    let payloads = [&away, &a, &bracken].map(plant_payload);
    let (walked_payload, note) = (animal_payload(&walked), [7; 8]);
    let commands = encode_commands(&[
        Command::Remove {
            entity: entity(cleared),
            component: plant,
        },
        Command::Put {
            entity: entity(moved),
            component: plant,
            payload: &payloads[0],
        },
        Command::Spawn {
            component: plant,
            payload: &payloads[1],
        },
        Command::Remove {
            entity: entity(replaced),
            component: plant,
        },
        Command::Spawn {
            component: fern,
            payload: &payloads[2],
        },
        Command::Spawn {
            component: component("t.m:note"),
            payload: &note,
        },
        Command::Put {
            entity: entity(walker),
            component: component(ANIMAL),
            payload: &walked_payload,
        },
    ])
    .expect("valid commands");
    install(&mut app, guest(&commands, fern.0));
    let mut ecology = app.world_mut().resource_mut::<EcologyState>();
    ecology.reserve_through(issued);
    ticks(&mut app, 1);
    for system in ["t.m:far", "t.m:sow", "t.m:graze"] {
        assert_eq!(
            status(&app, system),
            Some(SystemStatus::Enabled),
            "{system}"
        );
    }
    // The spawns took the next three IDs, and the guest read its bracken back as staged.
    let world = app.world();
    let state = world
        .resource::<ModRuntime>()
        .state()
        .package("t.m")
        .expect("state");
    let (ids, found) = state.split_at(24);
    let spawned = [new, new + 1, new + 2];
    assert_eq!(ids, spawned.map(u64::to_le_bytes).concat());
    let found = Records::decode(found).expect("records");
    let found: Vec<_> = (found.iter())
        .map(|r| (r.entity.get(), r.payload.to_vec()))
        .collect();
    assert_eq!(found, [(new + 1, payloads[2].clone())]);
    // The ecology and the store hold the batch as committed.
    let ecology = world.resource::<EcologyState>();
    let plants = ecology.plants();
    assert_eq!((plants.get(&cleared), plants.get(&replaced)), (None, None));
    assert_eq!(plants.get(&moved), Some(&away));
    assert_eq!(
        (plants.get(&new), plants.get(&(new + 1))),
        (Some(&a), Some(&bracken))
    );
    assert_eq!(ecology.animals().get(&walker), Some(&walked));
    let storage = &world.resource::<ModStorage>().components;
    let note_id = component("t.m:note");
    assert_eq!(storage.get(note_id, entity(new + 2)), Some(&note[..]));
}
