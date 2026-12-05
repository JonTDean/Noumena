//! Request and result bounds a host applies around each service call. Guest imports and native
//! rules use these same checks, so both meet identical limits with identical fault codes.
use super::{EventQuery, PathRequest, SpatialQuery};
use crate::{
    Batch, EntityId, FaultCode, HostError, HostResult,
    abi::{Command, MAX_COMMANDS, MAX_PATH_NODES, MAX_PATH_STEPS, MAX_PATHS, MAX_RECORDS, Records},
};

fn limit(reason: &'static str) -> HostError {
    HostError::new(FaultCode::Limit, reason)
}

/// An event page asks for between 1 and [`MAX_RECORDS`] events.
pub fn event_query(query: &EventQuery) -> HostResult<()> {
    if query.limit == 0 || query.limit as usize > MAX_RECORDS {
        return Err(limit("event query limit"));
    }
    Ok(())
}

/// One call names at most [`MAX_RECORDS`] definition keys.
pub fn definition_count(len: usize) -> HostResult<()> {
    if len > MAX_RECORDS {
        return Err(limit("definition key count"));
    }
    Ok(())
}

/// Each request returns one fixed four-byte mask, independent of the traversable edge count.
pub fn neighbor_count(len: usize) -> HostResult<()> {
    if len > MAX_RECORDS {
        return Err(limit("navigation neighbors count"));
    }
    Ok(())
}

/// One call reads at most [`MAX_RECORDS`] terrain positions.
pub fn terrain_count(len: usize) -> HostResult<()> {
    if len > MAX_RECORDS {
        return Err(limit("terrain position count"));
    }
    Ok(())
}

/// One spatial call carries at most [`MAX_RECORDS`] requests.
pub fn spatial_count(len: usize) -> HostResult<()> {
    if len > MAX_RECORDS {
        return Err(limit("spatial request count"));
    }
    Ok(())
}

/// Adds one positive request limit to the call's running total, which must stay within
/// [`MAX_RECORDS`]. Checked before the host searches anything.
pub fn spatial_limit(requested: &mut usize, request_limit: u32) -> HostResult<()> {
    let request_limit = request_limit as usize;
    if request_limit == 0 || request_limit > MAX_RECORDS - *requested {
        return Err(limit("spatial call record cap"));
    }
    *requested += request_limit;
    Ok(())
}

/// Every request check of one spatial call, each request in turn: its limit against the call's
/// record cap, then its `after` cursor, which names an entity and so is never zero.
pub fn spatial(queries: &[SpatialQuery]) -> HostResult<()> {
    spatial_count(queries.len())?;
    let mut requested = 0;
    for query in queries {
        spatial_limit(&mut requested, query.limit)?;
        if let Some(after) = query.after {
            EntityId::new(after.get())?;
        }
    }
    Ok(())
}

/// What decoding a command frame enforces, for commands that arrive typed: at most
/// [`MAX_COMMANDS`], and in order, no command naming entity zero.
pub fn commands(commands: &[Command<'_>]) -> HostResult<()> {
    if commands.len() > MAX_COMMANDS {
        return Err(limit("frame count"));
    }
    for command in commands {
        if let Command::Despawn { entity }
        | Command::Put { entity, .. }
        | Command::Remove { entity, .. } = command
        {
            EntityId::new(entity.get())?;
        }
    }
    Ok(())
}

/// The records a spatial call returns, across all of its batches, also fit [`MAX_RECORDS`].
pub fn spatial_results(batches: &[Batch]) -> HostResult<()> {
    let mut total = 0usize;
    for batch in batches {
        total += Records::decode(&batch.bytes)?.iter().len();
        if total > MAX_RECORDS {
            return Err(limit("spatial call record cap"));
        }
    }
    Ok(())
}

/// One call carries at most [`MAX_PATHS`] path requests.
pub fn path_count(len: usize) -> HostResult<()> {
    if len > MAX_PATHS {
        return Err(limit("path request count"));
    }
    Ok(())
}

/// One path search visits at most [`MAX_PATH_NODES`] nodes and returns [`MAX_PATH_STEPS`] steps.
pub fn path_request(request: &PathRequest) -> HostResult<()> {
    if request.max_nodes as usize > MAX_PATH_NODES || request.max_steps as usize > MAX_PATH_STEPS {
        return Err(limit("path search limit"));
    }
    Ok(())
}

/// Every request check of one path call.
pub fn paths(requests: &[PathRequest]) -> HostResult<()> {
    path_count(requests.len())?;
    requests.iter().try_for_each(path_request)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spatial_limits_must_be_positive_and_share_one_cap() {
        let mut requested = 0;
        assert!(spatial_limit(&mut requested, 4000).is_ok());
        assert!(spatial_limit(&mut requested, 96).is_ok());
        assert_eq!(requested, MAX_RECORDS);
        let refused = |r: HostResult<()>| r.is_err_and(|e| e.code == FaultCode::Limit);
        assert!(refused(spatial_limit(&mut requested, 1)));
        assert!(refused(spatial_limit(&mut 0, 0)));
        assert!(refused(spatial_limit(&mut 0, u32::MAX)));
    }

    #[test]
    fn requests_are_checked_in_the_order_a_guest_frame_decodes_them() {
        let origin = crate::Coord { x: 0, y: 0, z: 0 };
        let query = |after, limit| SpatialQuery {
            component: crate::ComponentId(0),
            bounds: crate::Bounds {
                min: origin,
                max: origin,
            },
            center: origin,
            radius: 0,
            membership: crate::Membership::All,
            after,
            limit,
        };
        let code = |r: HostResult<()>| r.unwrap_err().code;
        let (zero, one) = (Some(EntityId::START), EntityId::new(1).ok());
        assert!(spatial(&[query(one, 1)]).is_ok());
        assert_eq!(
            code(spatial(&[query(zero, 1), query(None, 0)])),
            FaultCode::InvalidId
        );
        assert_eq!(
            code(spatial(&[query(None, 0), query(zero, 1)])),
            FaultCode::Limit
        );

        let despawn = |entity| Command::Despawn { entity };
        assert!(commands(&[despawn(EntityId::new(1).unwrap())]).is_ok());
        assert_eq!(
            code(commands(&[despawn(EntityId::START)])),
            FaultCode::InvalidId
        );
        let many = vec![despawn(EntityId::START); MAX_COMMANDS + 1];
        assert_eq!(
            code(commands(&many)),
            FaultCode::Limit,
            "the count decodes first"
        );
    }
}
