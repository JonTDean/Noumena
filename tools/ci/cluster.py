import json
import os
import re
import subprocess
import time
import uuid

from logstream import LogStream

FINALIZER = "ci.noumena.org/collect"
NAMESPACE = "noumena-ci-jobs"


class Cluster:
    def __init__(self, run):
        if not re.fullmatch(r"[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?", run):
            raise ValueError("NOUMENA_CI_RUN_ID must be a DNS label")
        if os.getenv("NOUMENA_CI_NAMESPACE", NAMESPACE) != NAMESPACE:
            raise ValueError("unexpected CI namespace")
        self.labels = {"app.kubernetes.io/managed-by": "noumena-ci", "ci.noumena.org/run": run}
        self.created = []

    def call(self, *args, timeout=60, **kw):
        kw.setdefault("stdout", subprocess.PIPE)
        return subprocess.run(["kubectl", "-n", NAMESPACE, *args], check=True,
                              timeout=timeout, **kw).stdout

    def create(self, role, spec, sha):
        name = f"noumena-{role}-{uuid.uuid4().hex[:16]}"
        labels = {**self.labels, "ci.noumena.org/source": sha}
        meta = {"name": name, "labels": labels, "finalizers": [FINALIZER]}
        body = {"apiVersion": "v1", "kind": "Pod", "metadata": meta, "spec": spec}
        self.created.append(name)
        self.call("create", "-f", "-", input=json.dumps(body).encode())
        print(f"Created {name} for {sha}", flush=True)
        return name

    def pod(self, name, optional=False):
        args = ["get", "pod", name, "-o", "json"]
        if optional:
            args.append("--ignore-not-found")
        data = self.call(*args)
        if optional and not data.strip():
            return None
        pod = json.loads(data)
        labels = pod["metadata"].get("labels", {})
        if any(labels.get(k) != v for k, v in self.labels.items()):
            raise ValueError(f"pod {name} belongs to another run")
        return pod

    def wait(self, name, desired, timeout):
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            status = self.pod(name).get("status", {})
            for entry in status.get("containerStatuses", []):
                state = entry["state"]
                if entry["name"] == "work" and desired in state:
                    return state[desired]
                if "terminated" in state:
                    raise RuntimeError(f"{name} terminated early: {state}")
            if status.get("phase") in ("Failed", "Succeeded"):
                raise RuntimeError(f"{name} unexpectedly {status['phase']}")
            time.sleep(0.2)
        raise TimeoutError(f"{name} waiting for {desired}")

    def delete(self, name, uid):
        path = f"/api/v1/namespaces/{NAMESPACE}/pods/{name}"
        body = {"apiVersion": "v1", "kind": "DeleteOptions", "gracePeriodSeconds": 10,
                "preconditions": {"uid": uid}}
        self.call("delete", "--raw", path, "-f", "-", input=json.dumps(body).encode())

    def remove(self, name, wait=False):
        pod = self.pod(name, optional=True)
        if pod is None:
            return
        meta = pod["metadata"]
        if not meta.get("deletionTimestamp"):
            self.delete(name, meta["uid"])
        finalizers = meta.get("finalizers", [])
        if FINALIZER in finalizers:
            index = finalizers.index(FINALIZER)
            patch = [{"op": "test", "path": "/metadata/uid", "value": meta["uid"]},
                     {"op": "test", "path": f"/metadata/finalizers/{index}", "value": FINALIZER},
                     {"op": "remove", "path": f"/metadata/finalizers/{index}"}]
            self.call("patch", "pod", name, "--type=json", "-p", json.dumps(patch))

        if wait:
            deadline = time.monotonic() + 120
            while time.monotonic() < deadline:
                if self.pod(name, optional=True) is None:
                    return
                time.sleep(1)
            raise TimeoutError(f"{name} still present after deletion")

    def cleanup(self, discover=False):
        names = self.created
        if discover:
            selector = ",".join(f"{k}={v}" for k, v in self.labels.items())
            data = self.call("get", "pods", "-l", selector, "-o", "json")
            names = [p["metadata"]["name"] for p in json.loads(data)["items"]]
        errors = []
        for name in reversed(names):
            try:
                self.remove(name)
            except Exception as exc:
                errors.append(f"{name}: {exc}")
        if errors:
            raise RuntimeError("cleanup failed: " + ", ".join(errors))

    def execute(self, name, *args, **kw):
        return self.call("exec", "-i", name, "--", *args, timeout=7200, **kw)

    def follow_logs(self, name):
        self.pod(name)
        return LogStream(["kubectl", "-n", NAMESPACE, "logs", "--follow", name])
