# LearnForge — Engineering Case Study & Real Challenges Solved

> **Live Showcase**: [learnforge-alpha.vercel.app/?lang=en](https://learnforge-alpha.vercel.app/?lang=en)  
> **45s Walkthrough Video**: [`docs/demo/learnforge-demo.mp4`](./demo/learnforge-demo.mp4)  
> **Stack**: Rust Workspace (11 crates) · Tauri v2 · SQLite FTS5 · JSON-RPC 2.0 MCP Server · React 19 + TypeScript + Vite · GitHub Actions CI · Vercel

---

## 1. What Problem Does LearnForge Solve?

Developers trying to stay current in the AI era face three concrete pain points:

1. **Information overload & AI slop**: YouTube feeds mix genuinely deep 1–3.5 hour engineering lectures (e.g., Andrej Karpathy, IBM Technology, Jon Gjengset) with clickbait hype ("RIP Coders!"), making it hard to separate signal from noise or find time to watch full lectures.
2. **Passive consumption with zero retention**: Watching a 2-hour video without active recall leads to forgetting almost everything within 48 hours and never connecting concepts back to active codebases.
3. **Local AI instability & privacy leakage**: Running local LLMs blindly on a laptop causes RAM swap thrashing and thermal throttling, while sending private notes/code directly to cloud APIs creates privacy risks.

**LearnForge's Solution**: An Agent-Native, local-first macOS Rust + React engineering cockpit that:
- Distills long technical videos and notes through a **Two-Stage Anti-Slop Filter** into 3-minute **Channel Worlds** (Key Takeaways, Mermaid diagrams, and playable Boss Quizzes),
- Schedules active recall via **FSRS (Day 3 / 7 / 21)**,
- Exposes learned concepts back into coding agents (Claude Code, Cursor, Antigravity) over a local **JSON-RPC 2.0 MCP Server** and macOS **FSEvents Project Radar**,
- Protects Apple Silicon hardware with a **macOS Resource & Thermal Guard**, and
- Exports a privacy-sanitized static snapshot to an installable bilingual (`EN / 繁中`) **Vercel PWA**.

### Explicit Non-Goals (Anti-Overengineering)
- No cloud database, paid SaaS auth, or multi-tenant billing — single-user local SQLite + static Vercel snapshot keeps hosting cost at $0 and data ownership 100% local.
- No speculative agent swarms — deterministic Rust pipelines run before any LLM call.

---

## 2. System Architecture & Key Trade-Offs

```mermaid
flowchart LR
  YT[YouTube / GitHub / Local Courses] --> Ingest[crates/ingest: yt-dlp + VTT + RSS]
  Ingest --> Slop[Stage 1: Deterministic Anti-Slop Filter < 1ms]
  Slop -->|Rejected| SlopLog[(SQLite slop_log)]
  Slop -->|Passed| Guard[crates/guard: macOS CPU / RAM / Thermal Gate]
  Guard -->|Public / Throttled| Cloud[Gemini API]
  Guard -->|Private & Healthy| Local[Local Ollama]
  Cloud --> Store[(SQLite + FTS5 + FSRS)]
  Local --> Store
  Store --> MCP[crates/mcp: JSON-RPC 2.0 stdio Server]
  Store --> Radar[crates/radar: macOS FSEvents File Watcher]
  Store --> UI[Tauri v2 Desktop + Bilingual Vercel PWA]
```

### Key Architectural Trade-Offs (ADRs in `docs/adr/`)
- **Why Rust + TypeScript (Polyglot) instead of all-TypeScript?**  
  System telemetry (`sysctl`, `vm_stat`, `pmset`), FSEvents file watching, SQLite FTS5 indexing, and stdio MCP serving belong in a tiny zero-GC compiled binary (`~6 MB` release build, instant CLI startup), while React 19 + Mermaid excels at interactive UI. The boundary stays thin via typed JSON snapshots and Tauri IPC.
- **Why Static Snapshot Export for Web/iPhone instead of a Hosted Backend?**  
  Personal learning databases and job-search metrics contain private file paths and notes. Exporting a strictly sanitized `snapshot.json` via `learnforge export-web` guarantees zero secret/PII leakage while giving instant edge-cached iPhone PWA access.

---

## 3. Real Engineering Challenges Encountered & How I Solved Them

Every issue below occurred during real development and deployment, with regression tests or config hardening added so it stays fixed.

### Challenge 1: Project Radar FTS5 Missed `camelCase` & `snake_case` Code Identifiers
- **Symptom**: When `crates/radar` watched source files like `publishOutboxWebhook.ts` or `webhook_outbox.rs`, SQLite FTS5 failed to match the learned concept `"outbox"` because tokenization only split on whitespace and punctuation.
- **Root Cause**: Identifiers using underscores (`_`) or camelCase boundaries remained single compound tokens (`webhook_outbox`), so BM25 full-text queries missed exact keyword hits.
- **Fix**: Implemented an explicit `split_camel_case` + delimiter (`_`, `-`) tokenizer in `crates/radar/src/lib.rs` before building FTS5 queries, plus a 24-hour hint cooldown to prevent notification spam.
- **Verification**: Added unit test `matches_project_file_to_learned_concept_with_cooldown` verifying both camelCase/snake_case matching and cooldown suppression.

### Challenge 2: Homebrew `ffmpeg` on macOS Lacked `drawtext` / `subtitles` Filters
- **Symptom**: Generating offline 60-second review videos (`learnforge short <slug>`) failed at runtime because default Homebrew `ffmpeg` builds omit `libfreetype`/`drawtext`.
- **Root Cause**: Assuming `ffmpeg` filter availability across macOS setups creates brittle media pipelines.
- **Fix**: Replaced `drawtext` in `crates/media/src/lib.rs` with deterministic SVG visual card generation, rasterized via macOS built-in `/usr/bin/qlmanage`, and muxed with macOS `/usr/bin/say` TTS audio using only core `ffmpeg` codecs.
- **Verification**: Added `builds_valid_slide_svg` and `builds_youtube_deep_link_without_downloading` unit tests; verified end-to-end MP4 output on macOS.

### Challenge 3: Preventing Local LLM Crashes & Private Data Exfiltration on Apple Silicon
- **Symptom**: Running Ollama concurrently with IDEs and Docker can trigger swap thrashing, while naive "fallback to cloud on overload" would leak private local notes to external APIs.
- **Root Cause**: Resource throttling and privacy boundaries must be modeled as separate orthogonal policies.
- **Fix**: Built `crates/guard/src/lib.rs` to inspect live macOS CPU, RAM, swap, memory pressure, thermal state, and battery before inference. Public tasks gracefully `FallbackCloud` to Gemini when overloaded; private tasks **never** fall back to cloud and strictly `Defer` until hardware recovers.
- **Verification**: Covered by 4 unit tests in `crates/guard` (`allows_local_when_system_healthy`, `falls_back_to_cloud_for_public_task_when_ram_high`, `never_sends_private_task_to_cloud_when_overloaded`, `parses_pmset_outputs`).

### Challenge 4: Blocking AI-Slop Without Burning LLM Tokens or Creating a Black Box
- **Symptom**: Running an LLM prompt on every video from large YouTube subscription lists wastes tokens on obvious clickbait ("RIP CODERS", "Secret Prompt") and gives users no visibility into why items disappeared.
- **Root Cause**: Relying solely on LLM judgment is slow, costly, and opaque.
- **Fix**: Implemented a **Two-Stage Anti-Slop Engine**: Stage 1 (`crates/ai/src/slop.rs`) runs sub-millisecond deterministic scoring (penalizing hype patterns, ALL-CAPS spam, and thin descriptions while boosting concrete engineering depth), and Stage 2 applies an LLM Signal Judge (`>= 70/100`). Rejected items are persisted to SQLite `slop_log` and surfaced transparently in the UI's Blocked Log.
- **Verification**: Added unit tests (`rejects_ai_slop_clickbait`, `passes_high_signal_system_design_and_dsa`, `boosts_long_form_karpathy_lecture_and_blocks_ai_wrapper_slop`).

### Challenge 5: CI & Deployment Failures (`pnpm 12` Build Scripts + Vercel Root Monorepo)
- **Symptom**:
  1. GitHub Actions failed with `ERR_PNPM_IGNORED_BUILDS` blocking `esbuild` under pnpm 12.
  2. Initial Vercel CLI deploys hung hashing multi-gigabyte Rust build artifacts inside `apps/desktop/src-tauri/target/`.
  3. Git-triggered Vercel deploys failed when `pnpm-lock.yaml` lived inside `apps/desktop/` instead of repo root.
- **Fix**:
  - Configured explicit `allowBuilds: { esbuild: true }` in root `pnpm-workspace.yaml` and pinned pnpm 12 in `.github/workflows/ci.yml`.
  - Moved `package.json`, `pnpm-lock.yaml`, and `vercel.json` to the repo root and excluded `src-tauri/` via `.vercelignore`.
- **Outcome**: Production builds now complete cleanly in **~18 seconds** on every push to `main`, with 100% green GitHub Actions CI.

### Challenge 6: Separating Personal Job-Hunt Telemetry From Public Recruiter Presentation
- **Symptom**: Showing personal `"Weekly Apps: 0/10"` metrics and unfinished `30%` experimental repos on the default landing screen diluted first-impression clarity for hiring managers.
- **Fix**: Added a **`Recruiter Showcase` vs `My Cockpit`** mode toggle (auto-enabled on `?lang=en` / `?mode=showcase`) that hides private funnel metrics and WIP repos while highlighting verified showcase projects, 45-second demos, and engineering case studies.

---

## 4. Verification & Reproducibility

Run the full local verification suite from the repository root:

```bash
# 1. Rust formatting, strict lints (zero warnings), and unit tests (23 tests across 11 crates)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# 2. Tauri v2 desktop backend compile check
(cd apps/desktop/src-tauri && cargo check)

# 3. Frontend TypeScript typecheck & Vite production bundle
pnpm install --frozen-lockfile
pnpm build
```
