# Hosting a Noumena dedicated server (v0.6+)

Noumena supports self-hosted multiplayer dedicated servers (`PROTOCOL_VERSION = 1`) for
2–8 players running separate colonies in a shared world or cooperating on one colony.

## Server flags and environment variables

| Flag | Environment variable | Default | Purpose |
|---|---|---|---|
| `--listen <ADDR>` | `NOUMENA_LISTEN_ADDR` | *(off)* | TCP bind address for multiplayer clients (e.g. `0.0.0.0:7777`) |
| `--health-addr <ADDR>` | `NOUMENA_HEALTH_ADDR` | *(off)* | HTTP readiness/liveness probe endpoint (e.g. `0.0.0.0:8080`) |
| `--max-players <N>` | `NOUMENA_MAX_PLAYERS` | `8` | Maximum concurrent connected clients |
| `--coop` | `NOUMENA_COOP` | `false` | Share one cooperative faction across all players instead of separate colonies |
| `--source-url <URL>` | `NOUMENA_SOURCE_URL` | `https://git.obaven.org/jdean/Noumena` | AGPL §13 source-code URL advertised in the server handshake |
| `--mod <DIR>` | *(repeatable)* | *(none)* | External mod packages packed & distributed to connecting clients |

> **AGPL-3.0 §13 compliance:** If you host a modified build of `noumena-server`, set
> `--source-url` (`NOUMENA_SOURCE_URL`) to the public URL of your Corresponding Source.
> Clients display this URL prominently whenever connected.

## Running with Docker Compose

From `deploy/docker/`:

```bash
NOUMENA_SEED=42 NOUMENA_COOP=false docker compose up -d
```

Game traffic listens on TCP port `7777`; health probes listen on TCP port `8080`.

## Running on Kubernetes with Helm

Install the chart in `deploy/helm/noumena-server/`:

```bash
helm upgrade --install noumena deploy/helm/noumena-server \
  --set server.seed=42 \
  --set server.coop=false \
  --set server.maxPlayers=8 \
  --set server.sourceUrl="https://git.obaven.org/jdean/Noumena"
```

Or apply the plain Kustomize manifests in `deploy/k8s/`:

```bash
kubectl apply -k deploy/k8s/
```
