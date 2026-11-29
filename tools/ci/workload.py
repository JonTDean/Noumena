import os
import subprocess
import tempfile


def source():
    def git(*args):
        return subprocess.check_output(["git", *args]).decode().strip()

    if git("status", "--porcelain", "--untracked-files=normal"):
        raise ValueError("build requires a clean checkout")
    sha = git("rev-parse", "HEAD")
    for key in ("SOURCE_SHA", "GITHUB_SHA"):
        if os.environ.get(key, sha) != sha:
            raise ValueError(f"{key} differs from checkout")
    return sha


def spec(image, kind="tool", args=None, credentials=False):
    kaniko = kind == "kaniko"
    uid = {"kaniko": 0, "server": 65532, "tool": 1000, "registry": 1000}[kind]
    caps = {"drop": ["ALL"]}
    if kaniko:
        caps["add"] = ["CHOWN", "DAC_OVERRIDE", "FOWNER", "SETGID", "SETUID",
                       "SETFCAP", "SYS_CHROOT"]
    security = {"runAsUser": uid, "runAsGroup": uid, "runAsNonRoot": bool(uid),
                "allowPrivilegeEscalation": False, "capabilities": caps}
    mount = "/data" if kind == "server" else "/workspace"
    heavy = kind in ("tool", "kaniko")
    storage = "40Gi" if heavy else "1Gi"
    if heavy:
        requests = {"cpu": "2", "memory": "6Gi", "ephemeral-storage": "1Gi"}
        limits = {"cpu": "8", "memory": "12Gi", "ephemeral-storage": storage}
    else:
        requests = {"cpu": "100m", "memory": "128Mi", "ephemeral-storage": "128Mi"}
        limits = {"cpu": "1", "memory": "256Mi", "ephemeral-storage": storage}
    mounts = [{"name": "scratch", "mountPath": mount}]
    volumes = [{"name": "scratch", "emptyDir": {"sizeLimit": storage}}]
    env = []
    if credentials:
        volumes.append({"name": "registry", "secret": {"secretName": "harbor-ci-push",
                        "items": [{"key": "config.json", "path": "config.json"},
                                  {"key": "ca.crt", "path": "ca.crt"}]}})
        mounts.append({"name": "registry", "mountPath": "/registry", "readOnly": True})
        env = [{"name": "DOCKER_CONFIG", "value": "/registry"},
               {"name": "SSL_CERT_DIR", "value": "/etc/ssl/certs:/registry"}]
    container = {"name": "work", "image": image, "securityContext": security,
                 "volumeMounts": mounts, "env": env, "workingDir": mount,
                 "resources": {"requests": requests, "limits": limits}}
    if kind != "server":
        shell = "/busybox/sh" if kaniko else "/bin/sh"
        sleep = "/busybox/sleep" if kaniko else "sleep"
        container["command"] = [shell, "-c", f"exec {sleep} 10800"]
    if args:
        container["args"] = args
    return {"restartPolicy": "Never", "activeDeadlineSeconds": 10800,
            "terminationGracePeriodSeconds": 10, "automountServiceAccountToken": False,
            "enableServiceLinks": False, "serviceAccountName": "noumena-ci-workload",
            "imagePullSecrets": [{"name": "harbor-ci-pull"}],
            "nodeSelector": {"kubernetes.io/hostname": "obaven-omega"},
            "securityContext": {"fsGroup": uid, "seccompProfile": {"type": "RuntimeDefault"}},
            "containers": [container], "volumes": volumes}


def workspace(cluster, role, image, sha, kind="tool", credentials=False, checkout=True):
    name = cluster.create(role, spec(image, kind, credentials=credentials), sha)
    cluster.wait(name, "running", 600)
    if checkout:
        with tempfile.TemporaryFile() as archive:
            subprocess.run(["git", "archive", "--format=tar", sha], stdout=archive, check=True)
            archive.seek(0)
            tar = "/busybox/tar" if kind == "kaniko" else "tar"
            cluster.execute(name, tar, "-xf", "-", "-C", "/workspace", stdin=archive)
    return name
