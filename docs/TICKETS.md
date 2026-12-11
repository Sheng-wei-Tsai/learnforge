# LearnForge — Central Ticket Board (Neon on `main` → Grok Build child worktrees)

> **Antigravity (Neon) on `main`** owns this file: breaks work into scoped tickets, dispatches to **Grok Build (`cursor`)** in a child worktree (`--parent-worktree`), then verifies, merges to `main`, and removes the child worktree immediately.  
> Playbook: `~/workspace/github.com/Sheng-wei-Tsai/projects/au-job-search/automation/scratch-to-shipped-playbook.md`  
> Dispatch template: `docs/ai/DISPATCH.template.md`  
> Branch: `orca/<slug>` (desk) · `t3/<slug>` (shift)

## How main opens work
1. Add / update a ticket below (goal, scope, verify, owner).
2. Copy `docs/ai/DISPATCH.template.md` → `docs/ai/DISPATCH-<n>-<slug>.md` and fill it.
3. Dispatch one child worktree under `main` to Grok Build (`--agent cursor`). Never two owners on one ticket.
4. When Grok Build finishes, Neon runs verification (`cargo fmt/clippy/test`, `pnpm build`, live QA), merges to `main`, and removes the child worktree.

---

### Ticket #1 — Anti-Slop Motivation Loop (Flame / Freeze / Builder XP / UI)
- **Status**: `done` (merged from `orca/anti-slop-motivation`)
- **Owner**: Cursor / Claude → **Reviewer**: Antigravity (browser QA)
- **Spec**: `docs/SPEC-ANTI-SLOP-MOTIVATION.md`
- **Scope**: `crates/game`, `crates/ai/src/slop.rs`, `apps/desktop` UI (Signal badge, Slop Shield drawer, 5-Min Sprint)
- **Forbidden**: private `job_search_dir` in `config/learnforge.toml` / `crates/core/src/config.rs`
- **Done when**:
  - [x] `cargo test --workspace` (28 passed / 0 failed)
  - [x] Node 22 `pnpm build` in `apps/desktop`
  - [x] Antigravity live browser QA (0 console errors) + Henry accept

### Ticket #2 — Wire streak/freeze/builder XP into storage + CLI status
- **Status**: `done` (merged via PR #3 `1f4c8ab` — built by Claude Duet cloud Opus 5.5, verified on macOS by Neon)
- **Owner**: Claude Duet → **Reviewer / Merge**: Antigravity (Neon on `main`)
- **Dispatch**: `docs/ai/DISPATCH-2-storage-motivation.md`
- **Scope**: `crates/game` (u8 overflow fix), `crates/storage` (`learning_streak`, `flame_log`, `repo_applies`, `slop_log(blocked_at)`), `apps/cli` (`status` + `apply`), `apps/desktop` Tauri + UI persistence
- **Done when**:
  - [x] `cargo fmt` + `cargo clippy --workspace --all-targets -- -D warnings`
  - [x] `cargo test --workspace` (45 passed / 0 failed, 11 new storage + 1 overflow test)
  - [x] macOS `cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml` + `pnpm build`

### Ticket #3 — Tactile Dopamine & Micro-Interactions Polish (`emil-design-eng`)
- **Status**: `done` (implemented directly by Neon on `main`)
- **Owner**: Antigravity (Neon)
- **Scope**: `apps/desktop/src/lib/dopamine.ts`, `apps/desktop/src/App.tsx`, `apps/desktop/src/styles.css` — `@number-flow/react` rolling HUD counters, `canvas-confetti` flame ignition / builder / milestone bursts, zero-dependency Web Audio foley synth + mute toggle, Emil Kowalski tactile `:active` press (`scale(0.97)`), floating `+XP` WAAPI popups, live Combo multiplier pill, iOS `--ease-drawer` + `@starting-style`, `sonner` stackable toasts, `prefers-reduced-motion` compliance
- **Done when**:
  - [x] Node 22 `pnpm --dir apps/desktop build` (0 TS/Vite errors)
  - [x] `cargo fmt` + `cargo test --workspace` (45 passed / 0 failed)
  - [x] macOS Tauri `LearnForge.app` rebuilt, installed to `/Applications/LearnForge.app`, and relaunched

---

## Active worktrees / Orca workers (same repo)
| Workspace | Branch | Notes |
|---|---|---|
| `projects/learnforge` (primary root) | `main` | Central coordinator — Antigravity (Neon), matches `health-tracking` layout (Ticket #1 & brand icons merged) |
