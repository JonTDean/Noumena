use super::server;
use crate::{Chunk, HostResult, schema::encode_footprint};

pub fn publish_state(result: HostResult<Vec<u8>>) -> u32 {
    match result {
        Ok(bytes) => server::publish_state(&bytes),
        Err(error) => server::publish_fault(error.code as u32, error.diagnostic().as_bytes()),
    }
}
pub fn publish_plan(result: HostResult<Vec<Chunk>>) -> u32 {
    match result {
        Ok(chunks) => match encode_footprint(&chunks) {
            Ok(bytes) => server::publish_footprint(&bytes),
            Err(_) => server::refuse_footprint(chunks.len().try_into().unwrap_or(u32::MAX)),
        },
        Err(error) => server::publish_fault(error.code as u32, error.diagnostic().as_bytes()),
    }
}

/// Export a server rule expression (typically a unit struct) from a wasm32 cdylib.
/// Each lifecycle call receives a phase-specific host and publishes exactly one successful result.
#[macro_export]
macro_rules! export_rule {
    ($rule:expr) => {
        struct NoumenaServerGuest;
        impl $crate::guest::bindings::server::Guest for NoumenaServerGuest {
            fn initialize()->u32 {
                use $crate::guest::bridge::{GuestHost,publish_state};
                let mut host=GuestHost::default();
                let result=$crate::Rule::initialize(&$rule,&mut host);
                publish_state(host.finish(result))
            }
            fn plan(system:String,state:Vec<u8>)->u32 {
                use $crate::guest::bridge::{GuestHost,publish_plan};
                let host=GuestHost::default();
                publish_plan($crate::Rule::plan(&$rule,&host,&system,&state))
            }
            fn run_system(system:String,state:Vec<u8>)->u32 {
                use $crate::guest::bridge::{GuestHost,publish_state};
                let mut host=GuestHost::default();
                let result=$crate::Rule::run(&$rule,&mut host,&system,&state);
                publish_state(host.finish(result))
            }
            fn migrate_state(from:u32,to:u32,state:Vec<u8>)->u32 {
                use $crate::guest::bridge::{GuestHost,publish_state};
                let mut host=GuestHost::default();
                let result=$crate::Rule::migrate(&$rule,&mut host,from,to,&state);
                publish_state(host.finish(result))
            }
        }
        $crate::guest::bindings::server::export_server!(NoumenaServerGuest with_types_in $crate::guest::bindings::server);
    };
}
