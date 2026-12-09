//! Section row collection for read-only inspector queries.

use super::SettlementEngine;
use noumena_mod_sdk::schema::settlement::{
    QueryRequest, QueryRow, QuerySection, Revision, RuleError,
};

pub(super) fn collect_rows(
    engine: &SettlementEngine,
    req: &QueryRequest,
) -> Result<Vec<QueryRow>, RuleError> {
    let cid = req.colony.0;
    let mut rows = Vec::new();
    match req.section {
        QuerySection::Dossier => {
            for p in engine.people.pawns.values().filter(|p| p.colony == cid) {
                if let Some(sub) = req.subject
                    && p.id != sub
                {
                    continue;
                }
                let hp = engine.people.health.get(&p.id).map_or(100, |h| h.hp);
                rows.push(QueryRow {
                    entity_id: p.id,
                    revision: Revision(p.revision),
                    label: p.name.clone(),
                    detail: format!("hp={hp} alive={} hold={}", p.alive, p.explicit_hold),
                });
            }
            if req.subject.is_some() && rows.is_empty() {
                return Err(RuleError::NotFound);
            }
        }
        QuerySection::Relations => {
            for ((from, to), e) in &engine.people.edges {
                if let Some(sub) = req.subject
                    && *from != sub
                {
                    continue;
                }
                rows.push(QueryRow {
                    entity_id: *to,
                    revision: Revision(engine.revision),
                    label: format!("{from}->{to}"),
                    detail: format!(
                        "aff={} tru={} ep={} friend={}",
                        e.affection,
                        e.trust,
                        e.distinct_episodes,
                        e.is_friend()
                    ),
                });
            }
        }
        QuerySection::Rooms => {
            for r in engine.places.room_index.rooms.values() {
                rows.push(QueryRow {
                    entity_id: r.id,
                    revision: Revision(r.region_revision),
                    label: format!("Room #{} (z={})", r.id, r.level),
                    detail: format!(
                        "tiles={} temp={} comfort={} sheltered={}",
                        r.tiles.len(),
                        r.temp_tenths_c,
                        r.comfort,
                        r.sheltered
                    ),
                });
            }
        }
        QuerySection::Storage => {
            for l in engine.economy.lots.values() {
                rows.push(QueryRow {
                    entity_id: l.id,
                    revision: Revision(l.revision),
                    label: l.definition.clone(),
                    detail: format!("qty={} fresh={}", l.quantity, l.freshness),
                });
            }
        }
        QuerySection::Production => {
            for o in engine.economy.orders.values() {
                rows.push(QueryRow {
                    entity_id: o.order_id,
                    revision: Revision(o.revision),
                    label: o.recipe_def.clone(),
                    detail: format!("done={}/{} st={}", o.work_done, o.work_required, o.state),
                });
            }
        }
        QuerySection::Transit => {
            for v in engine.economy.transit.vehicles.values() {
                rows.push(QueryRow {
                    entity_id: v.id,
                    revision: Revision(v.revision),
                    label: v.definition.clone(),
                    detail: format!(
                        "pos={:?} fuel={} pax={}",
                        v.position,
                        v.fuel,
                        v.passengers.len()
                    ),
                });
            }
        }
        _ => {
            for h in engine
                .people
                .households
                .values()
                .filter(|h| h.colony == cid)
            {
                rows.push(QueryRow {
                    entity_id: h.id,
                    revision: Revision(engine.revision),
                    label: h.name.clone(),
                    detail: format!("members={}/{}", h.members.len(), h.capacity),
                });
            }
        }
    }
    Ok(rows)
}
