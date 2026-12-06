//! Shared native/component contract fixture for terminal outputs and refused typed submissions.
use noumena_mod_sdk::{
    Chunk, ComponentId, EntityId, FaultCode, Host, HostError, HostResult, MigrationHost, PlanHost,
    Rule,
    abi::{Command, MAX_HOST_CALLS, MAX_INVOCATION_BYTES},
    schema::DefinitionKey,
};

fn leave_bytes(
    host: &dyn PlanHost,
    system: &str,
    state: &[u8],
    remaining: usize,
) -> HostResult<()> {
    let mut bytes = MAX_INVOCATION_BYTES - system.len() - state.len() - remaining;
    // A lookup of one absent name transfers a 12-byte key, its name and a 4-byte None.
    while bytes > 0 {
        let charge = bytes.min(2 << 20);
        let key = DefinitionKey::Name("z".repeat(charge - 16));
        assert_eq!(host.definitions(&[key])?, [None]);
        bytes -= charge;
    }
    Ok(())
}

pub struct SubmitContract;
impl Rule for SubmitContract {
    fn initialize(&self, _: &mut dyn Host) -> HostResult<Vec<u8>> {
        Ok(vec![7])
    }
    fn plan(&self, host: &dyn PlanHost, system: &str, state: &[u8]) -> HostResult<Vec<Chunk>> {
        if system.ends_with(":many_chunks") {
            return Ok(vec![
                Chunk { x: 0, y: 0, z: 0 };
                noumena_mod_sdk::abi::MAX_FOOTPRINT_CHUNKS + 1
            ]);
        }
        if system.ends_with(":duplicate20") || system.ends_with(":duplicate32") {
            let remaining = if system.ends_with("20") { 20 } else { 32 };
            leave_bytes(host, system, state, remaining)?;
            return Ok(vec![Chunk { x: 0, y: 0, z: 0 }; 2]);
        }
        Ok(vec![])
    }
    fn run(&self, host: &mut dyn Host, system: &str, state: &[u8]) -> HostResult<Vec<u8>> {
        if system.ends_with(":state_ceiling") {
            let size = noumena_mod_sdk::abi::MAX_STATE_BYTES;
            leave_bytes(host, system, state, size)?;
            return Ok(vec![0xa5; size]);
        }
        if system.ends_with(":oversized_state") {
            leave_bytes(host, system, state, 20)?;
            return Ok(vec![0; noumena_mod_sdk::abi::MAX_STATE_BYTES + 1]);
        }
        let definition = host.definitions(&[DefinitionKey::Name("test.submit:marker".into())])?;
        let component = ComponentId(definition[0].as_ref().unwrap().id);
        host.submit(&[Command::Spawn {
            component,
            payload: &[7],
        }])?;
        if system.ends_with("full") {
            for _ in 2..MAX_HOST_CALLS {
                host.context()?;
            }
        }
        if system.ends_with(":panic_full") {
            panic!("fixture unwind with all calls spent");
        }
        if system.ends_with(":detail") {
            return Err(HostError::new(FaultCode::Malformed, "€".repeat(500)));
        }
        if system.ends_with(":detail_full") {
            return Err(HostError::new(FaultCode::Malformed, "fixture detail"));
        }
        let invalid = Command::Despawn {
            entity: EntityId::START,
        };
        let _ = host.submit(&[invalid]);
        if system.ends_with(":panic") {
            panic!("fixture unwind after refusal");
        }
        Ok(vec![9])
    }
    fn migrate(
        &self,
        _: &mut dyn MigrationHost,
        _: u32,
        _: u32,
        state: &[u8],
    ) -> HostResult<Vec<u8>> {
        Ok(state.to_vec())
    }
}
#[cfg(target_arch = "wasm32")]
noumena_mod_sdk::export_rule!(SubmitContract);
