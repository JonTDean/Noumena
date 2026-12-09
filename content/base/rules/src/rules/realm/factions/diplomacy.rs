//! AI faction diplomacy, player-to-player/AI stance declarations, and atomic trade settlement.

use super::io::FactionsWorldState;
use noumena_mod_sdk::schema::factions::{
    FactionGoal, FactionKind, FactionRecord, RelationRecord, Stance, TradeOffer,
};

fn canonical_pair(a: u32, b: u32) -> (u32, u32) {
    if a <= b { (a, b) } else { (b, a) }
}

pub fn register_faction(
    state: &mut FactionsWorldState,
    faction_id: u32,
    kind: FactionKind,
    name: String,
) {
    let mut factions = state.decoded_factions();
    if factions.iter().any(|f| f.id == faction_id) {
        return;
    }
    factions.push(FactionRecord {
        id: faction_id,
        kind,
        goal: match kind {
            FactionKind::Trader => FactionGoal::Trade,
            FactionKind::Raider => FactionGoal::Raid,
            _ => FactionGoal::Expand,
        },
        wealth: 500,
        territory_tiles: 256,
        power: 200,
        stock: [40, 20, 40, 16, 16, 32, 8],
        name,
    });
    state.set_factions(&factions);
}

pub fn declare_stance(
    state: &mut FactionsWorldState,
    from: u32,
    to: u32,
    stance: Stance,
    tick: u64,
) {
    if from == to {
        return;
    }
    let (a, b) = canonical_pair(from, to);
    let mut rels = state.decoded_relations();
    let trust = [75, 35, 0, -40, -85][stance as usize];
    if let Some(r) = rels.iter_mut().find(|r| r.a == a && r.b == b) {
        (r.stance, r.trust, r.last_changed_tick) = (stance, trust, tick);
    } else {
        rels.push(RelationRecord {
            a,
            b,
            stance,
            trust,
            last_changed_tick: tick,
        });
    }
    state.set_relations(&rels);
}

#[allow(clippy::too_many_arguments)]
pub fn propose_trade(
    state: &mut FactionsWorldState,
    from: u32,
    to: u32,
    offer_item: u8,
    offer_qty: u16,
    want_item: u8,
    want_qty: u16,
    tick: u64,
) {
    if from == to || offer_item >= 7 || want_item >= 7 || offer_qty == 0 || want_qty == 0 {
        return;
    }
    let id = state.next_offer_id;
    state.next_offer_id = state.next_offer_id.saturating_add(1);
    let mut trades = state.decoded_trades();
    if trades.len() >= 64 {
        trades.remove(0);
    }
    trades.push(TradeOffer {
        id,
        from_faction: from,
        to_faction: to,
        offer_item,
        offer_qty,
        want_item,
        want_qty,
        status: 0,
    });
    state.set_trades(&trades);
    let ai_trader = state
        .decoded_factions()
        .iter()
        .any(|f| f.id == to && f.kind == FactionKind::Trader);
    if ai_trader
        && (stance_between(state, from, to) as u8) < (Stance::Hostile as u8)
        && offer_qty >= want_qty / 2
    {
        let _ = settle_trade(state, to, id, true, tick);
    }
}

pub fn settle_trade(
    state: &mut FactionsWorldState,
    actor: u32,
    offer_id: u64,
    accept: bool,
    tick: u64,
) -> bool {
    let mut trades = state.decoded_trades();
    let Some(offer) = trades
        .iter_mut()
        .find(|t| t.id == offer_id && t.status == 0 && t.to_faction == actor)
    else {
        return false;
    };
    if !accept {
        offer.status = 2;
        state.set_trades(&trades);
        return true;
    }
    let mut factions = state.decoded_factions();
    let (Some(fi), Some(ti)) = (
        factions.iter().position(|f| f.id == offer.from_faction),
        factions.iter().position(|f| f.id == offer.to_faction),
    ) else {
        return false;
    };
    let (oi, wi) = (usize::from(offer.offer_item), usize::from(offer.want_item));
    if factions[fi].stock[oi] < offer.offer_qty || factions[ti].stock[wi] < offer.want_qty {
        return false;
    }
    factions[fi].stock[oi] -= offer.offer_qty;
    factions[ti].stock[oi] = factions[ti].stock[oi].saturating_add(offer.offer_qty);
    factions[ti].stock[wi] -= offer.want_qty;
    factions[fi].stock[wi] = factions[fi].stock[wi].saturating_add(offer.want_qty);
    factions[fi].wealth = factions[fi]
        .wealth
        .saturating_add(u32::from(offer.want_qty) * 4);
    factions[ti].wealth = factions[ti]
        .wealth
        .saturating_add(u32::from(offer.offer_qty) * 4);
    offer.status = 1;
    let (a, b) = canonical_pair(offer.from_faction, offer.to_faction);
    state.set_factions(&factions);
    state.set_trades(&trades);
    bump_trust(state, a, b, 10, tick);
    true
}

pub fn stance_between(state: &FactionsWorldState, a: u32, b: u32) -> Stance {
    let pair = canonical_pair(a, b);
    for r in state.decoded_relations() {
        if (r.a, r.b) == pair {
            return r.stance;
        }
    }
    Stance::Neutral
}

pub fn tick_ai_factions(state: &mut FactionsWorldState, tick: u64) {
    if !tick.is_multiple_of(60) {
        return;
    }
    let mut factions = state.decoded_factions();
    for f in factions
        .iter_mut()
        .filter(|f| f.kind != FactionKind::Player)
    {
        match f.goal {
            FactionGoal::Trade => {
                f.wealth = f.wealth.saturating_add(12);
                f.stock[5] = f.stock[5].saturating_add(2).min(500);
            }
            FactionGoal::Expand => {
                f.territory_tiles = f.territory_tiles.saturating_add(4);
                f.stock[0] = f.stock[0].saturating_add(2).min(500);
            }
            FactionGoal::Fortify => f.power = f.power.saturating_add(3).min(2000),
            FactionGoal::Raid => f.power = f.power.saturating_add(5).min(2000),
        }
    }
    state.set_factions(&factions);
}

fn bump_trust(state: &mut FactionsWorldState, a: u32, b: u32, delta: i16, tick: u64) {
    let mut rels = state.decoded_relations();
    if let Some(r) = rels.iter_mut().find(|r| r.a == a && r.b == b) {
        r.trust = (r.trust + delta).clamp(-100, 100);
        r.stance = match r.trust {
            60.. => Stance::Allied,
            20..=59 => Stance::Friendly,
            -19..=19 => Stance::Neutral,
            -59..=-20 => Stance::Hostile,
            _ => Stance::AtWar,
        };
        r.last_changed_tick = tick;
    }
    state.set_relations(&rels);
}
