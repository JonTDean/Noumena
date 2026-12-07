mod persistence;
use crate::package::Registry;
use noumena_mod_sdk::{
    FaultCode, HostError, HostResult,
    abi::{MAX_CALL_BYTES, MAX_RECORDS, MAX_TICK_EVENT_BYTES},
    guest::{Event, EventQuery},
};

#[derive(Clone, Debug)]
struct TickEvents {
    tick: u64,
    bytes: usize,
    items: Vec<Event>,
}

impl TickEvents {
    fn empty(tick: u64) -> Self {
        Self {
            tick,
            bytes: 0,
            items: Vec::new(),
        }
    }
}

/// Bounded session event queue retaining only the previous and current tick.
#[derive(Clone, Debug)]
pub struct EventLog {
    previous: Option<TickEvents>,
    current: TickEvents,
}

impl Default for EventLog {
    fn default() -> Self {
        Self::new(0)
    }
}

pub(super) type StagedEvents<'a> = (u64, &'a [(u32, Vec<u8>)]);

impl EventLog {
    pub fn new(current_tick: u64) -> Self {
        Self {
            previous: current_tick.checked_sub(1).map(TickEvents::empty),
            current: TickEvents::empty(current_tick),
        }
    }

    pub fn current_tick(&self) -> u64 {
        self.current.tick
    }

    pub fn tick_bytes(&self, tick: u64) -> usize {
        if self.current.tick == tick {
            self.current.bytes
        } else if let Some(prev) = &self.previous
            && prev.tick == tick
        {
            prev.bytes
        } else {
            0
        }
    }

    /// Roll retention forward so only `tick - 1` and `tick` remain queryable.
    pub fn advance_tick(&mut self, tick: u64) {
        if tick == self.current.tick {
            return;
        }
        if tick == self.current.tick.saturating_add(1) {
            self.previous = Some(std::mem::replace(
                &mut self.current,
                TickEvents::empty(tick),
            ));
        } else {
            self.previous = tick.checked_sub(1).map(TickEvents::empty);
            self.current = TickEvents::empty(tick);
        }
    }

    pub fn query(&self, registry: &Registry, query: EventQuery) -> HostResult<Vec<Event>> {
        self.query_with_staged(registry, query, None)
    }

    pub(super) fn current_len(&self) -> usize {
        self.current.items.len()
    }

    /// Injects one validated host-originated event into the current tick's event stream.
    pub fn push_host_event(
        &mut self,
        registry: &Registry,
        topic: u32,
        payload: Vec<u8>,
    ) -> HostResult<()> {
        if !registry.is_event(topic) {
            return Err(HostError::new(FaultCode::InvalidId, "unknown event topic"));
        }
        let charge = event_charge(payload.len());
        if self.current.bytes.saturating_add(charge) > MAX_TICK_EVENT_BYTES {
            return Err(HostError::new(
                FaultCode::Limit,
                "host event exceeds tick event byte budget",
            ));
        }
        self.commit_current(vec![(topic, payload)]);
        Ok(())
    }

    pub(super) fn commit_current(&mut self, staged: Vec<(u32, Vec<u8>)>) {
        for (topic, payload) in staged {
            let charge = event_charge(payload.len());
            let sequence = u32::try_from(self.current.items.len() + 1)
                .expect("prevalidated sequence within 4 MiB tick budget");
            self.current.bytes += charge;
            debug_assert!(self.current.bytes <= MAX_TICK_EVENT_BYTES);
            self.current.items.push(Event {
                sequence,
                topic,
                payload,
            });
        }
    }

    pub(super) fn query_with_staged(
        &self,
        registry: &Registry,
        query: EventQuery,
        staged: Option<StagedEvents<'_>>,
    ) -> HostResult<Vec<Event>> {
        if query.limit == 0 || query.limit as usize > MAX_RECORDS {
            return Err(HostError::new(FaultCode::Limit, "event query limit"));
        }
        if let Some(topic) = query.topic
            && !registry.is_event(topic)
        {
            return Err(HostError::new(FaultCode::InvalidId, "unknown event topic"));
        }
        let committed = if query.tick == self.current.tick {
            self.current.items.as_slice()
        } else if let Some(prev) = &self.previous
            && prev.tick == query.tick
        {
            prev.items.as_slice()
        } else {
            return Err(HostError::new(
                FaultCode::Unavailable,
                "requested tick is outside the retained two-tick window",
            ));
        };
        let limit = query.limit as usize;
        let mut out = Vec::new();
        let mut wire_bytes = 8usize;
        for ev in committed {
            if ev.sequence <= query.after {
                continue;
            }
            if query.topic.is_some_and(|t| t != ev.topic) {
                continue;
            }
            wire_bytes = add_wire(wire_bytes, ev.payload.len())?;
            out.push(ev.clone());
            if out.len() == limit {
                return Ok(out);
            }
        }
        if let Some((staged_tick, extra)) = staged
            && staged_tick == query.tick
        {
            let base = committed.len();
            for (idx, (topic, payload)) in extra.iter().enumerate() {
                let sequence = u32::try_from(base + idx + 1)
                    .map_err(|_| HostError::new(FaultCode::Limit, "event sequence overflow"))?;
                if sequence <= query.after || query.topic.is_some_and(|t| t != *topic) {
                    continue;
                }
                wire_bytes = add_wire(wire_bytes, payload.len())?;
                out.push(Event {
                    sequence,
                    topic: *topic,
                    payload: payload.clone(),
                });
                if out.len() == limit {
                    break;
                }
            }
        }
        Ok(out)
    }
}

pub(super) const fn event_charge(payload_len: usize) -> usize {
    super::EVENT_OVERHEAD_BYTES + payload_len
}

fn add_wire(current: usize, payload_len: usize) -> HostResult<usize> {
    let next = current
        .checked_add(16 + payload_len)
        .filter(|&n| n <= MAX_CALL_BYTES)
        .ok_or_else(|| HostError::new(FaultCode::Limit, "event response call bytes"))?;
    Ok(next)
}
