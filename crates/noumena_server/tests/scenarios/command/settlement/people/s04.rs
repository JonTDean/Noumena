//! S04 (relationships, cooldowns, adult romance, durable kinship, and institutions).

use noumena_base_rules::settlement::{
    SettlementEngine,
    people::{EdgeData, InstitutionData, KinshipData, QueuedFact},
};
use noumena_mod_sdk::schema::settlement::{
    CONVERSATION_COOLDOWN_TICKS, ColonyId, MAX_EDGES_PER_PAWN, RuleError, people::LifeStage,
};

#[test]
fn s04_relationships_cooldowns_adult_romance_and_durable_kinship() {
    let mut eng = SettlementEngine::new(42);
    let col = ColonyId(1);
    let a = eng
        .people
        .spawn_resident(col, "Ada", LifeStage::Adult, 0, [5, 5, 16], false);
    let b = eng
        .people
        .spawn_resident(col, "Ben", LifeStage::Adult, 1, [6, 5, 16], false);
    let far = eng
        .people
        .spawn_resident(col, "Far", LifeStage::Adult, 2, [90, 90, 16], false);
    let kid = eng
        .people
        .spawn_resident(col, "Kid", LifeStage::Child, 0, [5, 6, 16], false);

    // 3 distinct positively appraised shared meals cross friendship thresholds; cooldown blocks spam.
    for ep in 0..3u64 {
        let t = 100 + ep * (CONVERSATION_COOLDOWN_TICKS + 10);
        eng.people
            .push_fact(QueuedFact {
                event_id: 0,
                tick: t,
                source: a,
                kind_def: "noumena.base:shared_meal".into(),
                participants: vec![a, b],
                location: Some([5, 5, 16]),
                perception_radius: 4,
                institution_notice: None,
                appraisal_hint: 50,
            })
            .unwrap();
        eng.people.drain_facts(t);
    }
    assert!(eng.people.edges[&(a, b)].is_friend());
    assert!(
        !eng.people.memories.contains_key(&far),
        "private fact never leaks globally"
    );

    // Spam within cooldown does not inflate episodes.
    let ep_before = eng.people.edges[&(a, b)].distinct_episodes;
    eng.people
        .push_fact(QueuedFact {
            event_id: 0,
            tick: 100 + 2 * (CONVERSATION_COOLDOWN_TICKS + 10) + 5,
            source: a,
            kind_def: "noumena.base:shared_meal".into(),
            participants: vec![a, b],
            location: None,
            perception_radius: 0,
            institution_notice: None,
            appraisal_hint: 50,
        })
        .unwrap();
    eng.people
        .drain_facts(100 + 2 * (CONVERSATION_COOLDOWN_TICKS + 10) + 5);
    assert_eq!(eng.people.edges[&(a, b)].distinct_episodes, ep_before);

    // Adult mutual partnership requires both attraction >= 400; minor & one-sided fail.
    eng.people.edges.get_mut(&(a, b)).unwrap().attraction = 450;
    assert_eq!(
        eng.people.accept_partnership(a, b, 9000),
        Err(RuleError::NoAccess)
    );
    eng.people.edges.get_mut(&(b, a)).unwrap().attraction = 450;
    assert_eq!(
        eng.people.accept_partnership(a, kid, 9000),
        Err(RuleError::NoAccess)
    );
    assert!(eng.people.accept_partnership(a, b, 9000).is_ok());
    assert!(eng.people.end_partnership(a, b, 9500).is_ok());

    // Durable kinship survives ordinary 64-edge cache eviction.
    eng.people.kinships.push(KinshipData {
        a,
        b: kid,
        kind: 0,
        start_tick: 1,
        saved_affection: 0,
        saved_trust: 0,
    });
    eng.people.edges.insert(
        (a, kid),
        EdgeData {
            from: a,
            to: kid,
            affection: 500,
            trust: 400,
            importance: 1,
            last_interaction_tick: 1,
            ..Default::default()
        },
    );
    for i in 100..175u64 {
        eng.people.edges.insert(
            (a, i),
            EdgeData {
                from: a,
                to: i,
                importance: 900,
                last_interaction_tick: 1000 + i,
                ..Default::default()
            },
        );
    }
    eng.people.prune_edges_for(a);
    let kept = eng.people.edges.keys().filter(|(f, _)| *f == a).count();
    assert_eq!(kept, MAX_EDGES_PER_PAWN);
    assert_eq!(eng.people.kinships[0].saved_affection, 500);

    // Explicit institution membership approval.
    eng.people.institutions.insert(
        1,
        InstitutionData {
            id: 1,
            colony: 1,
            name: "Hearth Circle".into(),
            doctrine_def: Some("noumena.base:hearth".into()),
            members: Vec::new(),
            pending_proposals: vec![a],
            practice_hour: 18,
        },
    );
    eng.people.accept_membership(a, 1).unwrap();
    assert_eq!(eng.people.institutions[&1].members.len(), 1);
}
