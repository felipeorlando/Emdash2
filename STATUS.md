# Web/VPS fork status, Emdash2

Repo: `https://github.com/mweinbach/Emdash2`
Current branch: `web-fork/phase-1-web-server`

## Objective

Port Emdash2 toward a browser/VPS deployment while keeping the desktop Tauri app working.

## Phase checklist

- [x] Phase 0, Audit
  - [x] Switch base repo to Emdash2
  - [x] Inventory `#[tauri::command]` handlers in `src-tauri/`
  - [x] Map frontend invoke usage through `platformBridge.ts`
  - [x] Inspect Ghostty terminal stream path
  - [x] Write `AUDIT.md`
- [x] Phase 1, Axum HTTP + WS server behind web feature flag
- [x] Phase 2, Browser Vite target + `@tauri-apps/api` invoke shim
- [ ] Phase 3, Dockerfile + docker-compose + deploy docs
- [ ] Phase 4, Smoke test and blocker pass
- [ ] Final integration branch `web-fork/integration`

## Milestones

### 2026-04-24 UTC, Phase 2 browser target completed
- Created branch `web-fork/phase-2-browser-target`
- Added a web runtime path in `src/renderer/lib/platformBridge.ts` that sends supported invoke calls to `POST /rpc/:name` and subscribes to `/ws?scope=web`
- Added browser-focused Vite scripts and output paths in `package.json` and `vite.config.ts`
- Added a Vite dev proxy for `/rpc`, `/ws`, and `/health` so browser development can target the additive Rust web server without changing desktop behavior
- Confirmed `bun run type-check`, `bun run build:renderer`, and `bun run build:web`
- Desktop Rust validation on this host remains blocked by missing `glib-2.0` pkg-config metadata, documented in `BLOCKERS.md`

### 2026-04-24 UTC, Phase 1 web server seam completed
- Created branch `web-fork/phase-1-web-server`
- Added an additive Rust `web-server` feature with Axum HTTP + WebSocket transport in `src-tauri/src/web.rs`
- Added a shared event bridge in `src-tauri/src/event_bridge.rs` so Tauri events can also flow to browser clients without replacing desktop behavior
- Refactored PTY startup into reusable helpers so web RPC can reuse the existing PTY runtime logic
- Added upstream update strategy documentation in `docs/web-fork-upstream-sync.md`
- Added `upstream` git remote alias pointing at `https://github.com/mweinbach/Emdash2.git`

### 2026-04-24 UTC, Phase 0 audit completed
- Safely pivoted the working repo from `generalaction/emdash` to `mweinbach/Emdash2`
- Created branch `web-fork/phase-0-audit`
- Audited Tauri command surface from `src-tauri/src/main.rs`
- Audited renderer transport layer in `src/renderer/lib/platformBridge.ts`
- Audited PTY and Ghostty stream path in `src-tauri/src/pty.rs` and `src/renderer/terminal/TerminalSessionManager.ts`
- Wrote `AUDIT.md`

## Notes for next phase

- Phase 1 deliberately exposes a small replayable web seam first: app info, settings, PTY RPC, snapshots, terminal theme, and WS event fanout.
- Preserve `window.desktopAPI` for renderer compatibility, and have the browser path call the new `/rpc/:name` + `/ws` transport centrally from `platformBridge.ts`.
- Reuse the shared event bridge instead of adding browser-only event plumbing in scattered files.
- Keep desktop-only behavior additive, with explicit no-op or unsupported responses where browser parity would be misleading.
