use super::{
    InvocationData,
    server_services::register_services,
    wit::{
        WitBatch, WitContext, WitDefinition, WitDefinitionKey, WitQuery, WitWorldInfo,
        definition_wire_bytes,
    },
};
use crate::runtime::{bounded_text, slot::InvocationHost};
use noumena_mod_sdk::{
    ComponentId, EntityId, FaultCode, HostError, HostResult, Query, abi::MAX_RECORDS,
    schema::DefinitionKey,
};
use wasmtime::{
    OutOfMemory, StoreContextMut, Trap,
    component::{LinkerInstance, WasmList},
};

pub fn register_reads<H: InvocationHost + 'static>(
    inst: &mut LinkerInstance<'_, InvocationData<H>>,
) -> HostResult<()> {
    inst.func_wrap("get-context", |mut cx, (): ()| {
        let res = (|| -> HostResult<WitContext> {
            let data = cx.data_mut();
            data.begin_plan_read()?;
            data.charge_bytes(16)?;
            let ctx = data.host_ref()?.context()?;
            Ok(WitContext {
                seed: ctx.seed,
                tick: ctx.tick,
            })
        })();
        Ok((cx.data_mut().map_read_result(res),))
    })
    .map_err(link_err)?;

    inst.func_wrap("get-world", |mut cx, (): ()| {
        let res = (|| -> HostResult<WitWorldInfo> {
            let data = cx.data_mut();
            data.begin_plan_read()?;
            data.charge_bytes(80)?; // canonical world-info
            Ok(data.host_ref()?.world()?.into())
        })();
        Ok((cx.data_mut().map_read_result(res),))
    })
    .map_err(link_err)?;

    inst.func_wrap(
        "definitions",
        |mut cx, (keys,): (WasmList<WitDefinitionKey>,)| {
            let res = (|| -> HostResult<Vec<Option<WitDefinition>>> {
                cx.data_mut().begin_plan_read()?;
                if keys.len() > MAX_RECORDS {
                    return Err(HostError::new(FaultCode::Limit, "definition key count"));
                }
                cx.data_mut().charge_bytes(keys.len() * 12)?;
                // Lifting a name costs hostcall fuel per guest byte, so the remaining allowance
                // bounds what can be lifted before anything is charged. A transcoded name (UTF-16
                // or Latin-1 guests) can expand at most twofold before its decoded length is charged.
                let configured = cx.hostcall_fuel();
                cx.set_hostcall_fuel(cx.data().budget.remaining());
                let decoded = lift_keys(&mut cx, &keys);
                cx.set_hostcall_fuel(configured);
                let decoded = decoded?;
                let defs = cx.data_mut().host_ref()?.definitions(&decoded)?;
                let out_bytes: usize = defs.iter().map(definition_wire_bytes).sum();
                cx.data_mut().charge_bytes(out_bytes)?;
                Ok(defs.into_iter().map(|d| d.map(Into::into)).collect())
            })();
            Ok((cx.data_mut().map_read_result(res),))
        },
    )
    .map_err(link_err)?;

    inst.func_wrap("query-components", |mut cx, (req,): (WitQuery,)| {
        let res = (|| -> HostResult<WitBatch> {
            let data = cx.data_mut();
            data.begin_plan_read()?;
            data.charge_bytes(72)?; // canonical query
            let after = if req.after == 0 {
                EntityId::START
            } else {
                EntityId::new(req.after)?
            };
            let query = Query {
                component: ComponentId(req.component),
                after,
                limit: req.limit,
                due: req.due,
                bounds: req.bounds.map(Into::into),
            };
            query.validate()?;
            let batch = data.host_ref()?.query(query)?;
            data.charge_bytes(batch.bytes.len() + 16)?;
            Ok(WitBatch {
                bytes: batch.bytes,
                next: batch.next.map(EntityId::get),
            })
        })();
        Ok((cx.data_mut().map_read_result(res),))
    })
    .map_err(link_err)?;

    register_services(inst)
}

fn lift_keys<H: InvocationHost + 'static>(
    cx: &mut StoreContextMut<'_, InvocationData<H>>,
    keys: &WasmList<WitDefinitionKey>,
) -> HostResult<Vec<DefinitionKey>> {
    let raw: Vec<WitDefinitionKey> = keys
        .iter(&mut *cx)
        .map_err(lift_err)?
        .collect::<Result<_, _>>()
        .map_err(lift_err)?;
    let mut decoded = Vec::with_capacity(raw.len());
    for key in raw {
        decoded.push(match key {
            WitDefinitionKey::Id(id) => DefinitionKey::Id(id),
            WitDefinitionKey::Name(name) => {
                let name = name.to_str(&*cx).map_err(lift_err)?.into_owned();
                cx.data_mut().charge_bytes(name.len())?;
                DefinitionKey::Name(name)
            }
        });
    }
    Ok(decoded)
}

/// A guest value that could not be lifted: over the call's transfer allowance, out of host
/// memory, or malformed.
pub(super) fn lift_err(err: wasmtime::Error) -> HostError {
    let code = if matches!(err.downcast_ref(), Some(Trap::HostcallFuelExhausted)) {
        FaultCode::Limit
    } else if err.is::<OutOfMemory>() {
        FaultCode::Memory
    } else {
        FaultCode::Malformed
    };
    HostError::new(code, bounded_text(&err))
}

pub(super) fn link_err(err: wasmtime::Error) -> HostError {
    HostError::new(FaultCode::Incompatible, bounded_text(&err))
}
