//! When mods stop the simulation: the first watchdog fault, a clock reset since they were
//! installed, or a clock that is not at the tick the mods continue from. Each is derived when a
//! tick is asked for, so nothing is latched and reinstalling mods clears them. Faults are kept
//! for reporting either way.
use super::ModRuntime;
use crate::{SimSpeed, tick::SimDriver};
use bevy_ecs::prelude::*;
use noumena_core::SimTick;
use noumena_mod_host::runtime::Diagnostic;
use noumena_mod_sdk::FaultCode;
use std::collections::VecDeque;

/// Recent mod faults kept for reporting.
pub const MAX_MOD_DIAGNOSTICS: usize = 256;

/// Recent mod faults, oldest first, at most [`MAX_MOD_DIAGNOSTICS`].
#[derive(Resource, Debug, Default)]
pub struct ModDiagnostics(pub VecDeque<Diagnostic>);

/// The first watchdog fault, the engine's own epoch interrupt. Unlike fuel exhaustion it is not
/// a deterministic outcome, so while it is set no tick runs, and the hashed status it left must
/// not be presented as a faithful replay. Reinstalling mods clears it.
#[derive(Resource, Clone, Debug)]
pub struct ModWatchdog(pub Diagnostic);

/// Why mods stop the simulation, if they do: a watchdog fault, a clock reset since they were
/// installed (loading or creating a world resets it, even at the same tick), or a clock that is
/// not at the tick they continue from. Ticks are refused without latching anything, and
/// reinstalling mods clears every one.
pub fn mods_halted(world: &World) -> Option<String> {
    if let Some(ModWatchdog(fault)) = world.get_resource::<ModWatchdog>() {
        return Some(format!("a mod watchdog stopped the simulation: {fault}"));
    }
    clock_error(world)
}

pub(super) fn clock_error(world: &World) -> Option<String> {
    let mods = world.get_resource::<ModRuntime>()?;
    if mods.epoch != world.resource::<SimDriver>().epoch() {
        return Some("the clock was reset since mods were installed; reinstall them".into());
    }
    let (next, tick) = (
        mods.next,
        world.resource::<SimTick>().get().saturating_add(1),
    );
    (tick != next)
        .then(|| format!("mods continue at tick {next}; reinstall them to run tick {tick}"))
}

/// Keeps `faults` for reporting. A watchdog fault also pauses the simulation.
pub(super) fn record(world: &mut World, faults: &[Diagnostic]) {
    let watchdog = faults.iter().find(|f| f.code == FaultCode::Watchdog);
    if let Some(fault) = watchdog.filter(|_| !world.contains_resource::<ModWatchdog>()) {
        world.insert_resource(ModWatchdog(fault.clone()));
        world.insert_resource(SimSpeed::Paused);
    }
    let mut kept = world.get_resource_or_init::<ModDiagnostics>();
    for fault in faults {
        if kept.0.len() == MAX_MOD_DIAGNOSTICS {
            kept.0.pop_front();
        }
        kept.0.push_back(fault.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_watchdog_fault_stands_and_diagnostics_keep_the_latest() {
        let mut world = World::new();
        let fault = |system: &str, code| Diagnostic::new("t.m", system, 1, code, "fault");
        let watchdog = |system| fault(system, FaultCode::Watchdog);
        record(&mut world, &[watchdog("t.m:a"), watchdog("t.m:b")]);
        record(&mut world, &[watchdog("t.m:c")]);
        assert_eq!(world.resource::<ModWatchdog>().0.system, "t.m:a");
        assert_eq!(*world.resource::<SimSpeed>(), SimSpeed::Paused);
        let many: Vec<_> = (0..MAX_MOD_DIAGNOSTICS)
            .map(|n| fault(&n.to_string(), FaultCode::Trap))
            .collect();
        record(&mut world, &many);
        let kept = &world.resource::<ModDiagnostics>().0;
        assert_eq!(kept.len(), MAX_MOD_DIAGNOSTICS);
        assert_eq!(
            (
                kept[0].system.as_str(),
                kept[MAX_MOD_DIAGNOSTICS - 1].system.as_str()
            ),
            ("0", "255")
        );
    }
}
