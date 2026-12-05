//! Shared native/component contract fixture for a refused typed submission.
use noumena_mod_sdk::{
    Chunk, ComponentId, EntityId, FaultCode, Host, HostError, HostResult, MigrationHost, PlanHost,
    Rule,
    abi::{Command, MAX_HOST_CALLS},
    schema::DefinitionKey,
};

pub struct SubmitContract;
impl Rule for SubmitContract {
    fn initialize(&self, _: &mut dyn Host) -> HostResult<Vec<u8>> {
        Ok(vec![7])
    }
    fn plan(&self, _: &dyn PlanHost, _: &str, _: &[u8]) -> HostResult<Vec<Chunk>> {
        Ok(vec![])
    }
    fn run(&self, host: &mut dyn Host, system: &str, _: &[u8]) -> HostResult<Vec<u8>> {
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
