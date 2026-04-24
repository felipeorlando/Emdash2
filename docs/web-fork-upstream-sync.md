# Web fork upstream sync strategy

This fork is being kept intentionally replayable.

## Goals

- Keep upstream `main` as clean as possible.
- Keep web/VPS work in narrow, reviewable phases.
- Prefer additive seams over rewrites so future upstream changes can merge cleanly.
- Make it obvious which commits are fork-only.

## Remotes

Current recommended remote layout:

```bash
git remote -v
origin   https://github.com/mweinbach/Emdash2.git
upstream https://github.com/mweinbach/Emdash2.git
```

Today `origin` still points at the original project because no separate publishing fork was requested.
The extra `upstream` alias is present now so the update flow does not need to change later.

If a personal fork is added later, switch to this layout:

```bash
git remote set-url origin git@github.com:<your-user>/Emdash2.git
git remote set-url upstream https://github.com/mweinbach/Emdash2.git
```

## Branch strategy

- `main`: local mirror of upstream default branch
- `web-fork/phase-0-audit`: audit-only foundation
- `web-fork/phase-1-web-server`: additive Rust web transport seam
- `web-fork/phase-2-browser-target`: browser renderer transport work
- `web-fork/phase-3-vps-deploy`: container and VPS deployment work
- `web-fork/phase-4-smoke-test`: final smoke tests and blocker pass
- `web-fork/integration`: local branch that merges the completed phase branches

Rules:

- Do phase work on `web-fork/<phase-name>` branches only.
- Keep each phase rebased onto current upstream `main` before merging into `web-fork/integration`.
- Avoid mixing deploy, frontend, and Rust transport rewrites in one branch.

## Update flow

### Fast path when upstream changed and the fork is still local

```bash
git checkout main
git fetch upstream
git reset --hard upstream/main

# Rebase each replayable phase branch
git checkout web-fork/phase-1-web-server
git rebase main

git checkout web-fork/phase-2-browser-target
git rebase main

git checkout web-fork/phase-3-vps-deploy
git rebase main

git checkout web-fork/phase-4-smoke-test
git rebase main
```

Then rebuild the integration branch:

```bash
git checkout web-fork/integration
git reset --hard main
git merge --no-ff web-fork/phase-1-web-server
# add later phases as they become green
```

### If a phase rebase conflicts

1. Rebase only the affected phase branch onto `main`.
2. Resolve conflicts while preserving the additive seam instead of rewriting upstream files broadly.
3. Re-run the smallest relevant test/build set.
4. Rebuild `web-fork/integration` from a clean `main` again.

## Design rules for future phases

- Keep browser transport in dedicated files instead of scattering `fetch` / `WebSocket` logic everywhere.
- Reuse existing Rust command logic from the Tauri app where possible.
- Route async events through a shared bridge so Tauri and web stay aligned.
- Prefer feature flags and environment-based startup toggles over replacing desktop behavior.
- Document desktop-only behavior instead of forcing fake web parity when parity would be misleading.
