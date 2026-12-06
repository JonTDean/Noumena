use noumena_mod_sdk::{
    ComponentId, Host, HostResult,
    abi::{Command, Records},
};
pub const COMPONENT: &str = "noumena.base:synthetic_pawn";
pub const LIMIT: u32 = 1;

pub fn evaluate(
    host: &mut dyn Host,
    component: ComponentId,
    rows: &Records<'_>,
) -> HostResult<u64> {
    let row = rows.iter().next().unwrap();
    let balance = u64::from_le_bytes(row.payload.try_into().unwrap()) + 1;
    host.submit(&[Command::Put {
        entity: row.entity,
        component,
        payload: &balance.to_le_bytes(),
    }])?;
    Ok(balance)
}
