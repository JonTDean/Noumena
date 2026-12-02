use super::{
    InvocationData,
    server_reads::{lift_err, link_err},
    wit::{
        WitBatch, WitCoord, WitEvent, WitEventQuery, WitHostError, WitMembership, WitPathOutcome,
        WitPathRequest, WitSpatialQuery,
    },
};
use crate::runtime::slot::InvocationHost;
use noumena_mod_sdk::{
    ComponentId, Coord, EntityId, FaultCode, HostError, HostResult, Membership, PathOutcome,
    PathRequest, SpatialQuery,
    abi::{MAX_PATH_NODES, MAX_PATH_STEPS, MAX_PATHS, MAX_RECORDS, Records},
    guest::EventQuery,
};
use wasmtime::component::{LinkerInstance, WasmList};

pub fn register_services<H: InvocationHost + 'static>(
    inst: &mut LinkerInstance<'_, InvocationData<H>>,
) -> HostResult<()> {
    inst.func_wrap("events", |mut cx, (req,): (WitEventQuery,)| {
        let res = (|| -> HostResult<Vec<WitEvent>> {
            let data = cx.data_mut();
            data.begin_full_read()?;
            data.charge_bytes(24)?;
            if req.limit == 0 || req.limit as usize > MAX_RECORDS {
                return Err(HostError::new(FaultCode::Limit, "event query limit"));
            }
            let events = data.host_ref()?.events(EventQuery {
                tick: req.tick,
                topic: req.topic,
                after: req.after,
                limit: req.limit,
            })?;
            let out_bytes: usize = events.iter().map(|e| e.payload.len() + 16).sum();
            data.charge_bytes(out_bytes)?;
            Ok(events.into_iter().map(Into::into).collect())
        })();
        Ok((cx.data_mut().map_read_result(res),))
    })
    .map_err(link_err)?;

    inst.func_wrap("terrain", |mut cx, (positions,): (WasmList<WitCoord>,)| {
        let res = (|| -> HostResult<Vec<u32>> {
            cx.data_mut().begin_full_read()?;
            if positions.len() > MAX_RECORDS {
                return Err(HostError::new(FaultCode::Limit, "terrain position count"));
            }
            cx.data_mut().charge_bytes(positions.len() * 12)?;
            let coords: Vec<Coord> = positions
                .iter(&mut cx)
                .map_err(lift_err)?
                .map(|r| r.map(Coord::from).map_err(lift_err))
                .collect::<HostResult<_>>()?;
            let tiles = cx.data_mut().host_ref()?.terrain(&coords)?;
            cx.data_mut().charge_bytes(tiles.len() * 4)?;
            Ok(tiles)
        })();
        Ok((cx.data_mut().map_read_result(res),))
    })
    .map_err(link_err)?;

    inst.func_wrap(
        "spatial",
        |mut cx, (requests,): (WasmList<WitSpatialQuery>,)| {
            let res = (|| -> HostResult<Vec<WitBatch>> {
                cx.data_mut().begin_full_read()?;
                if requests.len() > MAX_RECORDS {
                    return Err(HostError::new(FaultCode::Limit, "spatial request count"));
                }
                cx.data_mut().charge_bytes(requests.len() * 72)?; // canonical spatial-query
                let mut decoded = Vec::with_capacity(requests.len());
                // The record cap covers the whole call, so the requested limits together must fit
                // before the host builds any batch.
                let mut requested = 0usize;
                for item in requests.iter(&mut cx).map_err(lift_err)? {
                    let q = item.map_err(lift_err)?;
                    let limit = q.limit as usize;
                    if limit == 0 || limit > MAX_RECORDS - requested {
                        return Err(HostError::new(FaultCode::Limit, "spatial call record cap"));
                    }
                    requested += limit;
                    let after = q.after.map(EntityId::new).transpose()?;
                    decoded.push(SpatialQuery {
                        component: ComponentId(q.component),
                        bounds: q.bounds.into(),
                        center: q.center.into(),
                        radius: q.radius,
                        membership: match q.membership {
                            WitMembership::All => Membership::All,
                            WitMembership::Edible => Membership::Edible,
                        },
                        after,
                        limit: q.limit,
                    });
                }
                let batches = cx.data_mut().host_ref()?.spatial(&decoded)?;
                let mut total_records = 0usize;
                let mut out_bytes = 0usize;
                for b in &batches {
                    total_records += Records::decode(&b.bytes)?.iter().len();
                    if total_records > MAX_RECORDS {
                        return Err(HostError::new(FaultCode::Limit, "spatial call record cap"));
                    }
                    out_bytes += b.bytes.len() + 16;
                }
                cx.data_mut().charge_bytes(out_bytes)?;
                Ok(batches
                    .into_iter()
                    .map(|b| WitBatch {
                        bytes: b.bytes,
                        next: b.next.map(EntityId::get),
                    })
                    .collect())
            })();
            Ok((cx.data_mut().map_read_result(res),))
        },
    )
    .map_err(link_err)?;

    inst.func_wrap(
        "paths",
        |mut cx, (requests,): (WasmList<WitPathRequest>,)| {
            let res = (|| -> HostResult<Vec<WitPathOutcome>> {
                cx.data_mut().begin_full_read()?;
                if requests.len() > MAX_PATHS {
                    return Err(HostError::new(FaultCode::Limit, "path request count"));
                }
                cx.data_mut().charge_bytes(requests.len() * 56)?;
                let mut decoded = Vec::with_capacity(requests.len());
                for item in requests.iter(&mut cx).map_err(lift_err)? {
                    let r = item.map_err(lift_err)?;
                    if r.max_nodes as usize > MAX_PATH_NODES
                        || r.max_steps as usize > MAX_PATH_STEPS
                    {
                        return Err(HostError::new(FaultCode::Limit, "path search limit"));
                    }
                    decoded.push(PathRequest {
                        bounds: r.bounds.into(),
                        start: r.start.into(),
                        goal: r.goal.into(),
                        max_nodes: r.max_nodes,
                        max_steps: r.max_steps,
                    });
                }
                let outcomes = cx.data_mut().host_ref()?.paths(&decoded)?;
                let out_bytes: usize = outcomes
                    .iter()
                    .map(|o| match o {
                        PathOutcome::Found(steps) => 8 + steps.len() * 12,
                        PathOutcome::Unreachable | PathOutcome::Budget => 4,
                    })
                    .sum();
                cx.data_mut().charge_bytes(out_bytes)?;
                Ok(outcomes.into_iter().map(Into::into).collect())
            })();
            Ok((cx.data_mut().map_read_result(res),))
        },
    )
    .map_err(link_err)?;

    inst.func_wrap(
        "random",
        |mut cx, (stream, counter): (u64, u64)| -> wasmtime::Result<(Result<u64, WitHostError>,)> {
            let res = (|| -> HostResult<u64> {
                let data = cx.data_mut();
                data.begin_full_read()?;
                data.charge_bytes(24)?;
                data.host_ref()?.random(stream, counter)
            })();
            Ok((cx.data_mut().map_read_result(res),))
        },
    )
    .map_err(link_err)?;

    Ok(())
}
