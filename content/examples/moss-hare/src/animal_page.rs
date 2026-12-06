use noumena_mod_sdk::{
    ComponentId, EntityId, FaultCode, HostError, HostResult, abi::Records, schema::Animal,
};

const ANIMAL_SCHEMA_VERSION: u32 = 1;

pub(super) fn first(
    bytes: &[u8],
    component: ComponentId,
) -> HostResult<Option<(EntityId, Animal)>> {
    let records = Records::decode(bytes)?;
    if records.component != component || records.version != ANIMAL_SCHEMA_VERSION {
        return Err(HostError::new(
            FaultCode::Incompatible,
            format!(
                "expected animal component {} schema {}, received component {} schema {}",
                component.0, ANIMAL_SCHEMA_VERSION, records.component.0, records.version,
            ),
        ));
    }
    records
        .iter()
        .next()
        .map(|r| Ok((r.entity, Animal::decode(r.payload)?)))
        .transpose()
}
