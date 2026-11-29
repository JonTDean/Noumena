# Continuous integration

GitHub hosts the repository, pull requests, required `ci` and `dco` checks, and binary
releases. The GitHub Linux jobs use one repository-scoped, ephemeral Actions Runner Controller
pool named `noumena-linux` with capacity one. Each rootless runner uses a prebuilt tool image
and a fresh workspace. Woodpecker continues to run `moon run :ci` on mirrored main commits,
build the shared CI image, and benchmark on the homelab reference machine. The shared CI
image and `moon run root:setup` install tools from `tools/cargo-tools.txt`.

Before enabling these workflows, bootstrap the ARC controller and runner scale set, CI workload
namespace and policies, pinned runner and builder images, and Harbor access with its trusted CA.
The runner needs a Noumena-scoped Harbor robot and access to CI workload pods. The GitHub App
credentials belong to ARC. This pool is for the private repository's trusted writers. Keep
private-fork workflows disabled so untrusted fork code stays off the pool and required checks
block merges. Code from trusted branches runs with the runner's CI namespace and Harbor access.

Main pushes build and smoke-test the server image in Kubernetes and publish it to Harbor as
`ci-<commit SHA>`. Nightly coverage also runs on the homelab. The coverage job summary points
to a Harbor OCI artifact with the LCOV file and source revision. Use `oras pull <reference>`
with access to the registry to retrieve it. Windows and macOS workspace builds can be started
manually through the `platforms` workflow. Native release builds run when a release tag is pushed.

A release tag must pass the existing release gate. Kubernetes builds the Linux binaries and
the image for amd64 and arm64. Before tagging, CI checks both architecture manifests and
verifies the amd64 image against a native build for determinism and graceful shutdown. Stable
releases also update `latest`. GitHub publishes the binary
archives, `SHA256SUMS` and release notes after the image and all binary builds succeed.
GitHub retains the intermediate archives for one day. Existing GHCR images remain available.

## Pulling server images

The Compose and Kustomize defaults point to
`registry.internal.obaven.org/noumena/noumena-server:latest`. To pull, connect over the homelab
LAN or VPN, configure the container engine or Kubernetes node runtime to trust Harbor's CA,
and use pull credentials for the `noumena` project.

- Compose uses `NOUMENA_IMAGE` for the repository and `NOUMENA_VERSION` for the tag. Log in to
  the registry with the container engine and run `docker compose pull` before starting the
  service. For a local build, use `docker compose build` and `docker compose up --pull never`.
- In Kubernetes use a Kustomize overlay to set `images[].newName` and `images[].newTag` as
  needed, and add an `imagePullSecrets` reference to the server pod template. Create the
  registry pull secret in the same namespace as the StatefulSet.
