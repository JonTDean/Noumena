//! Real server components from core WAT, built as the host's own test fixtures build theirs: a
//! module under the API's `server-mod` world, which publishes an empty footprint and empty state
//! from its other exports and runs `body`.
use bevy_math::IVec3;
use std::path::Path;

/// A guest whose first run, its package state empty, submits `commands`, then queries the
/// records of the `fern` component and those of the `animal` component on `tile`, and keeps as
/// its state the IDs it spawned, the ferns' length and bytes and the animals' bytes; later runs
/// keep that state.
pub fn writer(commands: &[u8], fern: u32, animal: u32, tile: IVec3) -> Vec<u8> {
    let imports = r#"
  (import "noumena:api/server@0.1.0" "submit" (func $submit (param i32 i32 i32)))
  (import "noumena:api/server@0.1.0" "query-components"
    (func $query (param i32 i64 i32 i32 i64 i32 i32 i32 i32 i32 i32 i32 i32)))"#;
    let (bytes, len) = (escaped(commands), commands.len());
    // The tile as bounds: its corner, and the corner past it.
    let constants = |values: [i32; 6]| values.map(|v| format!("(i32.const {v})")).join(" ");
    let on = [tile.to_array(), (tile + IVec3::ONE).to_array()].concat();
    let (every, on) = (constants([0; 6]), constants(on.try_into().expect("six")));
    let query = |component, bounded, bounds: &str| {
        format!(
            "(call $query (i32.const {component}) (i64.const 0) (i32.const 8) (i32.const 0)
      (i64.const 0) (i32.const {bounded}) {bounds} (i32.const 2112))"
        )
    };
    let (ferns, animals) = (query(fern, 0, &every), query(animal, 1, &on));
    // The receipt's spawned IDs at 2052 and their count at 2056; a query's bytes at 2120 and
    // their length at 2124. State is gathered at 12 KiB.
    let body = format!(
        r#"(data (i32.const 4096) "{bytes}")
  (func $keep (param $at i32) (param $sized i32) (result i32)
    (local $n i32)
    (if (i32.load8_u (i32.const 2112)) (then unreachable))
    (local.set $n (i32.load (i32.const 2124)))
    (if (local.get $sized)
      (then
        (i32.store (local.get $at) (local.get $n))
        (local.set $at (i32.add (local.get $at) (i32.const 4)))))
    (memory.copy (local.get $at) (i32.load (i32.const 2120)) (local.get $n))
    (i32.add (local.get $at) (local.get $n)))
  (func (export "run-system") (param i32 i32) (param $state i32) (param $len i32) (result i32)
    (local $at i32)
    (if (local.get $len)
      (then (return (call $pub_state (local.get $state) (local.get $len)))))
    (call $submit (i32.const 4096) (i32.const {len}) (i32.const 2048))
    (if (i32.load8_u (i32.const 2048)) (then unreachable))
    (local.set $at (i32.mul (i32.load (i32.const 2056)) (i32.const 8)))
    (memory.copy (i32.const 12288) (i32.load (i32.const 2052)) (local.get $at))
    (local.set $at (i32.add (i32.const 12288) (local.get $at)))
    {ferns}
    (local.set $at (call $keep (local.get $at) (i32.const 1)))
    {animals}
    (local.set $at (call $keep (local.get $at) (i32.const 0)))
    (call $pub_state (i32.const 12288) (i32.sub (local.get $at) (i32.const 12288))))"#
    );
    server_component(imports, &body)
}

/// A guest whose runs keep no state and do nothing else.
pub fn idle() -> Vec<u8> {
    let run = r#"(func (export "run-system") (param i32 i32 i32 i32) (result i32)
    (call $pub_state (i32.const 0) (i32.const 0)))"#;
    server_component("", run)
}

/// The component whose core module imports `imports` beside state and footprint publishing,
/// allocates by bumping from 16 KiB and exports `body`'s `run-system`.
pub(super) fn server_component(imports: &str, body: &str) -> Vec<u8> {
    let core = format!(
        r#"(module
  (import "noumena:api/server@0.1.0" "publish-footprint"
    (func $pub_plan (param i32 i32) (result i32)))
  (import "noumena:api/server@0.1.0" "publish-state"
    (func $pub_state (param i32 i32) (result i32)))
  {imports}
  (memory (export "memory") 1)
  (global $bump (mut i32) (i32.const 16384))
  (func (export "cabi_realloc") (param i32 i32) (param $align i32) (param $len i32) (result i32)
    (local $ptr i32)
    (local.set $ptr
      (i32.and
        (i32.add (global.get $bump) (i32.sub (local.get $align) (i32.const 1)))
        (i32.xor (i32.sub (local.get $align) (i32.const 1)) (i32.const -1))))
    (global.set $bump (i32.add (local.get $ptr) (local.get $len)))
    (loop $grow
      (if (i32.gt_u (global.get $bump) (i32.shl (memory.size) (i32.const 16)))
        (then
          (if (i32.eq (memory.grow (i32.const 1)) (i32.const -1)) (then unreachable))
          (br $grow))))
    (local.get $ptr))
  (data (i32.const 0) "NF01\00\00\00\00")
  (func (export "initialize") (result i32) (call $pub_state (i32.const 0) (i32.const 0)))
  (func (export "plan") (param i32 i32 i32 i32) (result i32)
    (call $pub_plan (i32.const 0) (i32.const 8)))
  (func (export "migrate-state") (param i32 i32 i32 i32) (result i32)
    (call $pub_state (i32.const 0) (i32.const 0)))
  {body}
)"#
    );
    let mut resolve = wit_parser::Resolve::default();
    let wit = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../wit/api");
    let (package, _) = resolve.push_dir(&wit).expect("the API's WIT");
    let world = resolve.select_world(&[package], Some("server-mod"));
    let world = world.expect("the server world");
    let mut wasm = wat::parse_str(&core).expect("valid core WAT");
    let utf8 = wit_component::StringEncoding::UTF8;
    wit_component::embed_component_metadata(&mut wasm, &resolve, world, utf8, false)
        .expect("the world's metadata");
    wit_component::ComponentEncoder::default()
        .module(&wasm)
        .expect("a core module")
        .validate(true)
        .encode()
        .expect("a component")
}

/// `bytes` as the escapes of a WAT string.
fn escaped(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("\\{byte:02x}")).collect()
}
