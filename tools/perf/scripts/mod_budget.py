"""Fail closed on public mod spike evidence. Run with the driver output JSON path."""
import json
import math
import re
import sys
from collections import defaultdict
from statistics import median

REPEATS = 7
OBSERVED_REPEATS = 3
MEASURED_TICKS = 12


def require(predicate, message):
    if not predicate:
        raise ValueError(message)


def positive(value):
    return type(value) is int and value > 0


def p95(values):
    return sorted(values)[math.ceil(len(values) * 0.95) - 1]


def provenance(info):
    for key in ("machine", "load", "load_end", "compiler", "cargo", "utc", "command", "features", "profile"):
        require(isinstance(info[key], str) and info[key].strip(), f"missing {key}")
    environment = info["environment"]
    require(isinstance(environment, dict), "missing build environment")
    for key in ("CARGO_BUILD_JOBS", "CARGO_INCREMENTAL", "RUSTFLAGS", "RAYON_NUM_THREADS", "CARGO_TARGET_DIR"):
        value = environment[key]
        require(value is None or isinstance(value, str), f"invalid build environment value for {key}")
    require(info["profile"] == "release", "optimized profile required")
    require(re.fullmatch("[0-9a-f]{40}", info["source"]), "missing source revision")
    for path in ("content/base/rules","crates/noumena_mod_sdk","wit/api","tools/perf/guests"):
        require(re.fullmatch("[0-9a-f]{40}",info["source_trees"][path]), "missing source tree")
    hashes = info["hashes"]
    for key in ("base.wasm","census","herd","payroll","native_data","wasm_data","binary","cargo_lock",
                "cli","census_lock","herd_lock","payroll_lock"):
        require(re.fullmatch("[0-9a-f]{64}", hashes[key]), f"invalid {key} hash")
    require(hashes["native_data"] == hashes["wasm_data"], "different base data")
    require(len({hashes[k] for k in ("census","herd","payroll")}) == 3, "duplicate workloads")


def check_trace(row, intervals):
    mods, guest_base = row["mods"], row["backend"] == "wasm"
    expected_systems = 2 + 3 * mods
    instances = 2 * (2 * guest_base + 3 * mods)
    trace = row["trace"]
    require(len(trace) == (MEASURED_TICKS if row["observed"] else 0), "missing invocation trace")
    require((row["cold"] is not None) == row["observed"], "missing cold invocation trace")
    cold = [row["cold"]] if row["observed"] else []
    for index, w in enumerate(cold + trace):
        require(w["plans"] == w["runs"] == expected_systems, "incomplete rule schedule")
        require(w["guest_instances"] == instances, "incorrect fresh guest instance count")
        require(type(w["base_visits"]) is int and w["base_visits"] >= 0, "missing query work")
        if instances:
            require(0 < w["instance_setup_ns"] <= w["guest_ns"], "missing instance costs")
            require(positive(w["guest_calls"]) and positive(w["guest_bytes"]), "missing guest traffic")
        if mods:
            q = w["census"]
            require(q and positive(q["ns"]) and positive(q["invoke_ns"])
                    and q["ns"] <= q["invoke_ns"] <= w["guest_ns"], "missing guest interval")
            require(positive(q["host_response_ns"]) and q["host_response_ns"] < q["ns"],
                    "missing host response or guest return interval")
            require(positive(q["fuel"]) and positive(q["memory"]), "native timing surrogate")
            require(positive(q["calls"]) and q["calls"] == 4 and positive(q["bytes"])
                    and q["bytes"] >= 20016 + 72 + 32, "missing census transfer")
            require(q["calls"] <= w["guest_calls"] and q["bytes"] <= w["guest_bytes"],
                    "census transfer exceeds whole-tick guest traffic")
            if index > 0:
                intervals[row["backend"]].append(q["ns"])
        else:
            require(w["census"] is None, "unexpected census")


def validate(report):
    try:
        return _validate(report)
    except (KeyError, IndexError, TypeError, ZeroDivisionError) as error:
        raise ValueError(f"malformed mod benchmark evidence: {error}") from error


def _validate(report):
    provenance(report["provenance"])
    groups = defaultdict(dict)
    intervals = defaultdict(list)
    initial, final, herds = set(), set(), set()
    for row in report["samples"]:
        backend, mods, observed = row["backend"], row["mods"], row["observed"]
        require(backend in ("native","wasm") and type(mods) is type(observed) is bool, "invalid arm")
        require(row["warmup"] == 4 and row["founders"] == [1000,10000,20000], "incorrect start")
        require(row["final_counts"] == row["founders"] and all(positive(n) for n in row["final_counts"]),
                "incorrect final populations")
        require(positive(row["setup_ns"]), "missing setup timing")
        for key, values in (("initial_ecology", initial), ("final_ecology", final)):
            require(re.fullmatch("[0-9a-f]{16}",row[key]), "missing ecology digest")
            values.add(row[key])
        ticks = row["tick_ns"]
        require(len(ticks) == MEASURED_TICKS and all(positive(t) for t in ticks), "invalid tick samples")
        group = groups[backend, mods, observed]
        index = row["repeat"]
        require(type(index) is int and index not in group, "duplicate replicate")
        group[index] = sum(ticks)
        check_trace(row, intervals)
        effects = row["guest_effects"]
        if mods:
            require(len(effects) == 3 and effects[0] == [16,1000,20016,500515]
                    and effects[2] == [16,1,36,17] and effects[1][:3] == [16,64,4688]
                    and positive(effects[1][3]), "incorrect census, herd, or payroll outcome")
            herds.add(effects[1][3])
        else:
            require(effects == [[0]*4]*3, "unexpected third-party effects")
    require(len(initial) == len(final) == len(herds) == 1 and initial != final,
            "starting ecology, deterministic final ecology or herd receipt mismatch")
    summary = {}
    for backend in ("native","wasm"):
        for mods in (False,True):
            for observed, count in ((False,REPEATS),(True,OBSERVED_REPEATS)):
                require(set(groups[backend,mods,observed]) == set(range(count)), "replicates missing")
        plain, extra = (groups[backend,m,False] for m in (False,True))
        overhead = median([100 * (extra[i] / plain[i] - 1) for i in plain])
        latency = p95(intervals[backend])
        summary[backend] = dict(overhead_percent=overhead, query_p95_ns=latency,
                                query_max_ns=max(intervals[backend]), base_tick_ns=median(plain.values())/MEASURED_TICKS)
        require(overhead <= 20.0, f"{backend} mod overhead {overhead:.2f}% exceeds 20%")
        require(latency <= 50_000, f"{backend} census query p95 {latency} ns exceeds 50000")
    return summary


if __name__ == "__main__":
    with open(sys.argv[1]) as source:
        print(json.dumps(validate(json.load(source)), indent=2))
