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
