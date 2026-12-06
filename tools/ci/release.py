import os
from pathlib import Path
import shutil
import tarfile
import tempfile

from workload import workspace

X86 = "x86_64-unknown-linux-gnu"
ARM = "aarch64-unknown-linux-gnu"


def run(cluster, opts, sha):
    native = opts.target == X86
    image = os.environ["NOUMENA_RELEASE_IMAGE" if native else "NOUMENA_CI_IMAGE"]
    pod = workspace(cluster, "release", image, sha)
    packages = ["noumena-server", "noumena-client", "noumena-mod"] if native else ["noumena-server"]
    target = opts.target if native else ARM + ".2.28"
    args = ["cargo", "build" if native else "zigbuild", "--release", "--locked", "--target", target]
    jobs = os.environ.get("CARGO_BUILD_JOBS")
    if jobs is not None:
        args.extend(["--jobs", jobs])
    for package in packages:
        args.extend(["-p", "noumena_mod_cli" if package == "noumena-mod" else package.replace("-", "_")])
    cluster.execute(pod, *args, stdout=None)
    output = Path(opts.out)
    output.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryFile() as archive, tempfile.TemporaryDirectory(dir=output) as staging:
        cluster.execute(pod, "tar", "-cf", "-", "-C", f"target/{opts.target}/release",
                        *packages, stdout=archive)
        archive.seek(0)
        with tarfile.open(fileobj=archive) as tar:
            if sorted(tar.getnames()) != sorted(packages):
                raise ValueError("unexpected release archive contents")
            for name in packages:
                member = tar.getmember(name)
                if not member.isfile() or member.size == 0:
                    raise ValueError(f"missing release binary: {name}")
                dest = Path(staging, name)
                with tar.extractfile(member) as src, dest.open("wb") as out:
                    shutil.copyfileobj(src, out)
                dest.chmod(0o755)
        for name in packages:
            Path(staging, name).replace(output / name)
