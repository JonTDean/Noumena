//! Shared lifecycle for the three scale workloads. The package supplies its own measurement.
mod workload;
use noumena_mod_sdk::{
    Chunk, ComponentId, EntityId, Host, HostError, HostResult, MigrationHost, PlanHost, Query,
    Rule, abi::Records, schema::DefinitionKey,
};

struct Workload;

impl Rule for Workload {
    fn initialize(&self, host: &mut dyn Host) -> HostResult<Vec<u8>> {
        let key = DefinitionKey::Name(workload::COMPONENT.into());
        let defs = host.definitions(&[key])?;
        let id = defs[0]
            .as_ref()
            .ok_or_else(|| {
                HostError::new(
                    noumena_mod_sdk::FaultCode::Malformed,
                    "missing fixture component",
                )
            })?
            .id;
        Ok(id.to_le_bytes().to_vec())
    }

    fn plan(&self, _: &dyn PlanHost, _: &str, _: &[u8]) -> HostResult<Vec<Chunk>> {
        Ok(Vec::new())
    }

    fn run(&self, host: &mut dyn Host, _: &str, state: &[u8]) -> HostResult<Vec<u8>> {
        let component = ComponentId(u32::from_le_bytes(state[..4].try_into().unwrap()));
        let tick = host.context()?.tick;
        let page = host.query(Query {
            component,
            after: EntityId::START,
            limit: workload::LIMIT,
            due: None,
            bounds: None,
        })?;
        let rows = Records::decode(&page.bytes)?;
        if rows.component != component
            || rows.version != 1
            || rows.iter().len() != workload::LIMIT as usize
        {
            return Err(HostError::new(
                noumena_mod_sdk::FaultCode::Malformed,
                "unexpected measurement page",
            ));
        }
        let value = workload::evaluate(host, component, &rows)?;
        // Returning to this import proves the guest received and consumed the full page.
        if host.context()?.tick != tick {
            return Err(HostError::new(
                noumena_mod_sdk::FaultCode::Malformed,
                "tick changed during query",
            ));
        }
        let mut out = state[..4].to_vec();
        for field in [
            tick,
            rows.iter().len() as u64,
            page.bytes.len() as u64,
            value,
        ] {
            out.extend_from_slice(&field.to_le_bytes());
        }
        Ok(out)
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
noumena_mod_sdk::export_rule!(Workload);
