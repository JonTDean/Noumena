use super::{
    InvocationData, OutputSlot, PhaseKind,
    server_reads::register_reads,
    wit::{WitHostError, WitReceipt, sizes},
};
use crate::runtime::{bounded_text, slot::InvocationHost};
use noumena_mod_sdk::{
    FaultCode, HostError, HostResult,
    abi::{Command, Commands, MAX_STATE_BYTES},
    schema::decode_footprint,
};
use wasmtime::{
    Engine,
    component::{Linker, WasmList},
};

pub const TYPES_INTERFACE: &str = "noumena:api/types@0.1.0";
pub const SERVER_INTERFACE: &str = "noumena:api/server@0.1.0";

pub fn build_server_linker<H: InvocationHost + 'static>(
    engine: &Engine,
) -> HostResult<Linker<InvocationData<H>>> {
    let mut linker: Linker<InvocationData<H>> = Linker::new(engine);
    let _ = linker
        .instance(TYPES_INTERFACE)
        .map_err(|err| HostError::new(FaultCode::Incompatible, bounded_text(&err)))?;
    let mut inst = linker
        .instance(SERVER_INTERFACE)
        .map_err(|err| HostError::new(FaultCode::Incompatible, bounded_text(&err)))?;

    register_reads(&mut inst)?;

    inst.func_wrap("submit", |mut cx, (commands,): (WasmList<u8>,)| {
        let res = (|| -> HostResult<WitReceipt> {
            cx.data_mut().begin_submit()?;
            cx.data_mut().charge_bytes(commands.len())?;
            let raw = commands.as_le_slice(&cx).to_vec();
            let frame = Commands::decode(&raw)?;
            let list: Vec<Command<'_>> = frame.iter().collect();
            let receipt = cx.data_mut().host_mut()?.submit(&list)?;
            cx.data_mut()
                .charge_bytes(receipt.spawned.len() * sizes::SPAWNED_ID)?;
            Ok(WitReceipt {
                spawned: receipt.spawned.into_iter().map(|id| id.get()).collect(),
            })
        })();
        Ok((cx.data_mut().map_write_result(res)?,))
    })
    .map_err(link_err)?;

    inst.func_wrap(
        "submit-migration",
        |mut cx, (commands,): (WasmList<u8>,)| -> wasmtime::Result<(Result<(), WitHostError>,)> {
            let res = (|| -> HostResult<()> {
                cx.data_mut().begin_migration_submit()?;
                cx.data_mut().charge_bytes(commands.len())?;
                let raw = commands.as_le_slice(&cx).to_vec();
                let frame = Commands::decode(&raw)?;
                let list: Vec<Command<'_>> = frame.iter().collect();
                for cmd in &list {
                    if !matches!(cmd, Command::Put { .. } | Command::Remove { .. }) {
                        return Err(HostError::new(
                            FaultCode::ReadOnly,
                            "migration allows only put and remove commands",
                        ));
                    }
                }
                cx.data_mut().host_mut()?.submit_migration(&list)
            })();
            Ok((cx.data_mut().map_write_result(res)?,))
        },
    )
    .map_err(link_err)?;

    inst.func_wrap("publish-footprint", |mut cx, (bytes,): (WasmList<u8>,)| {
        let status = match (|| -> HostResult<()> {
            cx.data().refuse_after_fault()?;
            if cx.data().published || cx.data().phase != PhaseKind::Plan {
                return Err(HostError::new(
                    FaultCode::Protocol,
                    "publish-footprint disallowed in current phase",
                ));
            }
            cx.data_mut().budget.charge_call()?;
            cx.data_mut().budget.charge_bytes(bytes.len())?;
            let chunks = decode_footprint(bytes.as_le_slice(&cx))?;
            let data = cx.data_mut();
            data.published = true;
            data.output = Some(OutputSlot::Footprint(chunks));
            Ok(())
        })() {
            Ok(()) => 0,
            Err(err) => cx.data_mut().latch_fault(err).code as u32,
        };
        Ok((status,))
    })
    .map_err(link_err)?;

    inst.func_wrap("publish-state", |mut cx, (bytes,): (WasmList<u8>,)| {
        let status = match (|| -> HostResult<()> {
            cx.data().refuse_after_fault()?;
            let phase = cx.data().phase;
            if cx.data().published
                || !matches!(
                    phase,
                    PhaseKind::Initialize | PhaseKind::RunSystem | PhaseKind::MigrateState
                )
            {
                return Err(HostError::new(
                    FaultCode::Protocol,
                    "publish-state disallowed in current phase",
                ));
            }
            cx.data_mut().budget.charge_call()?;
            if bytes.len() > MAX_STATE_BYTES {
                return Err(HostError::new(
                    FaultCode::Limit,
                    "package state exceeds 1 MiB",
                ));
            }
            cx.data_mut().budget.charge_bytes(bytes.len())?;
            let owned = bytes.as_le_slice(&cx).to_vec();
            let data = cx.data_mut();
            data.published = true;
            data.output = Some(OutputSlot::State(owned));
            Ok(())
        })() {
            Ok(()) => 0,
            Err(err) => cx.data_mut().latch_fault(err).code as u32,
        };
        Ok((status,))
    })
    .map_err(link_err)?;

    Ok(linker)
}

fn link_err(err: wasmtime::Error) -> HostError {
    HostError::new(FaultCode::Incompatible, bounded_text(&err))
}
