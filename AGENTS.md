# LearnForge — Project AI Agent Instructions

Inherits workspace standards from `/Users/tsaishengwei/workspace/AGENTS.md`.

## Project Overview

LearnForge is a native macOS Rust learning agent (Phase 1 CLI + Daemon Core; Phase 2 Tauri v2 Menu Bar UI; Phase 3 FSEvents Project Radar + MCP Server; Phase 4 Short Video Explainer Pipeline).

It collects daily high-signal AI/tech content (YouTube, GitHub, arXiv) alongside local courses (`~/workspace/github.com/Sheng-wei-Tsai/courses/`) and `~/workspace/brain/raw/`, synthesizes Obsidian Wiki cards with Mermaid diagrams and highlight clips into `~/workspace/brain/`, schedules Day 1/3/7/21 FSRS reviews, and protects macOS responsiveness via a native Resource & Thermal Guard (`crates/guard`).

## Tech Stack

- **Core**: Rust (`cargo` workspace, edition 2024)
- **Database**: SQLite (`rusqlite` bundled + FTS5)
- **AI Routing**: Google AI Studio (Gemini API, primary for deep public synthesis) + local Ollama (simple/private tasks with `keep_alive: "0"` + Resource Guard throttling)
- **Media**: `yt-dlp` + `ffmpeg`
- **Desktop UI (Phase 2)**: Tauri v2 + pnpm + Node `22.12.0` (see `.nvmrc`; default macOS shell may resolve Node 16 — switch to Node 22 before frontend work)

## Commands

```bash
# Build & test all crates
cargo test

# Run CLI health telemetry (aligns with Stats.app macOS metrics)
cargo run -p learnforge-cli -- health

# Preview daily digest without external writes
cargo run -p learnforge-cli -- digest --dry-run

# Run full daily digest
cargo run -p learnforge-cli -- digest --limit 3

# Search learned concepts
cargo run -p learnforge-cli -- search "system design"

# Show progress & upcoming 3/7-day reviews
cargo run -p learnforge-cli -- status
```

## Architecture

- `crates/core`: Configuration, domain models, skill domains, slug utilities.
- `crates/guard`: macOS native resource & thermal monitor (`sysinfo`, `memory_pressure`, `pmset`, Ollama process RSS/CPU) and pre-flight throttle policy.
- `crates/storage`: SQLite schema, FTS5 search, FSRS review scheduling, telemetry persistence.
- `crates/ai`: Pluggable `LlmProvider` router (Gemini AI Studio primary + guarded Ollama local + DryRun).
- `crates/ingest`: YouTube RSS / `yt-dlp` feeds, GitHub repo READMEs, local `courses/` and `brain/raw/` scanner.
- `crates/media`: `yt-dlp` + `ffmpeg` 60–90s highlight clipping with graceful timestamp fallback.
- `crates/wiki`: Obsidian Markdown + Mermaid generator writing to `~/workspace/brain/topics/` and `daily/`.
- `apps/cli`: `learnforge` CLI entry point.

## Conventions & Security

- Never hardcode or commit API keys. Read `GEMINI_API_KEY` from environment or macOS Keychain (`security find-generic-password -s learnforge-gemini-api-key -w`).
- Private project code/diffs must NEVER be sent to external cloud APIs; route private context strictly through local Ollama under `crates/guard`.
- Always pass `keep_alive: "0"` on batch Ollama calls so memory returns to macOS immediately.
- Run `cargo test` before declaring any change complete.

## Multi-agent orchestration (central main → child subagents)

**Antigravity (Neon) on `main`** is the central coordinator (same pattern as `health-tracking`): owns `docs/TICKETS.md`, writes one `docs/ai/DISPATCH-*.md` per ticket, dispatches scoped implementation to **Grok Build (`cursor`)** in a child worktree underneath `main`, and runs final verification/acceptance + merge + immediate child worktree cleanup.

| Role | Agent | Starts via | Best for |
|---|---|---|---|
| Plan / dispatch / verify / merge | Antigravity (Neon, `main`) | `docs/TICKETS.md` + `orca worktree create --parent-worktree` | specs, tickets, QA, merge & cleanup |
| Implement | Grok Build (`cursor`, child worktree) | `ready-for-agent` + `DISPATCH-*.md` | Rust / desktop UI feature slices |
| Review / QA | Neon (different model from builder) | `cargo fmt/clippy/test`, `pnpm build`, live browser QA | bugs, visual/E2E verification |

Dispatch command from `main`:
```bash
orca worktree create \
  --repo path:/Users/tsaishengwei/workspace/github.com/Sheng-wei-Tsai/projects/learnforge \
  --name <ticket-slug> \
  --parent-worktree path:/Users/tsaishengwei/workspace/github.com/Sheng-wei-Tsai/projects/learnforge \
  --agent cursor \
  --prompt "Follow docs/ai/DISPATCH-<n>-<slug>.md strictly."
```

Rules:
- **Keep `main` as the single primary worktree** (`/Users/tsaishengwei/workspace/github.com/Sheng-wei-Tsai/projects/learnforge` checked out on `main`). Never create a second `main` worktree; always spawn feature work as child worktrees and archive/remove them immediately after merge.
- **One ticket, one owner, one child worktree.** Branches: `orca/<slug>` (desk) or `t3/<slug>` (shift).
- Never edit outside the ticket scope. Builder never reviews or merges their own work to `main`.
- At most 2 parallel child worktrees with non-overlapping files. Unattended runs never push to `main`, deploy, or spend money.
- Do not change private `job_search_dir` paths unless Henry explicitly asks.
- Playbook: `~/workspace/github.com/Sheng-wei-Tsai/projects/au-job-search/automation/scratch-to-shipped-playbook.md`
- Board: `docs/TICKETS.md` · Template: `docs/ai/DISPATCH.template.md`

### Verify before done
```bash
cargo test --workspace
# if apps/desktop touched — Node 22:
pnpm --dir apps/desktop build
```
