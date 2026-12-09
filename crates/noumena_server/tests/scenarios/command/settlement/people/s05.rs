//! S05 (care/family/population) & S06 (mentoring and research DAG validation).

use noumena_base_rules::settlement::{
    SettlementEngine,
    people::{HouseholdData, ResearchData, ResearchProjectData},
};
use noumena_mod_sdk::schema::settlement::{
    ColonyId, RuleError,
    people::{HealthCause, LifeStage},
};

#[test]
fn s05_care_population_and_s06_learning_research() {
    let mut eng = SettlementEngine::new(42);
    let col = ColonyId(1);
    let hero = eng
        .people
        .spawn_resident(col, "Hero", LifeStage::Adult, 0, [5, 5, 16], true);
    let doc = eng
        .people
        .spawn_resident(col, "Medic", LifeStage::Adult, 1, [6, 5, 16], false);
    let kid = eng
        .people
        .spawn_resident(col, "Youth", LifeStage::Child, 0, [5, 6, 16], false);

    // Grace + damage interval: 0 loss at 7,799 ticks, exact 1 HP loss at 7,800 ticks, summed causes!
    assert_eq!(
        eng.people
            .step_health(hero, 7_799, &[HealthCause::Starvation], false),
        100
    );
    assert_eq!(
        eng.people
            .step_health(hero, 1, &[HealthCause::Starvation], false),
        99
    );
    // Treatment consumes 1 supply per 3,600-tick course (second call returns false without double charge).
    assert!(eng.people.start_treatment(hero, doc, None, true).unwrap());
    assert!(!eng.people.start_treatment(hero, doc, None, true).unwrap());
    // Recovery when fed & rested.
    assert_eq!(eng.people.step_health(hero, 600, &[], true), 100);

    // Combined Starvation + Hypothermia causes sum explicitly to death; hero death prompts successor.
    eng.people.step_health(
        hero,
        7_800 + 60_000,
        &[HealthCause::Starvation, HealthCause::Hypothermia],
        false,
    );
    assert!(!eng.people.pawns[&hero].alive);
    assert!(eng.people.successor_prompt_needed);
    eng.people.select_successor(doc).unwrap();
    assert_eq!(eng.people.active_avatar, Some(doc));

    // Adoption & accelerated calendar crosses child -> adult boundary.
    eng.people.households.insert(
        1,
        HouseholdData {
            id: 1,
            colony: 1,
            name: "Home".into(),
            members: vec![doc],
            guardians: vec![doc],
            capacity: 4,
        },
    );
    eng.people.accept_adoption(kid, doc, 1, 10).unwrap();
    eng.people.advance_days(18);
    assert!(eng.people.pawns[&kid].is_adult());

    // S06: Mentoring requires accessible room + able mentor; research validates DAG & unlocks once.
    assert_eq!(
        eng.people.step_mentoring(doc, kid, "crafting", false, 50),
        Err(RuleError::NoAccess)
    );
    assert_eq!(
        eng.people
            .step_mentoring(doc, kid, "crafting", true, 120)
            .unwrap(),
        (2, 20)
    );
    let mut tree = ResearchData::base_tree(col);
    assert!(tree.validate_graph().is_ok());
    tree.select_project("noumena.base:metallurgy").unwrap();
    assert!(!tree.step_research(60, 5).unwrap());
    assert!(tree.step_research(60, 0).unwrap());
    assert!(tree.unlocked.contains(&"noumena.base:ingot".to_owned()));
    assert_eq!(tree.unlock_notices.len(), 1);

    // Cycle in research tree fails admission!
    tree.projects.insert(
        "mod:cycle_a".into(),
        ResearchProjectData {
            definition: "mod:cycle_a".into(),
            prerequisites: vec!["mod:cycle_b".into()],
            work_required: 10,
            work_done: 0,
            material_def: "noumena.base:ore".into(),
            material_required: 1,
            material_spent: 0,
            unlocks: Vec::new(),
        },
    );
    tree.projects.insert(
        "mod:cycle_b".into(),
        ResearchProjectData {
            definition: "mod:cycle_b".into(),
            prerequisites: vec!["mod:cycle_a".into()],
            work_required: 10,
            work_done: 0,
            material_def: "noumena.base:ore".into(),
            material_required: 1,
            material_spent: 0,
            unlocks: Vec::new(),
        },
    );
    assert_eq!(tree.validate_graph(), Err(RuleError::InvalidDefinition));
}
