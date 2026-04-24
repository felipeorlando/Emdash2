# Blockers

## Active blockers

- **Local Rust/Tauri build**: `cargo check` fails on this host — missing `glib-2.0` pkg-config metadata. The Docker `rust-builder` stage installs the required dev packages, so container builds are the intended validation path.
  - Error: `The system library glib-2.0 required by crate glib-sys was not found`
  - Workaround: use `docker compose build` instead of bare `cargo build`

- **Docker not available on this host**: Docker is not installed in the current dev environment, so `docker compose build` and `docker compose up` have not been validated end-to-end. First deploy to a Docker-capable host will be the real validation.

## Resolved (Phase 4 smoke test, 2026-04-24)

- TypeScript type-check: **pass** (0 errors)
- ESLint: **pass** (0 errors, 650 pre-existing warnings — all `@typescript-eslint/no-explicit-any` from upstream)
- Web bundle build (`bun run build:web`): **pass** (~34s, output in `dist/web/`)

## Watchlist

- Browser sessions still need an authenticated session model for multi-user VPS deployment. Phase 1 uses a simple `scope` string so the transport seam stays additive and easy to rework.
- Only a focused subset of commands is exposed over `/rpc/:name` so far. Extend the bridge only as the browser renderer actually needs each command.
- Some desktop-only commands will likely remain unsupported in headless VPS mode and should return explicit unsupported responses.
- The main `index.js` bundle is 2.4 MB (720 KB gzipped) — acceptable for now but worth code-splitting later.
