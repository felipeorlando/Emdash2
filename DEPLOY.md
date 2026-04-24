# Deploy

## Status

Phase 3 is complete.

The current VPS shape is intentionally split into two additive pieces:

- `emdash-api`, the Rust Tauri binary compiled with `--features web-server`
- `web`, an Nginx container serving `dist/web/` and proxying `/rpc`, `/ws`, and `/health` back to `emdash-api`

## Files added for VPS deployment

- `Dockerfile`, multi-stage build with `web-builder`, `rust-builder`, `app-runtime`, and `web-static` targets
- `docker-compose.yml`, two-service local/VPS stack with a persistent named volume
- `docker/nginx.conf`, SPA static hosting plus API and WebSocket proxying

## Local smoke build commands

```bash
bun run build:web

docker compose build emdash-api web

docker compose up -d
curl http://127.0.0.1:8080/health
```

## Runtime topology

Default compose ports and paths:

- Browser entrypoint: `http://127.0.0.1:8080`
- Rust RPC server inside compose: `emdash-api:8787`
- Persistent state volume: `emdash-data:/var/lib/emdash`
- Config/data env defaults:
  - `XDG_CONFIG_HOME=/var/lib/emdash/config`
  - `XDG_DATA_HOME=/var/lib/emdash/data`

## Environment variables

Server-side:

- `EMDASH_WEB_SERVER_BIND`, default `0.0.0.0:8787`
- `XDG_CONFIG_HOME`, recommended persistent config root in containers
- `XDG_DATA_HOME`, recommended persistent data root in containers
- `EMDASH_DB_FILE`, optional explicit SQLite path if you want to pin the DB file name

Browser build and dev-side:

- `EMDASH_WEB_DEV_SERVER`, optional Vite proxy target for `bun run dev:web`
- `VITE_EMDASH_RPC_BASE_URL`, optional absolute browser RPC origin for non-relative deployments

## Reverse proxy notes

- The included Nginx config preserves WebSocket upgrades on `/ws`
- `/rpc/*` and `/health` are forwarded directly to the Rust process
- `/` falls back to `index.html` so the browser router keeps working under refreshes
- For an internet-facing VPS, put TLS in front of the `web` container or replace it with your preferred reverse proxy

## Caveats

- The current web transport still exposes only the Phase 1 and Phase 2 command subset, mainly app info, settings, PTY control, snapshots, terminal theme, and event streaming
- Multi-user auth/session isolation is not implemented yet, so this compose stack is best treated as a single-user or trusted-network deployment until that lands
- The host used for this fork still cannot complete local `cargo check` because `glib-2.0` development metadata is missing outside Docker, so container builds are the intended validation path here
