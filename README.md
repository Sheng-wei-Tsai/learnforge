# LearnForge

> **Live Recruiter Showcase (English)**: [https://learnforge-alpha.vercel.app/?lang=en](https://learnforge-alpha.vercel.app/?lang=en)  
> **45s Computer-in-Use Demo Video**: [`docs/demo/learnforge-demo.mp4`](docs/demo/learnforge-demo.mp4) (also playable inline via **▶ Watch 45s Demo** on the live site)  
> **Engineering Case Study (Problems & How I Solved Them)**: [`docs/ENGINEERING_CASE_STUDY.md`](docs/ENGINEERING_CASE_STUDY.md)

[![LearnForge Computer-in-Use Demo Preview](docs/demo/learnforge-poster.png)](https://learnforge-alpha.vercel.app/?lang=en)

**Native macOS Rust + Tauri v2 personal AI learning agent** — curates high-signal engineering knowledge & local courses into Obsidian Wiki cards with Mermaid diagrams, concrete **real-world production case studies** for System Design / DSA, **FSRS Day 1/3/7/21** spaced repetition, **macOS FSEvents Project Radar**, a built-in **MCP Server**, and a **macOS Resource & Thermal Guard**.

## Key Engineering Highlights

- **Two-Stage Anti-Slop Quality Filter**: Deterministic pre-filter + LLM signal judge (`signal_score >= 65/100`) blocks clickbait and AI hype before it reaches your Wiki.
- **Concrete Real-World Cases for Abstract Concepts**: Every System Design / Data Structures & Algorithms card maps to real production systems (e.g., Stripe, Cloudflare, PostgreSQL, Git) with an English **Interview Pitch**.
- **YouTube Subscriptions Importer (Zero Quota)**: Import your official Google Takeout `subscriptions.csv` — auto-filters out non-tech channels, classifies skill domains, and subscribes via free YouTube Atom RSS feeds.
- **Native macOS Resource & Thermal Guard (`crates/guard`)**: Reads the same macOS kernel metrics as `Stats.app` (`kern.memorystatus_vm_pressure_level`, RAM/Swap, CPU, `pmset`, Ollama RSS). Auto-throttles local models, enforces `keep_alive: "0"`, and never sends private project code to external APIs.
- **Contextual Project Radar + Local MCP Server**: Watches `projects/` via macOS FSEvents with 14-day per-concept cooldowns, and exposes 4 JSON-RPC 2.0 MCP tools (`recall_learned_concepts`, `get_today_learning_brief`, `mark_concept_applied`, `drop_learning_seed`) to Claude Code, Cursor, and Antigravity.

## Architecture & Engineering Case Study

- **[Engineering Case Study — Real Challenges & How I Solved Them](docs/ENGINEERING_CASE_STUDY.md)** (FTS5 camelCase tokenization bug, macOS `ffmpeg` missing `drawtext`, Apple Silicon RAM/privacy guardrails, pnpm 12 CI & Vercel deploy fixes)
- [ADR 001: Hybrid AI Routing & macOS Resource Guard](docs/adr/001-hybrid-ai-and-macos-guard.md)
- [ADR 002: Two-Stage Anti-Slop Filter & Real-World Cases](docs/adr/002-anti-slop-and-real-world-cases.md)
- [ADR 003: Single-File SQLite + Rust Workspace + Tauri v2](docs/adr/003-sqlite-rust-tauri-architecture.md)

## Running Tests & Verification

```bash
# Rust workspace formatting, strict lints (0 warnings), and unit tests (23 tests across 11 crates)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Tauri v2 desktop backend compile check
(cd apps/desktop/src-tauri && cargo check)

# Frontend TypeScript typecheck & production build
pnpm install --frozen-lockfile
pnpm build
```

## Job-search vault integration (Obsidian)

LearnForge can read a private Obsidian job-search vault: one note per application, with frontmatter such as `status: 技術面試`, `next: 2026-12-10` and `skills: [React, PostgreSQL]`.

- **Dashboard funnel:** when `[paths] job_search_dir` contains an `Applications 申請/` folder, the job-hunt summary counts applications from those notes. Unsent applications and suspected scams are skipped. Without that folder it falls back to `funnel.csv`. Only aggregate counts leave the vault.
- **Interview focus:** `cargo run -p learnforge-cli -- career --write` gathers the skills of applications at HR 電話 / 技術面試 / 最終面試, soonest interview first. It matches each skill to learned concept cards and writes `Interview Focus 面試重點.md` into the job-search vault. If that vault sits inside `brain/` (for example `brain/career`), the cards are `[[wikilinks]]`.

The job-search vault itself stays private. Keep it in its own private repository, never in this one.

## Quick Start

### 1. Store Google AI Studio Key in macOS Keychain

```bash
security add-generic-password -a "$USER" -s learnforge-gemini-api-key -w "YOUR_GEMINI_API_KEY" -U
```

### 2. Import Your Own YouTube Subscriptions (Optional, 30 seconds)

Export `subscriptions.csv` from [Google Takeout](https://takeout.google.com/) (YouTube → Subscriptions), then run:

```bash
# Preview which tech/AI channels will be imported
cargo run -p learnforge-cli -- import-youtube ~/Downloads/subscriptions.csv --dry-run

# Save filtered tech/AI RSS feeds into config/sources.toml
cargo run -p learnforge-cli -- import-youtube ~/Downloads/subscriptions.csv
```

### 3. Daily CLI Commands

```bash
# Live macOS telemetry & Resource Guard check (side-by-side with Stats.app)
cargo run -p learnforge-cli -- health

# Run daily digest (Anti-Slop gate + Gemini primary + guarded local Ollama)
cargo run -p learnforge-cli -- digest --limit 3

# Search Wiki by keyword and tag/domain
cargo run -p learnforge-cli -- search "trie" --tag dsa_algorithms

# Check streak, XP, 6 skill trees & upcoming 3/7-day reviews
cargo run -p learnforge-cli -- status

# Grade a review (again | hard | good | easy)
cargo run -p learnforge-cli -- review <slug> good

# Start background Project Radar (macOS FSEvents -> Notification Center)
cargo run -p learnforge-cli -- watch

# Generate an offline 60s narrated visual short (.mp4)
cargo run -p learnforge-cli -- short <slug>
```

### 4. Launch Native macOS App (Tauri v2) or Deploy Interactive Demo to Vercel

```bash
# Native macOS desktop + Menu Bar app
cd apps/desktop
PATH="/opt/homebrew/opt/node/bin:$PATH" pnpm install
PATH="/opt/homebrew/opt/node/bin:$PATH" pnpm tauri dev

# Deploy standalone interactive web demo to Vercel Pro
npx vercel --prod
```

*(Or connect this GitHub repo in the Vercel dashboard and leave **Root Directory** at the repository root. The root `vercel.json` installs the pnpm workspace and builds `apps/desktop`.)*

## Honest Limitations

- Local vector embeddings (`sqlite-vec`) are planned as the next incremental upgrade; current retrieval uses zero-ops SQLite FTS5 with camelCase/snake_case code tokenization.
- YouTube subscriptions import uses official Google Takeout CSV rather than scraping private browser sessions.
- The Vercel deployment showcases the full interactive UI with representative engineering data; native macOS FSEvents, Keychain, and `say` TTS require running the local Tauri/CLI binaries.
