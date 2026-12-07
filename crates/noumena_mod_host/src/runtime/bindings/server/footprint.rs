use super::{InvocationData, OutputSlot, PhaseKind, link_err};
use crate::runtime::InvocationHost;
use noumena_mod_sdk::{
    FaultCode, HostError, HostResult,
    abi::MAX_FOOTPRINT_CHUNKS,
    schema::{decode_footprint, footprint_wire_len},
};
use wasmtime::component::{LinkerInstance, WasmList};

fn begin<H>(data: &mut InvocationData<H>, bytes: usize) -> HostResult<()> {
    data.refuse_after_fault()?;
    if data.published || data.phase != PhaseKind::Plan {
        return Err(HostError::new(
            FaultCode::Protocol,
            "publish-footprint disallowed in current phase",
        ));
    }
    data.budget.charge_call()?;
    data.budget.charge_bytes(bytes)
}

pub(super) fn register<H: InvocationHost + 'static>(
    inst: &mut LinkerInstance<'_, InvocationData<H>>,
) -> HostResult<()> {
    inst.func_wrap("refuse-footprint", |mut cx, (count,): (u32,)| {
        let count = count as usize;
        let error = match begin(cx.data_mut(), footprint_wire_len(count)) {
            Err(error) => error,
            Ok(()) if count > MAX_FOOTPRINT_CHUNKS => {
                HostError::new(FaultCode::Limit, "output count")
            }
            Ok(()) => HostError::new(FaultCode::Malformed, "footprint order"),
        };
        Ok((cx.data_mut().latch_fault(error).code as u32,))
    })
    .map_err(link_err)?;
    inst.func_wrap("publish-footprint", |mut cx, (bytes,): (WasmList<u8>,)| {
        let result = begin(cx.data_mut(), bytes.len())
            .and_then(|()| decode_footprint(bytes.as_le_slice(&cx)));
        let status = match result {
            Ok(chunks) => {
                let data = cx.data_mut();
                data.published = true;
                data.output = Some(OutputSlot::Footprint(chunks));
                0
            }
            Err(err) => cx.data_mut().latch_fault(err).code as u32,
        };
        Ok((status,))
    })
    .map_err(link_err)?;
    Ok(())
}
