use super::{
    InvocationData, Refusal,
    server_reads::{lift_err, link_err},
    wit::{
        WitBatch, WitCoord, WitEvent, WitEventQuery, WitHostError, WitMembership, WitPathOutcome,
        WitPathRequest, WitSpatialQuery, sizes,
    },
};
use crate::runtime::slot::InvocationHost;
use noumena_mod_sdk::{
    ComponentId, Coord, EntityId, HostResult, Membership, PathRequest, SpatialQuery,
    guest::{EventQuery, checks},
};
use wasmtime::component::{LinkerInstance, WasmList};

pub fn register_services<H: InvocationHost + 'static>(
    inst: &mut LinkerInstance<'_, InvocationData<H>>,
) -> HostResult<()> {
    inst.func_wrap("events", |mut cx, (req,): (WitEventQuery,)| {
        let res = (|| -> HostResult<Vec<WitEvent>> {
            let data = cx.data_mut();
            data.begin_full_read()?;
            data.charge_bytes(sizes::EVENT_QUERY)?;
            let query = EventQuery {
                tick: req.tick,
                topic: req.topic,
                after: req.after,
                limit: req.limit,
            };
            checks::event_query(&query)?;
            let events = data.host_ref()?.events(query)?;
            let out_bytes: usize = events.iter().map(sizes::event).sum();
            data.charge_bytes(out_bytes)?;
            Ok(events.into_iter().map(Into::into).collect())
        })();
        Ok((cx.data_mut().map_read_result(res)?,))
    })
    .map_err(link_err)?;

    inst.func_wrap("terrain", |mut cx, (positions,): (WasmList<WitCoord>,)| {
        let res = (|| -> Result<Vec<u32>, Refusal> {
            cx.data_mut().begin_full_read()?;
            checks::terrain_count(positions.len())?;
            cx.data_mut().charge_bytes(positions.len() * sizes::COORD)?;
            let coords: Vec<Coord> = positions
                .iter(&mut cx)
                .map_err(lift_err)?
                .map(|r| r.map(Coord::from).map_err(lift_err))
                .collect::<Result<_, Refusal>>()?;
            let tiles = cx.data_mut().host_ref()?.terrain(&coords)?;
            cx.data_mut().charge_bytes(tiles.len() * sizes::TILE)?;
            Ok(tiles)
        })();
        Ok((cx.data_mut().map_read_result(res)?,))
    })
    .map_err(link_err)?;

    inst.func_wrap(
        "spatial",
        |mut cx, (requests,): (WasmList<WitSpatialQuery>,)| {
            let res = (|| -> Result<Vec<WitBatch>, Refusal> {
                cx.data_mut().begin_full_read()?;
                checks::spatial_count(requests.len())?;
                cx.data_mut()
                    .charge_bytes(requests.len() * sizes::SPATIAL_QUERY)?;
                let mut decoded = Vec::with_capacity(requests.len());
                // The record cap covers the whole call, so the requested limits together must fit
                // before the host builds any batch.
                let mut requested = 0usize;
                for item in requests.iter(&mut cx).map_err(lift_err)? {
                    let q = item.map_err(lift_err)?;
                    checks::spatial_limit(&mut requested, q.limit)?;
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
                checks::spatial_results(&batches)?;
                let out_bytes = batches.iter().map(sizes::batch).sum();
                cx.data_mut().charge_bytes(out_bytes)?;
                Ok(batches
                    .into_iter()
                    .map(|b| WitBatch {
                        bytes: b.bytes,
                        next: b.next.map(EntityId::get),
                    })
                    .collect())
            })();
            Ok((cx.data_mut().map_read_result(res)?,))
        },
    )
    .map_err(link_err)?;

    inst.func_wrap(
        "neighbors",
        |mut cx, (requests,): (WasmList<super::wit::WitNeighborRequest>,)| {
            let res = (|| -> Result<Vec<u32>, Refusal> {
                cx.data_mut().begin_full_read()?;
                checks::neighbor_count(requests.len())?;
                cx.data_mut()
                    .charge_bytes(requests.len() * sizes::NEIGHBOR_REQUEST)?;
                let mut decoded = Vec::with_capacity(requests.len());
                for item in requests.iter(&mut cx).map_err(lift_err)? {
                    let r = item.map_err(lift_err)?;
                    decoded.push(noumena_mod_sdk::NeighborRequest {
                        bounds: r.bounds.into(),
                        start: r.start.into(),
                    });
                }
                let masks = cx.data_mut().host_ref()?.neighbors(&decoded)?;
                cx.data_mut().charge_bytes(masks.len() * sizes::EDGE_MASK)?;
                Ok(masks.into_iter().map(|m| m.bits()).collect())
            })();
            Ok((cx.data_mut().map_read_result(res)?,))
        },
    )
    .map_err(link_err)?;

    inst.func_wrap(
        "paths",
        |mut cx, (requests,): (WasmList<WitPathRequest>,)| {
            let res = (|| -> Result<Vec<WitPathOutcome>, Refusal> {
                cx.data_mut().begin_full_read()?;
                checks::path_count(requests.len())?;
                cx.data_mut()
                    .charge_bytes(requests.len() * sizes::PATH_REQUEST)?;
                let mut decoded = Vec::with_capacity(requests.len());
                for item in requests.iter(&mut cx).map_err(lift_err)? {
                    let r = item.map_err(lift_err)?;
                    let request = PathRequest {
                        bounds: r.bounds.into(),
                        start: r.start.into(),
                        goal: r.goal.into(),
                        max_nodes: r.max_nodes,
                        max_steps: r.max_steps,
                    };
                    checks::path_request(&request)?;
                    decoded.push(request);
                }
                let outcomes = cx.data_mut().host_ref()?.paths(&decoded)?;
                let out_bytes: usize = outcomes.iter().map(sizes::path).sum();
                cx.data_mut().charge_bytes(out_bytes)?;
                Ok(outcomes.into_iter().map(Into::into).collect())
            })();
            Ok((cx.data_mut().map_read_result(res)?,))
        },
    )
    .map_err(link_err)?;

    inst.func_wrap(
        "random",
        |mut cx, (stream, counter): (u64, u64)| -> wasmtime::Result<(Result<u64, WitHostError>,)> {
            let res = (|| -> HostResult<u64> {
                let data = cx.data_mut();
                data.begin_full_read()?;
                data.charge_bytes(sizes::RANDOM)?;
                data.host_ref()?.random(stream, counter)
            })();
            Ok((cx.data_mut().map_read_result(res)?,))
        },
    )
    .map_err(link_err)?;

    Ok(())
}
