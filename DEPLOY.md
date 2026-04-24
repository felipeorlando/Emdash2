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
