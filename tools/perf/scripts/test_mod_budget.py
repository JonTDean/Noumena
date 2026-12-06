"""Reject incomplete spike evidence before considering timing thresholds."""
import unittest
from copy import deepcopy
import sys
sys.dont_write_bytecode = True
from mod_budget import validate


def sample(backend, mods, observed):
    census = dict(ns=45000, host_response_ns=6000, invoke_ns=80000, fuel=10000, memory=65536, bytes=20200, calls=4)
    guests = 2 * (3 * mods + 2 * (backend == "wasm"))
    size = 2 + 3 * mods
    work = dict(base_visits=300, plans=size, runs=size, guest_instances=guests,
                instance_setup_ns=10000 * guests, guest_ns=90000 * guests, guest_calls=4 * guests, guest_bytes=20200 * guests,
                census=census if mods else None)
    return dict(backend=backend, mods=mods, observed=observed, setup_ns=1000000,
                warmup=4, founders=[1000,10000,20000], final_counts=[1000,10000,20000],
                initial_ecology="0123456789abcdef", final_ecology="1123456789abcdef",
                cold=deepcopy(work) if observed else None,tick_ns=[1000000]*12, trace=[deepcopy(work) for _ in range(12)] if observed else [],
                guest_effects=[[16,1000,20016,500515],[16,64,4688,10000],[16,1,36,17]] if mods else [[0]*4]*3)


def report():
    rows = [dict(sample(backend, mods, obs), repeat=i) for obs in (False,True)
            for i in range(3 if obs else 7) for backend in ("native","wasm") for mods in (False,True)]
    hashes = {name:"0"*64 for name in ["base.wasm","census","payroll","herd","native_data","wasm_data","binary","cargo_lock"]}
    hashes.update(census="1"*64, payroll="2"*64, herd="3"*64)
    trees = {path:"0"*40 for path in ("content/base/rules","crates/noumena_mod_sdk","wit/api","tools/perf/guests")}
    return dict(provenance=dict(source_trees=trees,source="0"*40, compiler="rustc 1", profile="release", features="default",
                                machine="cpu", load="live", command="run", hashes=hashes), samples=rows)


class ModBudget(unittest.TestCase):
    def test_accept(self):
        validate(report())

    def test_missing_work(self):
        for key in ["founders","trace","guest_effects","setup_ns"]:
            data = report()
            del data["samples"][-1][key]
            with self.subTest(key=key), self.assertRaises(ValueError):
                validate(data)

    def test_reject_native_surrogate_wrong_work_and_over_budget(self):
        for key, bad in [("fuel",0),("memory",0),("bytes",16000),("calls",1),("ns",50001)]:
            data = report()
            for row in data["samples"]:
                for w in row["trace"]:
                    if w["census"]:
                        w["census"][key] = bad
            with self.subTest(key=key), self.assertRaises(ValueError):
                validate(data)

    def test_cold_observations_retain_guest_boundary_evidence(self):
        data = report()
        data["samples"][-1]["cold"]["census"] = None
        with self.assertRaises(ValueError):
            validate(data)

    def test_paired_overhead_budget(self):
        data = report()
        for row in data["samples"]:
            if row["mods"] and not row["observed"]:
                row["tick_ns"] = [1200001] * 12
        with self.assertRaisesRegex(ValueError, "overhead"):
            validate(data)

    def test_repeat_provenance_and_world_requirements(self):
        for mutation in [lambda r:r["samples"].pop(0), lambda r:r["provenance"].pop("compiler"),
                         lambda r:r["provenance"]["hashes"].pop("payroll"),
                         lambda r:r["samples"][0].update(initial_ecology="f"*16),
                         lambda r:r["samples"][-1].update(founders=[999,10000,20000]),
                         lambda r:r["samples"][-1].update(guest_effects=[0,0,0])]:
            data = report()
            mutation(data)
            with self.assertRaises(ValueError):
                validate(data)


if __name__ == "__main__":
    unittest.main()
