# Blockers

## Active blockers

None at the end of Phase 1.

## Watchlist

- Browser sessions still need an authenticated session model for multi-user VPS deployment. Phase 1 uses a simple `scope` string so the transport seam stays additive and easy to rework.
- Only a focused subset of commands is exposed over `/rpc/:name` so far. Phase 2 should extend the bridge only as the browser renderer actually needs each command.
- Some desktop-only commands will likely remain unsupported in headless VPS mode and should return explicit unsupported responses instead of pretending to match desktop behavior.
