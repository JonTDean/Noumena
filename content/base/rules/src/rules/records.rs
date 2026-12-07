use noumena_mod_sdk::{
    ComponentId, EntityId, Host, HostResult, PlanHost, Query,
    abi::{Command, MAX_RECORDS, Records},
};
use std::collections::BTreeSet;

/// Visit each matching record once, retaining its declaring component for subsequent writes.
pub(super) fn scan(
    host: &dyn PlanHost,
    components: &BTreeSet<u32>,
    due: Option<u64>,
    mut visit: impl FnMut(ComponentId, EntityId, &[u8]) -> HostResult<()>,
) -> HostResult<()> {
    for &component in components {
        let component = ComponentId(component);
        let mut after = EntityId::START;
        loop {
            let page = host.query(Query {
                component,
                after,
                limit: MAX_RECORDS as u32,
                due,
                bounds: None,
            })?;
            let records = Records::decode(&page.bytes)?;
            for record in records.iter() {
                visit(component, record.entity, record.payload)?;
            }
            let Some(next) = page.next else { break };
            after = next;
        }
    }
    Ok(())
}

pub(super) enum Edit<const N: usize> {
    Kill(EntityId),
    Update(ComponentId, EntityId, [u8; N]),
    Spawn(ComponentId, [u8; N]),
}
impl<const N: usize> Edit<N> {
    pub fn submit(host: &mut dyn Host, edits: &[Self]) -> HostResult<()> {
        for group in edits.chunks(MAX_RECORDS) {
            let commands = group
                .iter()
                .map(|edit| match edit {
                    Self::Kill(entity) => Command::Despawn { entity: *entity },
                    Self::Update(component, entity, payload) => Command::Put {
                        component: *component,
                        entity: *entity,
                        payload,
                    },
                    Self::Spawn(component, payload) => Command::Spawn {
                        component: *component,
                        payload,
                    },
                })
                .collect::<Vec<_>>();
            host.submit(&commands)?;
        }
        Ok(())
    }
}
