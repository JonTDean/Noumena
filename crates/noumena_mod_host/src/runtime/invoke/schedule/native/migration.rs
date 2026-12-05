use super::*;

pub(in super::super) fn migrate<H: InvocationHost>(
    slot: &mut HostSlot<H>,
    meta: InvocationMeta<'_>,
    rule: &(dyn Rule + Send + Sync),
    from: u32,
    to: u32,
    state: &[u8],
) -> Result<Vec<u8>, Diagnostic> {
    check_input_state(meta, state)?;
    let state = call(
        slot,
        meta,
        crate::runtime::PhaseKind::MigrateState,
        8 + state.len(),
        |h| rule.migrate(h, from, to, state),
        Vec::len,
    )?;
    checked_state(meta, state)
}
