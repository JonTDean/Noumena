import json
import os
from pathlib import Path
import re
import subprocess
import time

from gitea import Gitea, token, verify_tag
from image_index import check_digest, check_platform, publish_index, tag_digest, verify_index
from source import RELEASE_TAG, is_prerelease, release_image_tag, release_tag_object, release_version
from workload import spec, workspace

PARITY = ["--seed", "42", "--ticks", "600", "--unlimited"]


def validate_tag(tag, latest):
    if not re.fullmatch(r"[A-Za-z0-9_][A-Za-z0-9_.-]{0,127}", tag) or tag == "latest":
        raise ValueError("invalid destination tag")
    if latest and not re.fullmatch(r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)", tag):
        raise ValueError("latest requires a stable version")


def destination_tag(opts):
    if opts.release_tag is None:
        validate_tag(opts.tag, opts.publish_latest)
        return opts.tag
    if release_version(opts.release_tag) != opts.tag:
        raise ValueError("image version must match --release-tag")
    if opts.publish_latest and is_prerelease(opts.release_tag):
        raise ValueError("latest requires a stable version")
    destination = release_image_tag(opts.release_tag)
    validate_tag(destination, False)
    return destination


def kaniko_args(arch, rust, runtime, candidate, sha, *, jobs=None):
    registry = candidate.split("/")[0]
    args = ["/kaniko/executor", "--context=dir:///workspace",
            "--dockerfile=/workspace/deploy/docker/Dockerfile.server",
            f"--destination={candidate}", f"--custom-platform=linux/{arch}",
            "--build-arg=BUILDPLATFORM=linux/amd64", f"--build-arg=TARGETARCH={arch}",
            f"--build-arg=RUST_IMAGE={rust}", f"--build-arg=RUNTIME_IMAGE={runtime}",
            f"--label=org.opencontainers.image.revision={sha}",
            f"--registry-certificate={registry}=/registry/ca.crt"]
    if jobs is not None:
        args.append(f"--build-arg=CARGO_BUILD_JOBS={jobs}")
    return args


def check_stop(ms, code, log):
    lines = log.splitlines()
    if ms >= 5000 or code != 0 or not lines or not re.fullmatch(
            rb"tick=[0-9]+ hash=[0-9a-f]{16}", lines[-1]):
        raise RuntimeError(f"stop failed after {ms} ms: exit={code}, last={lines[-1:]!r}")


def verify(cluster, image, sha):
    host = subprocess.check_output(["cargo", "run", "-q", "--locked", "-p",
                                    "noumena_server", "--", *PARITY], timeout=3600)
    pod = cluster.create("server", spec(image, "server"), sha)
    cluster.wait(pod, "running", 600)
    # Exec keeps stderr (including the health listener diagnostic) separate from stdout.
    logs = cluster.execute(pod, "/usr/local/bin/noumena-server", *PARITY,
                           "--health-addr", "127.0.0.1:0")
    if host != logs or not re.fullmatch(rb"tick=600 hash=[0-9a-f]{16}\n", logs):
        raise RuntimeError(f"parity failed: host={host!r}, image={logs!r}")
    cluster.execute(pod, "/usr/local/bin/noumena-server", "healthcheck")
    # Attach before deletion: kubelet may remove the terminated container's logs.
    with cluster.follow_logs(pod) as capture:
        before = cluster.pod(pod)
        state = before["status"]["containerStatuses"][0]["state"]
        if "running" not in state:
            raise RuntimeError("server exited before stop")
        start = time.monotonic()
        cluster.delete(pod, before["metadata"]["uid"])
        terminal = cluster.wait(pod, "terminated", 15)
        ms = int((time.monotonic() - start) * 1000)
        check_stop(ms, terminal["exitCode"], capture.finish())
    return {"parity": logs.decode().strip(), "stop_ms": ms}


