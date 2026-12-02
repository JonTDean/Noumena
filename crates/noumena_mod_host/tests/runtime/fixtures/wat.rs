pub use wit_component::StringEncoding;

pub fn compile_wat(src: &str) -> Vec<u8> {
    wat::parse_str(src).expect("valid component WAT")
}

pub fn server_wat(
    extra_srv_imports: &str,
    extra_lowerings: &str,
    extra_core_exports: &str,
    extra_core_imports: &str,
    core_body: &str,
    run_post_return: Option<&str>,
) -> Vec<u8> {
    let post = run_post_return
        .map(|fn_name| format!("(post-return (core func $i \"{fn_name}\"))"))
        .unwrap_or_default();
    let src = format!(
        r#"(component
  (import "noumena:api/server@0.1.0" (instance $srv
    (export "publish-footprint" (func (param "bytes" (list u8)) (result u32)))
    (export "publish-state" (func (param "bytes" (list u8)) (result u32)))
    {extra_srv_imports}
  ))
  (alias export $srv "publish-footprint" (func $f_pub_plan))
  (alias export $srv "publish-state" (func $f_pub_state))
  (core module $mem_mod (memory (export "memory") 1))
  (core instance $mem_inst (instantiate $mem_mod))
  (alias core export $mem_inst "memory" (core memory $mem))
  (core func $c_pub_plan (canon lower (func $f_pub_plan) (memory $mem)))
  (core func $c_pub_state (canon lower (func $f_pub_state) (memory $mem)))
  {extra_lowerings}
  (core instance $host
    (export "memory" (memory $mem))
    (export "pub-plan" (func $c_pub_plan))
    (export "pub-state" (func $c_pub_state))
    {extra_core_exports}
  )
  (core module $guest
    (import "host" "memory" (memory 1))
    (import "host" "pub-plan" (func $pub_plan (param i32 i32) (result i32)))
    (import "host" "pub-state" (func $pub_state (param i32 i32) (result i32)))
    {extra_core_imports}
    (global $bump (mut i32) (i32.const 8192))
    (func (export "realloc") (param $old i32) (param $old_len i32) (param $align i32) (param $new_len i32) (result i32)
      (local $ptr i32)
      (local.set $ptr
        (i32.and
          (i32.add (global.get $bump) (i32.sub (local.get $align) (i32.const 1)))
          (i32.xor (i32.sub (local.get $align) (i32.const 1)) (i32.const -1))))
      (global.set $bump (i32.add (local.get $ptr) (local.get $new_len)))
      (loop $grow
        (if (i32.gt_u (global.get $bump) (i32.shl (memory.size) (i32.const 16)))
          (then
            (if (i32.eq (memory.grow (i32.const 1)) (i32.const -1))
              (then unreachable))
            (br $grow))))
      (local.get $ptr))
    {core_body}
  )
  (core instance $i (instantiate $guest (with "host" (instance $host))))
  (func (export "initialize") (result u32) (canon lift (core func $i "init")))
  (func (export "plan") (param "system" string) (param "state" (list u8)) (result u32)
    (canon lift (core func $i "plan") (memory $mem) (realloc (core func $i "realloc")) string-encoding=utf8))
  (func (export "run-system") (param "system" string) (param "state" (list u8)) (result u32)
    (canon lift (core func $i "run") (memory $mem) (realloc (core func $i "realloc")) string-encoding=utf8 {post}))
  (func (export "migrate-state") (param "from-version" u32) (param "to-version" u32) (param "state" (list u8)) (result u32)
    (canon lift (core func $i "migrate") (memory $mem) (realloc (core func $i "realloc"))))
)"#
    );
    compile_wat(&src)
}

pub const STUB_ENTRYPOINTS: &str = r#"
  (data (i32.const 0) "NF01\00\00\00\00")
  (func (export "init") (result i32) (call $pub_state (i32.const 0) (i32.const 0)))
  (func (export "plan") (param i32 i32 i32 i32) (result i32) (call $pub_plan (i32.const 0) (i32.const 8)))
  (func (export "migrate") (param i32 i32 i32 i32) (result i32) (call $pub_state (i32.const 0) (i32.const 0)))
"#;

