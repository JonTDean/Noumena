mod imports;
use noumena_perf::scenario::{Scenario, run};

#[test]
fn combined_fixture_places_both_populations_and_focuses_the_view() {
    let r = run(
        &Scenario {
            name: "ecology-combined",
            ticks: 2,
        },
        0,
    )
    .unwrap();
    assert_eq!(r.details["initial_animals"], 10_000);
    assert_eq!(r.details["initial_plants"], 50_000);
    assert!(r.details["active_animals"] > 0 && r.details["ambient_animals"] > 0);
    assert_eq!(
        r.details["active_animals"] + r.details["ambient_animals"],
        r.details["final_animals"]
    );
    assert_eq!(r.details["samples"], 2);
    let budgets = noumena_perf::budget::Budgets::from_toml(include_str!(
        "../../../../docs/perf/budgets.toml"
    ))
    .unwrap();
    let evidence_fails = |r: &_| {
        budgets
            .check("0.2", std::slice::from_ref(r))
            .unwrap()
            .iter()
            .any(|e| {
                matches!(
                    e,
                    noumena_perf::budget::BudgetFailure::Metric {
                        metric: "evidence",
                        ..
                    }
                )
            })
    };
    assert!(!evidence_fails(&r));
    for key in [
        "initial_animals",
        "births_plants",
        "active_animals",
        "final_last_id",
        "samples",
    ] {
        let mut missing = r.clone();
        missing.details.remove(key);
        assert!(evidence_fails(&missing), "{key}");
    }
    let mut inconsistent = r;
    *inconsistent.details.get_mut("deaths_animals").unwrap() += 1;
    assert!(evidence_fails(&inconsistent));
}

#[test]
fn soak_requires_actual_turnover() {
    assert!(
        run(
            &Scenario {
                name: "ecology-soak",
                ticks: 4
            },
            0
        )
        .unwrap_err()
        .to_string()
        .contains("turnover")
    );
}

#[test]
fn the_limits_fixture_is_the_combined_one_measured_against_the_mod_limits() {
    let [combined, r] = ["ecology-combined", "ecology-limits"]
        .map(|name| run(&Scenario { name, ticks: 2 }, 0).unwrap());
    let hash = |r: &noumena_perf::scenario::PerfResult| r.details["final_state_hash"];
    assert_eq!(
        hash(&r),
        hash(&combined),
        "measuring leaves the run as it was"
    );
    assert_eq!(r.details["initial_animals"], 10_000);
    assert_eq!(r.details["initial_plants"], 50_000);
    let most = |ask: &str| r.details[&format!("max_{ask}")];
    for ask in [
        "domain_tiles",
        "map_peak_bytes",
        "working_set_bytes",
        "records_changed",
    ] {
        assert!(most(ask) > 0, "{ask}");
    }
    let (animal, plant) = (
        most("animal_footprint_chunks"),
        most("plant_footprint_chunks"),
    );
    assert!(animal > 0 && plant > 0);
    assert!(most("tick_footprint_chunks") >= animal.max(plant));
    assert!(most("map_peak_bytes") <= most("working_set_bytes"));
    assert!(r.details["run_domains"] > 0 && r.details["run_domain_bytes"] > 0);
}