def build_candidates(cluster, crane, candidate, platforms, sha):
    def resolve(ref, platform):
        return ref.split("@", 1)[0] + "@" + check_digest(crane("digest", "--platform", platform, ref))

    dockerfile = Path("deploy/docker/Dockerfile.server").read_text()
    def base(arg):
        return re.search(r"^ARG " + arg + r"=([^\s]+)$", dockerfile, re.M)[1]

    rust = resolve(base("RUST_IMAGE"), "linux/amd64")
    jobs = os.environ.get("CARGO_BUILD_JOBS")
    images = {}
    for platform in platforms:
        arch = platform.split("/")[1]
        runtime = resolve(base("RUNTIME_IMAGE"), platform)
        pod = workspace(cluster, "build-" + arch, os.environ["NOUMENA_KANIKO_IMAGE"], sha,
                        kind="kaniko", credentials=True)
        tag = candidate + "-" + arch
        cluster.execute(pod, *kaniko_args(arch, rust, runtime, tag, sha, jobs=jobs), stdout=None)
        ref = resolve(tag, platform)
        check_platform(crane, ref, platform, sha)
        images[platform] = ref
        cluster.remove(pod, wait=True)
    args = ["index", "append", "--tag", candidate]
    for ref in images.values():
        args.extend(["--manifest", ref])
    crane(*args)
    digest = check_digest(crane("digest", candidate))
    return digest, {platform: ref.rsplit("@", 1)[1] for platform, ref in images.items()}


def record_image(path, sha, repo, tag, digest, platforms, result, *, registry_tag=None):
    result = dict(result, source_sha=sha, repository=repo, tag=tag, digest=digest,
                  platforms=platforms, registry_tag=registry_tag or tag)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(result, indent=2) + "\n")
    print(path.read_text(), end="")


def gitea_release_check(opts, sha):
    tag = opts.release_tag
    if tag is None:
        if (opts.publish_latest or os.environ.get("CI_PIPELINE_EVENT") == "tag"
                or RELEASE_TAG.fullmatch("v" + opts.tag.replace("_", "+"))):
            raise ValueError("release image promotion requires --release-tag")
        return None
    if release_version(tag) != opts.tag:
        raise ValueError("image version must match --release-tag")
    tag_object = release_tag_object(tag, sha)
    api = Gitea(token("GITEA_RELEASE_TOKEN"))

    def check():
        verify_tag(api, tag, tag_object)

    check()
    return check


def run(cluster, opts, sha):
    destination = destination_tag(opts)
    platforms = opts.platforms.split(",")
    if sorted(platforms) not in (["linux/amd64"], ["linux/amd64", "linux/arm64"]):
        raise ValueError("platforms must include linux/amd64 and optionally linux/arm64")
    check = gitea_release_check(opts, sha)
    registry = os.environ["NOUMENA_REGISTRY"]
    repo = f"{registry}/noumena/noumena-server"
    candidate = f"{repo}:candidate-{sha[:12]}-{os.environ['NOUMENA_CI_RUN_ID']}"
    tool = workspace(cluster, "registry", os.environ["NOUMENA_CI_IMAGE"], sha,
                     kind="registry", credentials=True, checkout=False)

    def crane(*args):
        return cluster.execute(tool, "crane", *args, stderr=subprocess.PIPE)

    existing = tag_digest(crane, f"{repo}:{destination}")
    digest, built = ((existing, None) if existing
                     else build_candidates(cluster, crane, candidate, platforms, sha))
    indexed = verify_index(crane, repo, digest, platforms, sha)
    if built is not None and indexed != built:
        raise ValueError("candidate index differs from verified platform images")
    result = verify(cluster, f"{repo}@{indexed['linux/amd64']}", sha)
    publish_index(crane, repo, destination, digest, before_promotion=check)
    if opts.publish_latest:
        check()
        crane("tag", f"{repo}@{digest}", "latest")
        if check_digest(crane("digest", f"{repo}:latest")) != digest:
            raise ValueError("promotion verification failed: latest")
    record_image(Path("target/ci/image.json"), sha, repo, opts.tag, digest, indexed, result,
                 registry_tag=destination)
