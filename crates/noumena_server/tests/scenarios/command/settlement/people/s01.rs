//! S01 (order authority over belief conflicts and command envelope idempotency).

use noumena_base_rules::settlement::{
    SettlementEngine,
    people::{HouseholdData, QueuedFact},
};
use noumena_mod_sdk::{
    EntityId,
    schema::settlement::{
        ColonyId, CommandEnvelope, CommandOutcome, RequestId, SessionId, SettlementCommand,
        people::{ActionCandidate, LifeStage},
    },
};

#[test]
fn s01_orders_prevail_over_belief_conflict_and_envelopes_are_idempotent() {
    let mut eng = SettlementEngine::new(42);
    let col = ColonyId(1);
    let p = eng
        .people
        .spawn_resident(col, "Asha", LifeStage::Adult, 0, [10, 10, 16], true);
    eng.people.beliefs.get_mut(&p).unwrap().primary_tradition = Some("noumena.base:hearth".into());
    eng.people
        .beliefs
        .get_mut(&p)
        .unwrap()
        .value_weights
        .push(("conflict".into(), -400));

    // Explicit workshop order prevails even when personal score is -900!
    eng.people.pawns.get_mut(&p).unwrap().explicit_order_id = Some(99);
    let candidates = vec![
        ActionCandidate {
            action_id: 99,
            target_id: 500,
            work_category: Some("work".into()),
            priority: 2,
            is_self_care: false,
            is_explicit_order: true,
            feasible: true,
            infeasible_reason: None,
            urgency: 100,
            travel: 200,
            skill: 0,
            personal: -900,
            group: -500,
        },
        ActionCandidate {
            action_id: 100,
            target_id: 501,
            work_category: None,
            priority: 1,
            is_self_care: true,
            is_explicit_order: false,
            feasible: true,
            infeasible_reason: None,
            urgency: 950,
            travel: 0,
            skill: 500,
            personal: 900,
            group: 800,
        },
    ];
    let dec = eng.people.evaluate_pawn_decision(p, 10, 950, &candidates);
    assert!(dec.explicit_used);
    assert_eq!(dec.selected_action, Some(99));

    // Explicit Hold survives need/social evaluation until canceled.
    eng.people.pawns.get_mut(&p).unwrap().explicit_hold = true;
    let hold_dec = eng.people.evaluate_pawn_decision(p, 11, 980, &candidates);
    assert!(hold_dec.explicit_used);
    assert_eq!(hold_dec.selected_action, None);

    // One conflict memory persisted with witness scoping.
    eng.people
        .push_fact(QueuedFact {
            event_id: 0,
            tick: 12,
            source: p,
            kind_def: "noumena.base:ordered_value_conflict".into(),
            participants: vec![p],
            location: Some([10, 10, 16]),
            perception_radius: 4,
            institution_notice: None,
            appraisal_hint: -200,
        })
        .unwrap();
    eng.people.drain_facts(12);
    assert_eq!(eng.people.memories[&p].len(), 1);
    assert!(eng.people.memories[&p][0].appraisal < 0);

    // Command envelope idempotency + foreign-colony rejection.
    eng.session_colonies.insert(1, 1);
    eng.people.households.insert(
        1,
        HouseholdData {
            id: 1,
            colony: 1,
            name: "Hearth".into(),
            members: vec![p],
            guardians: vec![p],
            capacity: 4,
        },
    );
    let env = CommandEnvelope {
        session: SessionId(1),
        request: RequestId(10),
        colony: ColonyId(1),
        expected_revision: None,
        command: SettlementCommand::AcceptRecruit {
            candidate_name: "Bram".into(),
            calling: 1,
            household: EntityId::new(1).expect("non-zero entity id"),
        },
    };
    let r1 = eng.apply_envelope(&env);
    let r2 = eng.apply_envelope(&env);
    assert_eq!(r1.outcome, CommandOutcome::Applied);
    assert_eq!(r1, r2, "replayed (session, request) must not spawn twice");
    assert_eq!(eng.people.pawns.len(), 2);

    let foreign = CommandEnvelope {
        session: SessionId(1),
        request: RequestId(11),
        colony: ColonyId(999),
        expected_revision: None,
        command: SettlementCommand::SelectSuccessor {
            pawn: EntityId::new(p).expect("non-zero entity id"),
        },
    };
    assert!(matches!(
        eng.apply_envelope(&foreign).outcome,
        CommandOutcome::Rejected(_)
    ));
}
