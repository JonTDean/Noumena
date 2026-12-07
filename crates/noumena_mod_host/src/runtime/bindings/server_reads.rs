use super::{
    InvocationData, Refusal,
    server_services::register_services,
    wit::{WitBatch, WitContext, WitDefinition, WitDefinitionKey, WitQuery, WitWorldInfo, sizes},
};
use crate::runtime::{bounded_text, machine_failure, slot::InvocationHost};
use noumena_mod_sdk::{
    ComponentId, EntityId, FaultCode, HostError, HostResult, Query, guest::checks,
    schema::DefinitionKey,
};
use wasmtime::{
    StoreContextMut, Trap,
    component::{LinkerInstance, WasmList},
};

pub fn register_reads<H: InvocationHost + 'static>(
    inst: &mut LinkerInstance<'_, InvocationData<H>>,
) -> HostResult<()> {
    inst.func_wrap("get-context", |mut cx, (): ()| {
        let res = (|| -> HostResult<WitContext> {
            let data = cx.data_mut();
            data.begin_plan_read()?;
            data.charge_bytes(sizes::CONTEXT)?;
            let ctx = data.host_ref()?.context()?;
            Ok(WitContext {
                seed: ctx.seed,
                tick: ctx.tick,
            })
        })();
        Ok((cx.data_mut().map_read_result(res)?,))
    })
    .map_err(link_err)?;

    inst.func_wrap("get-world-metadata", |mut cx, (): ()| {
        use super::wit::WitWorldMetadata;
        let res = (|| -> HostResult<WitWorldMetadata> {
            let data = cx.data_mut();
            data.begin_plan_read()?;
            data.charge_bytes(sizes::WORLD_METADATA)?;
            let m = data.host_ref()?.world_metadata()?;
            Ok(WitWorldMetadata {
                definitions: m.definitions,
                plants_per_chunk: m.plants_per_chunk,
                animals_per_chunk: m.animals_per_chunk,
                last_entity: m.last_entity,
            })
        })();
        Ok((cx.data_mut().map_read_result(res)?,))
    })
    .map_err(link_err)?;

    inst.func_wrap("get-world", |mut cx, (): ()| {
        let res = (|| -> HostResult<WitWorldInfo> {
            let data = cx.data_mut();
            data.begin_plan_read()?;
            data.charge_bytes(sizes::WORLD_INFO)?;
            Ok(data.host_ref()?.world()?.into())
        })();
        Ok((cx.data_mut().map_read_result(res)?,))
    })
    .map_err(link_err)?;

    inst.func_wrap(
        "definitions",
        |mut cx, (keys,): (WasmList<WitDefinitionKey>,)| {
            let res = (|| -> Result<Vec<Option<WitDefinition>>, Refusal> {
                cx.data_mut().begin_plan_read()?;
                checks::definition_count(keys.len())?;
                cx.data_mut()
                    .charge_bytes(keys.len() * sizes::DEFINITION_KEY)?;
                // Lifting a name costs hostcall fuel per guest byte, so the remaining allowance
                // bounds what can be lifted before anything is charged. A transcoded name (UTF-16
                // or Latin-1 guests) can expand at most twofold before its decoded length is charged.
                let configured = cx.hostcall_fuel();
                cx.set_hostcall_fuel(cx.data().budget.remaining());
                let decoded = lift_keys(&mut cx, &keys);
                cx.set_hostcall_fuel(configured);
                let decoded = decoded?;
                let defs = cx.data_mut().host_ref()?.definitions(&decoded)?;
                let out_bytes: usize = defs.iter().map(sizes::definition).sum();
                cx.data_mut().charge_bytes(out_bytes)?;
                Ok(defs.into_iter().map(|d| d.map(Into::into)).collect())
            })();
            Ok((cx.data_mut().map_read_result(res)?,))
        },
    )
    .map_err(link_err)?;

    inst.func_wrap("query-components", |mut cx, (req,): (WitQuery,)| {
        let res = (|| -> HostResult<WitBatch> {
            let data = cx.data_mut();
            data.begin_plan_read()?;
            data.charge_bytes(sizes::QUERY)?;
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
            data.charge_bytes(sizes::batch(&batch))?;
            Ok(WitBatch {
                bytes: batch.bytes,
                next: batch.next.map(EntityId::get),
            })
        })();
        Ok((cx.data_mut().map_read_result(res)?,))
    })
    .map_err(link_err)?;

    register_services(inst)
}

fn lift_keys<H: InvocationHost + 'static>(
    cx: &mut StoreContextMut<'_, InvocationData<H>>,
    keys: &WasmList<WitDefinitionKey>,
) -> Result<Vec<DefinitionKey>, Refusal> {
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

/// A guest value that could not be lifted: over the call's transfer allowance or malformed, the
/// guest's fault; out of host memory, the engine's own failure.
pub(super) fn lift_err(err: wasmtime::Error) -> Refusal {
    let code = if matches!(err.downcast_ref(), Some(Trap::HostcallFuelExhausted)) {
        FaultCode::Limit
    } else if machine_failure(&err) {
        return Refusal::Engine(err);
    } else {
        FaultCode::Malformed
    };
    Refusal::Fault(HostError::new(code, bounded_text(&err)))
}

pub(super) fn link_err(err: wasmtime::Error) -> HostError {
    HostError::new(FaultCode::Incompatible, bounded_text(&err))
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasmtime::OutOfMemory;

    #[test]
    fn the_engines_own_failure_to_lift_traps_and_latches_nothing() {
        let mut data = InvocationData::<()>::empty();
        let oom = || lift_err(OutOfMemory::new(64).into());
        let read = data.map_read_result::<()>(Err(oom()));
        let write = data.map_write_result::<()>(Err(oom()));
        for (name, lowered) in [("read", read), ("write", write)] {
            let trap = lowered.expect_err(name);
            assert!(trap.is::<OutOfMemory>(), "{name}: {trap}");
        }
        assert_eq!(data.latched_fault, None);
    }

    #[test]
    fn a_guest_value_too_large_or_malformed_to_lift_is_the_guests_latched_fault() {
        let cases = [
            (Trap::HostcallFuelExhausted.into(), FaultCode::Limit),
            (wasmtime::Error::msg("invalid utf-8"), FaultCode::Malformed),
        ];
        for (error, code) in cases {
            let mut data = InvocationData::<()>::empty();
            let lowered = data.map_read_result::<()>(Err(lift_err(error)));
            assert!(matches!(lowered, Ok(Err(_))), "{code:?}: an error value");
            assert_eq!(data.latched_fault.map(|fault| fault.code), Some(code));
        }
    }
}
