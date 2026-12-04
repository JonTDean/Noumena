//! Real server components from core WAT: a module under the API's `server-mod` world, which
//! publishes an empty footprint and empty state from its other exports and runs `body`.
use std::path::Path;

/// The component whose core module imports `imports` beside state and footprint publishing,
/// allocates by bumping from 16 KiB and exports `body`'s `run-system`.
pub fn server_component(imports: &str, body: &str) -> Vec<u8> {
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
pub fn escaped(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("\\{byte:02x}")).collect()
}
