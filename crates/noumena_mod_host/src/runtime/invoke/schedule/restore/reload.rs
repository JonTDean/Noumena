use super::*;

impl<H: InvocationHost + 'static> Runtime<H> {
    /// Swap the prepared rules at a completed tick. Migrations may replace only their own
    /// opaque state. Keep the original plan clock, order, and system fault history.
    pub fn replace_code(
        &mut self,
        slot: &mut HostSlot<H>,
        mut candidate: Self,
        active: &PackageSet,
        selected: &PackageSet,
        tick: u64,
    ) -> Result<(), String> {
        if !cfg!(debug_assertions) {
            return Err("reload requires a development build".into());
        }
        if self.systems != candidate.systems
            || self
                .packages
                .iter()
                .map(|(id, _)| id)
                .ne(candidate.packages.iter().map(|(id, _)| id))
        {
            return Err("reload changed the active schedule or rule owners".into());
        }
        occupied(slot).map_err(|e| e.to_string())?;
        let mut states = self.state.packages.clone();
        for (package, rule) in &candidate.packages {
            let old = active.package(package).ok_or("missing active package")?;
            let new = selected
                .package(package)
                .ok_or("missing candidate package")?;
            let Some(path) = &new.manifest().server else {
                continue;
            };
            if new.file(path) == old.file(path) {
                continue;
            }
            let PackageRule::Guest(guest) = rule else {
                return Err("missing replacement component".into());
            };
            let state = states
                .get_mut(package)
                .ok_or("missing active package state")?;
            let schema = old.manifest().state_schema;
            let meta = InvocationMeta {
                package,
                system: "migrate-state",
                tick,
            };
            *state = invoke(slot, meta, false, |slot| {
                guest.invoke_migrate(slot, package, tick, schema, schema, state)
            })
            .map_err(|e| e.to_string())?;
        }
        std::mem::swap(&mut self.packages, &mut candidate.packages);
        self.state.packages = states;
        Ok(())
    }
}
