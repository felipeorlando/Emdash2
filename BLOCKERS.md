# Blockers

## Active blockers

- Local Tauri build validation is currently blocked on this host because `cargo check` fails before app compilation with missing system package metadata for `glib-2.0` via `pkg-config`.
  - Observed on 2026-04-24 UTC in `src-tauri/` for both `cargo check` and `cargo check --features web-server`.
  - Error summary: `The system library glib-2.0 required by crate glib-sys was not found`.
  - Impact: I could verify repo cleanliness, branch/commit hygiene, and the additive feature-flag seam, but I could not fully confirm the desktop Tauri build on this machine until the host has the required GTK/GLib development packages or equivalent `PKG_CONFIG_PATH`.

## Watchlist

- Browser sessions still need an authenticated session model for multi-user VPS deployment. Phase 1 uses a simple `scope` string so the transport seam stays additive and easy to rework.
- Only a focused subset of commands is exposed over `/rpc/:name` so far. Phase 2 should extend the bridge only as the browser renderer actually needs each command.
- Some desktop-only commands will likely remain unsupported in headless VPS mode and should return explicit unsupported responses instead of pretending to match desktop behavior.
