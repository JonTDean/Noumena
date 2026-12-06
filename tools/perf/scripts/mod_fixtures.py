"""Build isolated public SDK workloads and two scale configurations of the shipped base."""
from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[3]
SOURCE = ROOT / "content/base"
GUESTS = ROOT / "tools/perf/guests"
GUEST_NAMES = ("census", "herd", "payroll")


def build(cli, dest):
    dest.mkdir(exist_ok=False, parents=True)
    for backend in ("native", "wasm"):
        base = dest / backend
        shutil.copytree(SOURCE, base, ignore=shutil.ignore_patterns("rules"))
        ecology = base / "data/ecology.toml"
        data = ecology.read_text()
        for key, old, new in [
            ("habitat_side", 32, 384), ("initial_plants", 96, 20000),
            ("initial_animals", 16, 10000), ("animals_per_chunk", 32, 128),
            ("plants_per_chunk", 256, 512),
        ]:
            before = f"{key} = {old}\n"
            if data.count(before) != 1:
                raise ValueError(f"expected one {before!r}")
            data = data.replace(before, f"{key} = {new}\n")
        ecology.write_text(data + """
[[definitions]]
id = "noumena.base:synthetic_pawn"
kind = "component"
schema = { kind = "opaque", version = 1, max_bytes = 8 }
""")
        if backend == "wasm":
            manifest = base / "package.toml"
            manifest.write_text(manifest.read_text().replace("data =", 'server = "base.wasm"\ndata =', 1))
            subprocess.run([cli, "build", base, "--manifest-path", SOURCE / "rules/Cargo.toml"], check=True)
    for name in GUEST_NAMES:
        package = dest / name
        subprocess.run([cli, "new", package], check=True)
        (package / "package.toml").write_text(f"""
id = "spike.{name}"
version = "0.1.0"
api = {{ major = 0, minor = 1 }}
dependencies = {{ "noumena.base" = "*" }}
server = "workload.wasm"

[[systems]]
id = "spike.{name}:work"
phase = "lifecycle"
""")
        shutil.copyfile(GUESTS / "rule.rs", package / "src/lib.rs")
        shutil.copyfile(GUESTS / f"{name}.rs", package / "src/workload.rs")
        subprocess.run([cli, "build", package], check=True)


if __name__ == "__main__":
    build(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