pub fn core_server_wat(extra_imports: &str, body: &str) -> Vec<u8> {
    core_server_wat_encoded(StringEncoding::UTF8, extra_imports, body)
}

/// A server guest whose imports and exports lower strings in `encoding`.
pub fn core_server_wat_encoded(
    encoding: StringEncoding,
    extra_imports: &str,
    body: &str,
) -> Vec<u8> {
    server_world(encoding, BUMP_REALLOC, extra_imports, body)
}

/// A server guest whose `cabi_realloc` runs `realloc` instead of the bump allocator. `realloc`
/// sees `$old`, `$old_len`, `$align` and `$new_len`, and may use the `$ptr` local.
pub fn core_server_wat_realloc(realloc: &str, extra_imports: &str, body: &str) -> Vec<u8> {
    server_world(StringEncoding::UTF8, realloc, extra_imports, body)
}

fn server_world(
    encoding: StringEncoding,
    realloc: &str,
    extra_imports: &str,
    body: &str,
) -> Vec<u8> {
    encode_world_wat(
        encoding,
        realloc,
        "server-mod",
        &format!(
            r#"(import "noumena:api/server@0.1.0" "publish-footprint" (func $pub_plan (param i32 i32) (result i32)))
               (import "noumena:api/server@0.1.0" "publish-state" (func $pub_state (param i32 i32) (result i32)))
               {extra_imports}"#
        ),
        body,
    )
}

pub fn core_client_wat(extra_imports: &str, body: &str) -> Vec<u8> {
    encode_world_wat(
        StringEncoding::UTF8,
        BUMP_REALLOC,
        "client-mod",
        &format!(
            r#"(import "noumena:api/client@0.1.0" "publish-draws" (func $pub_draws (param i32 i32) (result i32)))
               {extra_imports}"#
        ),
        body,
    )
}

/// The default `cabi_realloc`: a bump allocator that grows memory as needed.
pub const BUMP_REALLOC: &str = r#"
    (local.set $ptr
      (i32.and
        (i32.add (global.get $bump) (i32.sub (local.get $align) (i32.const 1)))
        (i32.xor (i32.sub (local.get $align) (i32.const 1)) (i32.const -1))))
    (global.set $bump (i32.add (local.get $ptr) (local.get $new_len)))
    (loop $grow
      (if (i32.gt_u (global.get $bump) (i32.shl (memory.size) (i32.const 16)))
        (then
          (if (i32.eq (memory.grow (i32.const 1)) (i32.const -1))
            (then unreachable))
          (br $grow))))
    (local.get $ptr)"#;

fn encode_world_wat(
    encoding: StringEncoding,
    realloc: &str,
    world_name: &str,
    imports: &str,
    body: &str,
) -> Vec<u8> {
    let core = format!(
        r#"(module
  {imports}
  (memory (export "memory") 1)
  (global $bump (mut i32) (i32.const 16384))
  (func (export "cabi_realloc") (param $old i32) (param $old_len i32) (param $align i32) (param $new_len i32) (result i32)
    (local $ptr i32)
    {realloc})
  {body}
)"#
    );
    let mut resolve = wit_parser::Resolve::default();
    let (pkg, _) = resolve
        .push_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../wit/api"))
        .expect("parse wit/api");
    let world = resolve
        .select_world(&[pkg], Some(world_name))
        .expect("select world");
    let mut wasm = wat::parse_str(&core).expect("valid core WAT");
    wit_component::embed_component_metadata(&mut wasm, &resolve, world, encoding, false)
        .expect("embed wit metadata");
    wit_component::ComponentEncoder::default()
        .module(&wasm)
        .expect("component module")
        .validate(true)
        .encode()
        .expect("encode component")
}

pub const CORE_STUB_ENTRYPOINTS: &str = r#"
  (data (i32.const 0) "NF01\00\00\00\00")
  (func (export "initialize") (result i32) (call $pub_state (i32.const 0) (i32.const 0)))
  (func (export "plan") (param i32 i32 i32 i32) (result i32) (call $pub_plan (i32.const 0) (i32.const 8)))
  (func (export "migrate-state") (param i32 i32 i32 i32) (result i32) (call $pub_state (i32.const 0) (i32.const 0)))
"#;
