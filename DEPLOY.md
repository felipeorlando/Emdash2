# Deploy

## Status

Phase 3 is still the deployment-focused phase.

Phase 1 added the server-side runtime seam that Phase 3 will deploy:

- optional Rust feature: `web-server`
- HTTP RPC endpoint shape: `POST /rpc/:name`
- WebSocket event stream: `GET /ws?scope=<session>`
- startup toggle: `EMDASH_WEB_SERVER_BIND=127.0.0.1:8787`

## Planned contents for Phase 3

- web feature flag build instructions
- container image build
- docker-compose example for VPS
- persistent storage notes
- reverse proxy and WebSocket notes
- environment variables

## Interim notes

The current transport seam is intentionally additive. Desktop Tauri behavior stays intact, and the web server starts only when the `web-server` Cargo feature is compiled in and `EMDASH_WEB_SERVER_BIND` is set.

Phase 2 added the browser bundle side of that seam:

- `bun run dev:web` starts the browser-target Vite dev server on port `3000`
- set `EMDASH_WEB_DEV_SERVER=http://127.0.0.1:8787` if the Rust web server is not on the default local bind
- the browser dev server proxies `/rpc`, `/ws`, and `/health` to the Rust server
- `bun run build:web` emits static assets to `dist/web/`
