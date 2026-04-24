# Web/VPS fork status, Emdash2

Repo: `https://github.com/mweinbach/Emdash2`
Current branch: `web-fork/phase-0-audit`

## Objective

Port Emdash2 toward a browser/VPS deployment while keeping the desktop Tauri app working.

## Phase checklist

- [x] Phase 0, Audit
  - [x] Switch base repo to Emdash2
  - [x] Inventory `#[tauri::command]` handlers in `src-tauri/`
  - [x] Map frontend invoke usage through `platformBridge.ts`
  - [x] Inspect Ghostty terminal stream path
  - [x] Write `AUDIT.md`
- [ ] Phase 1, Axum HTTP + WS server behind web feature flag
- [ ] Phase 2, Browser Vite target + `@tauri-apps/api` invoke shim
- [ ] Phase 3, Dockerfile + docker-compose + deploy docs
- [ ] Phase 4, Smoke test and blocker pass
- [ ] Final integration branch `web-fork/integration`

## Milestones

### 2026-04-24 UTC, Phase 0 audit completed
- Safely pivoted the working repo from `generalaction/emdash` to `mweinbach/Emdash2`
- Created branch `web-fork/phase-0-audit`
- Audited Tauri command surface from `src-tauri/src/main.rs`
- Audited renderer transport layer in `src/renderer/lib/platformBridge.ts`
- Audited PTY and Ghostty stream path in `src-tauri/src/pty.rs` and `src/renderer/terminal/TerminalSessionManager.ts`
- Wrote `AUDIT.md`

## Notes for next phase

- Prefer reusing existing Rust functions and wrapping them with axum routes rather than rewriting command logic.
- Preserve `window.desktopAPI` for renderer compatibility.
- Use WS for PTY and other async events, especially:
  - `pty:started`
  - `pty:data:{id}`
  - `pty:exit:{id}`
  - `browser:view:event`
  - auth / run / preview events
