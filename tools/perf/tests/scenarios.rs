use noumena_perf::scenario::{SCENARIOS, Scenario, run};

#[test]
fn world_scenarios_are_registered() {
    for name in [
        "new-world-first-view",
        "idle-world",
        "dam-break-6-chunks",
        "dam-break-memory",
        "load-500-chunks",
    ] {
        assert!(SCENARIOS.iter().any(|s| s.name == name), "missing {name}");
    }
}

#[test]
fn idle_world_measures_requested_simulation_ticks() {
    let result = run(
        &Scenario {
            name: "idle-world",
            ticks: 12,
        },
        42,
    )
    .unwrap();
    assert_eq!(result.ticks, 12);
    assert!(result.ticks_per_second.is_finite() && result.ticks_per_second > 0.0);
    assert_eq!(
        result.details["final_tick"] - result.details["start_tick"],
        12
    );
    assert!(result.details["start_tick"] > 0);
    assert_eq!(result.details["visible_chunks"], 12);
    assert_eq!(result.details["view_slices"], 60);
    assert_eq!(result.details["resident_view_and_margin_chunks"], 30);
    assert!(result.details["initial_unsettled_chunks"] > 0);
    assert_eq!(result.details["settled_water_depth"], 7);
    assert!(result.details["resident_chunks"] > result.details["visible_chunks"]);
    assert_eq!(result.details["unsettled_chunks"], 0);
    assert!(result.memory_bytes.unwrap() > 0);
    assert!(result.fps.is_none());
}

#[test]
fn unknown_scenario_is_an_error() {
    assert!(
        run(
            &Scenario {
                name: "not-real",
                ticks: 1
            },
            42
        )
        .is_err()
    );
}

#[test]
fn load_scenario_streams_saved_view_before_reading_cold_chunks() {
    let result = run(
        &Scenario {
            name: "load-500-chunks",
            ticks: 0,
        },
        42,
    )
    .unwrap();
    assert_eq!(result.details["modified_chunks"], 500);
    assert_eq!(result.details["logical_hash_matches"], 1);
    assert_eq!(result.details["view_slices"], 60);
    assert_eq!(result.details["slice_tiles"], 60 * 1024);
    assert_eq!(result.details["payload_reads_before_pan"], 12);
    assert_eq!(result.details["pending_before_pan"], 488);
    assert_eq!(result.details["payload_reads_after_pan"], 13);
    assert_eq!(result.details["saved_marker_tiles"], 60);
    assert_eq!(result.details["cold_marker_tiles"], 1);
    assert!(result.elapsed_ms.is_finite() && result.elapsed_ms > 0.0);
}

#[test]
fn first_view_contains_twelve_columns_and_five_levels() {
    let result = run(
        &Scenario {
            name: "new-world-first-view",
            ticks: 0,
        },
        42,
    )
    .unwrap();
    assert_eq!(result.details["view_slices"], 60);
    assert_eq!(result.details["slice_tiles"], 60 * 1024);
    assert!(result.memory_bytes.unwrap() > 0);
}

#[test]
fn authored_routes_cover_real_height_transitions_and_cache_states() {
    let r = run(
        &Scenario {
            name: "path-cross-level",
            ticks: 0,
        },
        42,
    )
    .unwrap();
    for key in [
        "stairs",
        "ramp",
        "drop",
        "cold",
        "warm",
        "rebuilt",
        "query_p99_ns",
    ] {
        assert!(r.details[key] > 0, "{key}");
    }
    assert!(r.details["min_edges"] > 4);
    assert_eq!(r.details["cross_chunk"], r.details["samples"]);
}
