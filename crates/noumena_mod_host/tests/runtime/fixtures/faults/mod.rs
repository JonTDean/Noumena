//! Shared guests for the sandbox and server package admission tests.
use super::wat::{STUB_ENTRYPOINTS, server_wat};

fn guest(body: &str) -> Vec<u8> {
    let run = format!(
        r#"{STUB_ENTRYPOINTS}
        (func (export "run") (param i32 i32 i32 i32) (result i32) {body})"#
    );
    server_wat("", "", "", "", &run, None)
}

pub fn looping() -> Vec<u8> {
    guest("(loop $inf (br $inf)) (i32.const 0)")
}

pub fn memory_growth() -> Vec<u8> {
    guest(
        "(if (i32.eq (memory.grow (i32.const 1025)) (i32.const -1)) (then unreachable))
           (call $pub_state (i32.const 0) (i32.const 0))",
    )
}

pub fn trap() -> Vec<u8> {
    guest("unreachable")
}
