import argparse
import os
import signal
import sys

sys.dont_write_bytecode = True

from cluster import Cluster
import image
import release
from source import source


def main():
    parser = argparse.ArgumentParser(description="Noumena Kubernetes CI workloads")
    commands = parser.add_subparsers(dest="action", required=True)
    build = commands.add_parser("image")
    build.add_argument("--tag", required=True)
    build.add_argument("--release-tag", help="canonical Gitea tag to verify for release promotion")
    build.add_argument("--platforms", default="linux/amd64")
    build.add_argument("--publish-latest", action="store_true")
    build = commands.add_parser("release-build")
    build.add_argument("--target", choices=[release.X86, release.ARM], required=True)
    build.add_argument("--out", required=True)
    commands.add_parser("cleanup")
    opts = parser.parse_args()
    cluster = Cluster(os.environ["NOUMENA_CI_RUN_ID"])
    if opts.action == "cleanup":
        cluster.cleanup(discover=True)
        return
    def cancel(*_):
        raise KeyboardInterrupt()
    signal.signal(signal.SIGTERM, cancel)
    try:
        sha = source()
        (image if opts.action == "image" else release).run(cluster, opts, sha)
    finally:
        cluster.cleanup()


if __name__ == "__main__":
    main()
