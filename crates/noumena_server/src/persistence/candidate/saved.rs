use noumena_save::{ecology::v3::EcologyData, mods::Envelope};

/// Saved IDs belong to the saved world. Candidate package additions can supply
/// IDs to subsequent initializers and migrations only after this check.
pub(super) fn validate_provenance(ecology: &EcologyData, mods: &Envelope) -> Result<(), String> {
    let check = |id: u32, domain: &str| {
        if mods.names.get(id as usize).is_some() {
            Ok(())
        } else {
            Err(format!(
                "saved {domain} ID {id} outside the saved definition table"
            ))
        }
    };
    for id in ecology
        .plants
        .iter()
        .map(|p| p.species)
        .chain(ecology.animals.iter().map(|a| a.species))
    {
        check(id, "species")?;
    }
    for row in &mods.records {
        check(row.component, "component")?;
    }
    for event in mods.events.iter().flat_map(|(_, events)| events) {
        check(event.topic, "event topic")?;
    }
    for (id, _) in &mods.systems {
        if !id
            .split_once(':')
            .is_some_and(|(owner, _)| mods.packages.iter().any(|p| p.id == owner))
        {
            return Err(format!("saved system {id} has no saved package"));
        }
    }
    Ok(())
}
