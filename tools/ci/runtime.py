"""Run an orchestrator command with the pipeline's validated runtime ConfigMap."""
import argparse
import json
import os
import re
import subprocess
import sys

sys.dont_write_bytecode = True

from cluster import NAMESPACE
from storage import REGISTRY

PIPELINES = "noumena-ci-pipelines"
CONFIG = "noumena-ci-runtime"
IMAGE_KEYS = ("NOUMENA_CI_IMAGE", "NOUMENA_RELEASE_IMAGE", "NOUMENA_KANIKO_IMAGE")
FIELDS = {"NOUMENA_CI_NAMESPACE", "NOUMENA_REGISTRY", "CARGO_BUILD_JOBS", *IMAGE_KEYS}
IMAGE_PATH = r"[a-z0-9]+(?:[._-]+[a-z0-9]+)*(?:/[a-z0-9]+(?:[._-]+[a-z0-9]+)*)*"
SUFFIX = r"(?::[A-Za-z0-9_][A-Za-z0-9_.-]{0,127})?@sha256:[0-9a-f]{64}"


def validate(data):
    if (not isinstance(data, dict) or set(data) != FIELDS
            or any(not isinstance(value, str) for value in data.values())):
        raise ValueError("unexpected CI runtime ConfigMap fields")
    if data["NOUMENA_CI_NAMESPACE"] != NAMESPACE or data["NOUMENA_REGISTRY"] != REGISTRY:
        raise ValueError("unexpected CI workload namespace or registry")
    if not re.fullmatch(r"[1-9][0-9]*", data["CARGO_BUILD_JOBS"]):
        raise ValueError("CARGO_BUILD_JOBS must be a positive integer")
    harbor = rf"{re.escape(REGISTRY)}/noumena/{IMAGE_PATH}"
    for key in IMAGE_KEYS:
        image = harbor
        if key == "NOUMENA_KANIKO_IMAGE":
            image = rf"(?:{harbor}|ghcr\.io/osscontainertools/kaniko)"
        if not re.fullmatch(image + SUFFIX, data[key]):
            raise ValueError(f"{key} must name an allowed image pinned to a SHA-256 digest")
    return data


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", nargs=argparse.REMAINDER)
    command = parser.parse_args().command
    if command and command[0] == "--":
        command = command[1:]
    if not command:
        parser.error("provide a command after --")
    try:
        # kubectl's request-timeout override bypasses in-cluster config fallback.
        # Bound the process instead, retaining service-account authentication.
        raw = subprocess.check_output([
            "kubectl", "-n", PIPELINES, "get", "configmap", CONFIG, "-o", "json",
        ], timeout=25)
        config = json.loads(raw)
        data = validate(config["data"])
        os.execvpe(command[0], command, os.environ | data)
    except (OSError, KeyError, ValueError, subprocess.SubprocessError) as exc:
        parser.exit(1, f"CI runtime: {exc}\n")


if __name__ == "__main__":
    main()
