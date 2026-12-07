"""Build the exact fixtures and measure interleaved fresh process/colony replicates."""
import argparse
import hashlib
import json
import os
import platform
import shlex
import subprocess
import sys
import time
from pathlib import Path

sys.dont_write_bytecode = True
from mod_budget import OBSERVED_REPEATS, REPEATS, validate
from mod_fixtures import GUEST_NAMES, ROOT, build


def output(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True).strip()


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def machine_load():
    mem = Path("/proc/meminfo").read_text().splitlines()
    keys = ("MemTotal:", "MemAvailable:", "SwapTotal:", "SwapFree:")
    return Path("/proc/loadavg").read_text().strip() + " " + " ".join(s for s in mem if s.startswith(keys))


def executable(package, name, release=False):
    cmd = ["cargo","build","--offline","--locked","--message-format=json-render-diagnostics","-p",package,"--bin",name]
    if release:
        cmd.append("--release")
    print(shlex.join(cmd), flush=True)
    artifacts = [json.loads(line) for line in output(*cmd).splitlines()]
    return Path(next(m["executable"] for m in artifacts if m.get("target",{}).get("name") == name and m.get("executable")))


def measure(args):
    source = output("git", "rev-parse", "HEAD")
    if output("git", "status", "--porcelain", "--untracked-files=normal"):
        raise ValueError("measure a clean source revision with the output directory outside the checkout")
    args.work.mkdir(parents=True, exist_ok=False)
    fixtures = args.work / "fixtures"
    cli = executable("noumena_mod_cli","noumena-mod")
    perf = executable("noumena_perf","noumena-perf",release=True)
    build(cli, fixtures)
    hashes = {name: digest(fixtures / name / "workload.wasm") for name in GUEST_NAMES}
    for backend in ("native","wasm"):
        hashes[backend + "_data"] = digest(fixtures / backend / "data/ecology.toml")
    hashes.update({"base.wasm":digest(fixtures / "wasm/base.wasm"), "binary":digest(perf),
                   "cargo_lock":digest(ROOT / "Cargo.lock"), "cli":digest(cli)})
    sources = ("content/base/rules","crates/noumena_mod_sdk","wit/api","tools/perf/guests")
    trees = {path:output("git","rev-parse",f"{source}:{path}") for path in sources}
    for name in GUEST_NAMES:
        hashes[name+"_lock"] = digest(fixtures / name / "Cargo.lock")
        for local, tracked in (("lib.rs","rule.rs"), ("workload.rs",name+".rs")):
            if digest(fixtures / name / "src" / local) != digest(ROOT / "tools/perf/guests" / tracked):
                raise ValueError("generated source mismatch")
    cpu = next(s for s in Path("/proc/cpuinfo").read_text().splitlines() if s.startswith("model name"))
    info = dict(source=source, compiler=output("rustc","-vV"), cargo=output("cargo","-V"),
                machine=platform.platform() + " " + cpu, profile="release", features="default",
                load=machine_load(), command=shlex.join(sys.argv), hashes=hashes, source_trees=trees,
                utc=time.strftime("%Y-%m-%dT%H:%M:%SZ",time.gmtime()),
                environment={k:os.environ.get(k) for k in ("CARGO_BUILD_JOBS","CARGO_INCREMENTAL",
                             "RUSTFLAGS","RAYON_NUM_THREADS","CARGO_TARGET_DIR")})
    report = dict(provenance=info,samples=[])
    arms = [("native",False),("native",True),("wasm",False),("wasm",True)]
    for observed, repeats in ((False,REPEATS),(True,OBSERVED_REPEATS)):
        for index in range(repeats):
            order = arms[index % 4:] + arms[:index % 4]
            if index % 2:
                order.reverse()
            for backend, mods in order:
                path = args.work / f"{backend}-{int(mods)}-{int(observed)}-{index}.json"
                cmd = [perf, "mod-spike","--fixtures",fixtures,"--backend",backend,"--out",path]
                if mods:
                    cmd.append("--mods")
                if observed:
                    cmd.append("--observe")
                print(shlex.join(map(str,cmd)), flush=True)
                subprocess.run(cmd, check=True)
                report["samples"].append(dict(json.loads(path.read_text()), repeat=index))
                args.out.write_text(serialize(report))
    info["load_end"] = machine_load()
    args.out.write_text(serialize(report))
    print(json.dumps(validate(report), indent=2))


def serialize(report):
    # One line per raw colony sample. Keep each repetition addressable in a review diff.
    return ('{\n"provenance":'+json.dumps(report["provenance"],sort_keys=True)
            +',\n"samples":[\n'+',\n'.join(json.dumps(s,separators=(",",":"),sort_keys=True)
            for s in report["samples"])+'\n]}\n')


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("work","out"):
        parser.add_argument("--"+name, type=lambda p:Path(p).resolve(), required=True)
    measure(parser.parse_args())
