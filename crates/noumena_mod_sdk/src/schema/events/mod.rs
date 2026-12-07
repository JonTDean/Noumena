//! Public v0.5 event, emergence, director, and UI-extension command schemas.

mod codec;
mod enums;

pub use enums::{EventCause, EventKind};

use crate::Coord;

/// One active world event instance stored in `noumena.base:active_event` (`EV01`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActiveEventRecord {
    pub kind: EventKind,
    pub cause: EventCause,
    pub center: Coord,
    pub radius: u16,
    pub intensity: u8,
    pub remaining_ticks: u32,
    pub custom_tag: u16,
    pub started_tick: u64,
}

/// Singleton state of Noumena's continuous-pressure Event Director ("The Weaver", `DR01`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DirectorState {
    pub tension: u16,
    pub eco_pressure: u16,
    pub colony_pressure: u16,
    pub relief_ticks: u16,
    pub total_triggered: u32,
    pub chain_count: u32,
    pub ui_actions_handled: u32,
    pub last_eval_tick: u64,
}

/// Host/mod/UI command delivered over `noumena.base:event_command` (`EC01`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventCommand {
    TriggerEvent {
        kind: EventKind,
        cause: EventCause,
        center: Coord,
        radius: u16,
        intensity: u8,
        duration: u32,
        custom_tag: u16,
    },
    CancelEvent {
        entity: u64,
    },
    UiAction {
        extension_id: String,
        action_code: u16,
        target: Coord,
    },
}
