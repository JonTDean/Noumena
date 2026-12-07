use noumena_mod_sdk::{ComponentId, Host, HostResult, abi::Records, schema::Animal};
pub const COMPONENT: &str = "noumena.base:animal";
pub const LIMIT: u32 = 64;

pub fn evaluate(_: &mut dyn Host, _: ComponentId, rows: &Records<'_>) -> HostResult<u64> {
    rows.iter().try_fold(0, |sum, row| {
        let animal = Animal::decode(row.payload)?;
        Ok(sum + row.entity.get() + u64::from(animal.age_ticks))
    })
}
