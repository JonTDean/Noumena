//! Bounded terminal detail accompanying a server export's nonzero scalar status.
use super::{InvocationData, PhaseKind, link_err};
use crate::runtime::{InvocationHost, invoke::classify::fault_from_status};
use noumena_mod_sdk::{FaultCode, HostError, HostResult};
use wasmtime::component::{LinkerInstance, WasmList};

pub(super) fn register<H: InvocationHost + 'static>(
    inst: &mut LinkerInstance<'_, InvocationData<H>>,
) -> HostResult<()> {
    inst.func_wrap(
        "publish-fault",
        |mut cx, (code, bytes): (u32, WasmList<u8>)| {
            let result = (|| -> HostResult<()> {
                let data = cx.data_mut();
                data.refuse_after_fault()?;
                if data.published || data.phase == PhaseKind::Inactive {
                    return Err(HostError::new(
                        FaultCode::Protocol,
                        "fault outside an active unpublished invocation",
                    ));
                }
                data.budget.charge_diagnostic(bytes.len())?;
                let code = fault_from_status(code)
                    .filter(|c| *c as u32 == code)
                    .ok_or_else(|| {
                        HostError::new(FaultCode::Protocol, "invalid reported fault code")
                    })?;
                let message = std::str::from_utf8(bytes.as_le_slice(&cx))
                    .map_err(|_| HostError::new(FaultCode::Malformed, "invalid diagnostic UTF-8"))?
                    .to_owned();
                let data = cx.data_mut();
                data.published = true;
                data.reported = Some(HostError::new(code, message));
                Ok(())
            })();
            Ok((match result {
                Ok(()) => code,
                Err(error) => cx.data_mut().latch_fault(error).code as u32,
            },))
        },
    )
    .map_err(link_err)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::CallBudget;
    use noumena_mod_sdk::abi::{MAX_CALL_BYTES, MAX_INVOCATION_BYTES};

    #[test]
    fn explicit_fault_output_charges_its_code_and_text_at_the_transfer_boundary() {
        for (remaining, expected) in [(8, Ok(())), (7, Err(FaultCode::Limit))] {
            let mut budget = CallBudget::default();
            let mut input = MAX_INVOCATION_BYTES - remaining;
            while input > 0 {
                let batch = input.min(MAX_CALL_BYTES);
                budget.charge_call().unwrap();
                budget.charge_bytes(batch).unwrap();
                input -= batch;
            }
            assert_eq!(budget.charge_diagnostic(4).map_err(|e| e.code), expected);
        }
    }
}
