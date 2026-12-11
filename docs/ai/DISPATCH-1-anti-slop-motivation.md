# Dispatch Brief — Ticket #1 — Anti-Slop Motivation Loop

- **Repo**: learnforge
- **Branch**: `orca/anti-slop-motivation`
- **Owner agent**: Cursor / Claude
- **Reviewer**: Antigravity (browser QA)
- **Central board**: `docs/TICKETS.md`
- **Specs**: `docs/SPEC-ANTI-SLOP-MOTIVATION.md`, `AGENTS.md`

## Goal
Ship Daily Learning Flame + Streak Freeze + Builder XP (+40) in `crates/game`, plus Signal Score badge, Slop Shield quarantine drawer, and 5-Min Shift-Break Sprint card in the desktop UI — zero hype, exact `slop.rs` rejection reasons visible.

## Scope (allowed files)
- `crates/game/src/lib.rs`
- `crates/ai/src/slop.rs` / related anti-slop seeds
- `apps/desktop/src/**`
- `docs/SPEC-ANTI-SLOP-MOTIVATION.md`, `docs/TICKETS.md`, `docs/ai/**`

## Forbidden
- Do not modify private `job_search_dir` in `config/learnforge.toml` or `crates/core/src/config.rs`
- Do not merge / push to `main` / deploy

## Acceptance criteria
- [x] `cargo test --workspace` — 28 passed / 0 failed
- [x] Node 22 `pnpm build` in `apps/desktop`
- [x] Antigravity live browser QA: flame pill, Slop Shield drawer reasons, Signal badge, 5-Min Sprint, 0 console errors
- [x] Henry accept

## Handoff back to main
Leave work on `orca/anti-slop-motivation`. Update `docs/TICKETS.md` status after Antigravity QA.
