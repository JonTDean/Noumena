use noumena_mod_sdk::{ComponentId, Host, HostResult, abi::Records};
pub const COMPONENT: &str = "noumena.base:synthetic_pawn";
pub const LIMIT: u32 = 1000;

pub fn evaluate(_: &mut dyn Host, _: ComponentId, rows: &Records<'_>) -> HostResult<u64> {
    Ok(rows
        .iter()
        .map(|r| u64::from_le_bytes(r.payload.try_into().unwrap()))
        .sum())
}
