use super::wat::core_server_wat;
use noumena_mod_host::package::Registry;
use noumena_mod_sdk::{
    ComponentId, Coord, EntityId, SpeciesId,
    abi::{Command, encode_commands},
    schema::{Activity, Animal},
};

const IMPORTS: &str = r#"
(import "noumena:api/server@0.1.0" "submit" (func $submit (param i32 i32 i32)))
(import "noumena:api/server@0.1.0" "submit-migration" (func $migration (param i32 i32 i32)))
(import "noumena:api/server@0.1.0" "random" (func $random (param i64 i64 i32)))
(import "noumena:api/server@0.1.0" "events" (func $events (param i64 i32 i32 i32 i32 i32)))
"#;

pub fn component(reg: &Registry, migration: &str) -> Vec<u8> {
    let id = |name| reg.id(name).unwrap();
    let note = ComponentId(id("zz.test:note"));
    let fox = Animal {
        species: SpeciesId(id("zz.test:fox")),
        position: Coord {
            x: 40,
            y: 40,
            z: 18,
        },
        hunger: 1,
        fatigue: 0,
        age_ticks: 0,
        reproduce_after: 0,
        activity: match migration {
            "seek-generic" => Activity::Seeking(EntityId::new(9).unwrap()),
            "seek-animal" => Activity::Seeking(EntityId::new(10).unwrap()),
            "seek-retired" => Activity::Seeking(EntityId::new(1).unwrap()),
            "unissued-target" => Activity::Seeking(EntityId::new(11).unwrap()),
            _ => Activity::Wandering,
        },
        last_accounted: 42,
        next_update: 43,
    }
    .encode()
    .unwrap();
    let init = encode_commands(&[
        Command::Spawn {
            component: note,
            payload: b"four",
        },
        Command::Spawn {
            component: ComponentId(id("noumena.base:animal")),
            payload: &fox,
        },
    ])
    .unwrap();
    let topic = id("zz.test:notice");
    let event = encode_commands(&[Command::Event {
        topic,
        payload: b"e",
    }])
    .unwrap();
    let change = encode_commands(&[Command::Put {
        entity: EntityId::new(9).unwrap(),
        component: note,
        payload: b"m",
    }])
    .unwrap();
    let literal = |bytes: &[u8]| {
        bytes
            .iter()
            .map(|b| format!("\\{b:02x}"))
            .collect::<String>()
    };
    let (init_len, event_len, change_len) = (init.len(), event.len(), change.len());
    let (init, event, change) = (literal(&init), literal(&event), literal(&change));
    let migrate = match migration {
        "reject" => "unreachable".into(),
        "ignore" | "seek-generic" | "seek-animal" | "seek-retired" | "unissued-target" => {
            String::new()
        }
        "rewrite" => format!(
            "(call $migration (i32.const 1024) (i32.const {change_len}) (i32.const 2048)) (call $check)"
        ),
        _ => panic!("unknown test migration"),
    };
    let body = format!(
        r#"
(data (i32.const 0) "NF01\00\00\00\00")
(data (i32.const 128) "{init}")
(data (i32.const 512) "{event}")
(data (i32.const 1024) "{change}")
(func $check (if (i32.load8_u (i32.const 2048)) (then unreachable)))
(func (export "initialize") (result i32)
    (call $submit (i32.const 128) (i32.const {init_len}) (i32.const 2048)) (call $check)
    (call $pub_state (i32.const 3000) (i32.const 24)))
(func (export "plan") (param i32 i32 i32 i32) (result i32) (call $pub_plan (i32.const 0) (i32.const 8)))
(func (export "run-system") (param $system i32) (param $len i32) (param $state i32) (param i32) (result i32)
    (local $count i64)
    (if (i32.eq (local.get $len) (i32.const 13)) (then unreachable))
    (local.set $count (i64.load (local.get $state)))
    (call $random (i64.const 7) (local.get $count) (i32.const 2048)) (call $check)
    (i64.store (i32.const 3000) (i64.add (local.get $count) (i64.const 1)))
    (i64.store (i32.const 3008) (i64.load (i32.const 2056)))
    (call $events (i64.add (local.get $count) (i64.const 42)) (i32.const 1) (i32.const {topic}) (i32.const 0) (i32.const 1) (i32.const 2048)) (call $check)
    (i64.store (i32.const 3016) (i64.extend_i32_u (i32.load (i32.const 2056))))
    (call $submit (i32.const 512) (i32.const {event_len}) (i32.const 2048)) (call $check)
    (call $pub_state (i32.const 3000) (i32.const 24)))
(func (export "migrate-state") (param $from i32) (param $to i32) (param $state i32) (param $len i32) (result i32)
    (if (i32.or (i32.ne (local.get $from) (i32.const 1)) (i32.ne (local.get $to) (i32.const 2))) (then unreachable))
    {migrate}
    (call $pub_state (local.get $state) (local.get $len)))
"#
    );
    core_server_wat(IMPORTS, &body)
}
