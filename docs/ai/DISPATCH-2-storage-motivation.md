# Dispatch Brief — Ticket #2 — Persist Flame / Freezes / Builder XP / Slop Shield count

- **Repo**: learnforge
- **Base**: `main` @ `f70f984` (2026-12-11)
- **Branch**: `orca/storage-motivation` (desk)
- **Owner agent**: Grok Build (`cursor`, child worktree under `main`)
- **Reviewer / merge**: Antigravity (Neon on `main`)
- **Central board**: `docs/TICKETS.md` (Ticket #2)
- **Specs**: `docs/SPEC-ANTI-SLOP-MOTIVATION.md` §2, `AGENTS.md`, `docs/ai/DISPATCH-1-anti-slop-motivation.md` (Ticket #1 shipped the pure logic this ticket persists)

## Goal

Ticket #1 shipped the Daily Learning Flame, streak freezes and Builder XP as **pure functions** in `crates/game`, and the desktop UI fakes them in React state (`lightFlameLocal`, `handleApplyToRepo`), so every refresh forgets them. This ticket persists all four numbers in SQLite and surfaces them in `learnforge status` and the Tauri `get_dashboard_state` payload:

1. **Daily Learning Flame**: lit once per local calendar day by one concrete action (FSRS review, Frontier quiz, Applied to Repo).
2. **Streak freezes**: +1 per 7-day milestone, max 2, spent one per missed day.
3. **Builder XP**: +40 per "Applied to Repo" check-off.
4. **Slop Shield daily count**: number of items blocked today.

## What exists today (read before coding)

| Where | Fact you must build on |
|---|---|
| `crates/game/src/lib.rs` | `LearningStreak`, `FlameAction`, `light_daily_flame`, `resolve_streak_gap`, `grant_freeze_for_milestone`, `BUILDER_APPLY_XP = 40`, `MAX_STREAK_FREEZES = 2`. All pure, all tested. **Reuse them; do not re-implement streak rules in storage.** |
| `crates/game/src/lib.rs:178` | `let missed = (gap - 1) as u8;` wraps for gaps ≥ 257 days (a 258-day absence becomes "1 missed day" and is covered by a freeze). Fixed in Part A. |
| `crates/storage/src/lib.rs:148` `migrate()` | The only migration mechanism: one `execute_batch` of `CREATE TABLE IF NOT EXISTS …`, then best-effort `ALTER TABLE … ADD COLUMN` with ignored errors. There is no `user_version` / migrations table. **Follow this pattern.** |
| `crates/storage/src/lib.rs` | Errors are `anyhow::Result`. Timestamps are stored as `DateTime<Utc>::to_rfc3339()` TEXT (`…+00:00`, variable fractional digits). Dates are `YYYY-MM-DD` TEXT. IDs are `Uuid::new_v4()` TEXT. |
| `crates/storage/src/lib.rs:722` `award_xp` | Adds to `daily_quests` (UTC day) and `domain_xp`. Also maintains a **legacy** `daily_quests.streak_count` that increments on *any* XP (hint ratings, course logs). |
| `crates/storage/src/lib.rs:1007` `status_summary` | `current_streak` currently comes from the legacy `daily_quests.streak_count`. |
| `crates/storage/src/lib.rs:1063` `record_slop_block` | Writes `slop_log` with `blocked_at = Utc::now().to_rfc3339()`. Only caller: `apps/cli/src/main.rs:562` (digest, non-dry-run). |
| `apps/desktop/src/types.ts` | `StatusSummary` **already** declares optional `streak_freezes` and `flame_lit_today`. The flame pill renders `status.current_streak` as the flame day count. |
| `apps/desktop/src/App.tsx:259` | `slopBlockedToday = activeSlopLog.length` counts the last 20 blocks of any day, not today. |
| `apps/desktop/src-tauri` | Excluded from the Cargo workspace (own `Cargo.lock`); CI does not build it. |

## Decisions (locked for this ticket)

1. **Source of truth for the flame** is a new singleton table `learning_streak`. `StatusSummary.current_streak` now reports the **flame streak** (the UI already labels it 🔥). The legacy `daily_quests.streak_count` keeps being written by `award_xp` but is no longer surfaced. Do not change `award_xp`.
2. **"Today" = the machine's local calendar day** (`chrono::Local`, Brisbane UTC+10 for Henry) for the flame and the slop count. A UTC day would roll over at 10:00 Brisbane and split one shift into two days. Legacy fields (`today_stages_completed`, `total_xp`, due counts) keep their existing UTC queries unchanged.
3. **Status reads are read-only previews.** `status_summary` applies `resolve_streak_gap` for today (charging missed days to freezes or showing 0) without writing. Only a light writes.
4. **What lights the flame** (spec §2.1): `Store::submit_review` → `FsrsRecall`; Tauri `complete_quiz` → `FrontierQuiz`; a *first* repo apply → `AppliedToRepo`. `award_xp` itself never lights the flame (hint ratings and course logs are not flame actions).
5. **Builder XP** is one row per concept in `repo_applies` (`UNIQUE(concept_id)`), matching the UI's one button per concept. A first check-off inserts the row, calls `award_xp(40, domain, false)` (so `total_xp` and the domain's skill XP move, as the UI already assumes), and lights the flame. A repeat awards 0 XP and lights nothing.
6. **Slop Shield count is derived**, not a counter: `COUNT(*)` over `slop_log` for the local day, with a new index on `blocked_at`. A second counter would drift from the drawer's rows.
7. **Upgrade path**: on first migrate of an existing DB, `learning_streak` is seeded from the latest `daily_quests` row (`streak_count`, `date`, freezes 0), so Henry's visible streak doesn't drop to 0 on upgrade. Fresh DBs start at 0. The seed runs once (`INSERT OR IGNORE` on `id = 1`).
8. **Clock moved backwards** (last lit day > today): lighting is a no-op and never rewrites history.
9. **No new dependencies.** Everything needed (`chrono` with default `clock`, `rusqlite::OptionalExtension`) is already in the workspace.

## Scope (allowed files)

| File | Change |
|---|---|
| `crates/game/src/lib.rs` | Part A only: the one-line saturating cast + 1 test. Nothing else. |
| `crates/storage/src/lib.rs` | Parts B and C, plus the storage tests. |
| `apps/cli/src/main.rs` | Part D: `status`, `review`, new `apply` subcommand, one digest summary line. |
| `apps/desktop/src-tauri/src/main.rs` | Part E: `complete_quiz` lights the flame; new `apply_to_repo` command; register it. `get_dashboard_state` needs **no code change** (the new fields ride on `StatusSummary`). |
| `apps/desktop/src/types.ts` | Part F: 3 optional fields on `StatusSummary`. |
| `apps/desktop/src/App.tsx` | Part F: exactly the 4 edits listed. |
| `docs/TICKETS.md` | Ticket #2 status line + Done-when checkboxes only, at handoff. |

## Forbidden

- **`job_search_dir` and everything that reads it**: do not touch `config/learnforge.toml`, `crates/core/src/config.rs` (`PathsConfig.job_search_dir`, `default_job_search_dir`), `crates/portfolio/**` (`job_hunt.rs` reads the vault), the line `let job_hunt = load_job_hunt_summary(&cfg.paths.job_search_dir, 10);` in `apps/desktop/src-tauri/src/main.rs:83` and its CLI counterparts in `cmd_career` / `cmd_export_web` / `cmd_notify`. Never read or write the private vault paths (`/Users/tsaishengwei/job-search`, `/Users/tsaishengwei/workspace/brain/career`) during development or tests.
- `crates/mcp/**` (its `mark_concept_applied` tool overlaps Builder XP; see Open question 4), `crates/ai/**`, `crates/core/**`, `crates/guard/**`, `crates/radar/**`.
- `apps/desktop/public/snapshot.json`, `docs/demo/**`: do **not** run `learnforge export-web`; it would commit Henry's live data.
- `apps/desktop/src-tauri/gen/**`, `capabilities/**`, `tauri.conf.json`, any `Cargo.toml` / `Cargo.lock` / `package.json` / `pnpm-lock.yaml` (no new deps).
- Do not modify `award_xp`, `daily_quests`, or any existing table's columns. Do not drop or rename anything.
- Do not merge or push to `main`, deploy, or spend money.

## Part A — `crates/game/src/lib.rs` (bug fix, 1 line)

```rust
// was: let missed = (gap - 1) as u8;
// `as u8` would wrap for gaps >= 257 days and could "cover" a long absence
// with zero freezes; saturate instead.
let missed = u8::try_from(gap - 1).unwrap_or(u8::MAX);
```

Add test `long_absence_never_wraps_into_a_covered_gap` (Appendix T1). It fails on `main` and passes after the fix.

## Part B — SQLite migration DDL (`crates/storage/src/lib.rs`, inside `migrate()`)

Append these statements to the existing `execute_batch` string, after the `project_hints` table and before `telemetry_runs`:

```sql
CREATE TABLE IF NOT EXISTS learning_streak (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    current_streak INTEGER NOT NULL DEFAULT 0 CHECK (current_streak >= 0),
    freezes_available INTEGER NOT NULL DEFAULT 0
        CHECK (freezes_available BETWEEN 0 AND 2),
    last_active_date TEXT,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS flame_log (
    date TEXT PRIMARY KEY,
    action TEXT NOT NULL
        CHECK (action IN ('fsrs_recall', 'frontier_quiz', 'applied_to_repo')),
    streak_after INTEGER NOT NULL,
    freezes_after INTEGER NOT NULL,
    lit_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS repo_applies (
    id TEXT PRIMARY KEY,
    concept_id TEXT NOT NULL UNIQUE REFERENCES concepts(id) ON DELETE CASCADE,
    project_name TEXT,
    xp_awarded INTEGER NOT NULL,
    applied_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_slop_log_blocked_at ON slop_log(blocked_at);
```

Notes:
- `flame_lit_today` is **not** stored; it's derived (`last_active_date == today`).
- `flame_log` is an audit row per lit day; the first action of the day wins (`INSERT OR IGNORE`).
- `freezes_available BETWEEN 0 AND 2` mirrors `MAX_STREAK_FREEZES`. If that constant ever changes, this CHECK must change with it.
- Existing DBs pick these up on the next `Store::open` (all `IF NOT EXISTS`).

Then, at the end of `migrate()` (after the existing `ALTER TABLE` lines, before `Ok(())`), call a new private `self.seed_learning_streak()?;`:

```rust
    /// Creates the singleton `learning_streak` row exactly once. Existing DBs are
    /// seeded from the latest legacy `daily_quests` streak (no freezes granted);
    /// fresh DBs start at 0. Later runs are no-ops (`INSERT OR IGNORE`).
    fn seed_learning_streak(&self) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT OR IGNORE INTO learning_streak
                 (id, current_streak, freezes_available, last_active_date, updated_at)
             SELECT 1, MAX(streak_count, 0), 0, date, ?1
             FROM daily_quests
             ORDER BY date DESC
             LIMIT 1",
            params![now],
        )?;
        self.conn.execute(
            "INSERT OR IGNORE INTO learning_streak
                 (id, current_streak, freezes_available, last_active_date, updated_at)
             VALUES (1, 0, 0, NULL, ?1)",
            params![now],
        )?;
        Ok(())
    }
```

## Part C — Storage API (`crates/storage/src/lib.rs`)

### Imports

```rust
use chrono::{DateTime, Duration, FixedOffset, Local, NaiveDate, Utc};
use learnforge_game::{
    BUILDER_APPLY_XP, FlameAction, FsrsState, LearningStreak, MAX_STREAK_FREEZES, ReviewRating,
    SkillLevel, light_daily_flame, resolve_streak_gap, schedule_next_review, skill_level_from_xp,
};
use rusqlite::{Connection, OptionalExtension, params};
```

### Types

`StatusSummary` gains five fields (keep the existing ones and their order; `current_streak` changes meaning per Decision 1). Field names match `apps/desktop/src/types.ts`.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusSummary {
    pub total_concepts: i64,
    pub total_quizzes: i64,
    pub due_now: i64,
    pub due_within_7_days: i64,
    pub total_xp: i64,
    /// Daily Learning Flame streak, resolved for today (missed days already
    /// charged against freezes; 0 if the gap could not be covered).
    pub current_streak: i64,
    pub today_stages_completed: i64,
    /// Banked streak freezes after resolving today's gap (0..=2).
    pub streak_freezes: u8,
    /// True when a concrete action already lit today's flame.
    pub flame_lit_today: bool,
    /// Lifetime Builder XP from "Applied to Repo" check-offs (+40 each).
    pub builder_xp: i64,
    /// Number of concepts checked off as applied to a repo.
    pub repo_applies: i64,
    /// Slop Shield blocks recorded during today's local calendar day.
    pub slop_blocked_today: i64,
}
```

New public types:

```rust
/// Result of a flame-lighting attempt.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FlameOutcome {
    /// Streak state after the attempt (resolved for `today`).
    pub streak: LearningStreak,
    /// False when today's flame was already lit (idempotent no-op).
    pub newly_lit: bool,
    /// Freezes spent covering missed days during this attempt.
    pub freezes_consumed: u8,
    /// True when this attempt hit a 7-day milestone and banked a freeze.
    pub freeze_granted: bool,
}

/// Result of an "Applied to Repo" check-off.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RepoApplyOutcome {
    pub concept_slug: String,
    pub project_name: Option<String>,
    /// `BUILDER_APPLY_XP` (40) on first check-off, 0 when already applied.
    pub xp_awarded: i64,
    pub already_applied: bool,
    pub builder_xp_total: i64,
    pub flame: FlameOutcome,
}
```

### Function signatures (all on `impl Store`)

```rust
// Flame
pub fn load_learning_streak(&self) -> Result<LearningStreak>;
pub fn learning_streak_on(&self, today: NaiveDate) -> Result<LearningStreak>;   // read-only preview
pub fn light_flame(&self, action: FlameAction) -> Result<FlameOutcome>;         // local today
pub fn light_flame_on(&self, action: FlameAction, today: NaiveDate, now: DateTime<Utc>)
    -> Result<FlameOutcome>;
fn light_flame_in_tx(&self, action: FlameAction, today: NaiveDate, now: DateTime<Utc>)
    -> Result<FlameOutcome>;                                                    // private; caller holds tx

// Builder XP
pub fn apply_concept_to_repo(&self, concept_slug: &str, project_name: Option<&str>)
    -> Result<RepoApplyOutcome>;                                                // local today
pub fn apply_concept_to_repo_on(&self, concept_slug: &str, project_name: Option<&str>,
    today: NaiveDate, now: DateTime<Utc>) -> Result<RepoApplyOutcome>;
pub fn builder_xp_total(&self) -> Result<i64>;

// Slop Shield
pub fn record_slop_block_at(&self, source_name: &str, title: &str, url_or_path: &str,
    signal_score: u8, reasons: &[String], blocked_at: DateTime<Utc>) -> Result<()>;
pub fn slop_blocked_between(&self, start: DateTime<Utc>, end: DateTime<Utc>) -> Result<i64>;
pub fn slop_blocked_on(&self, day: NaiveDate, offset: FixedOffset) -> Result<i64>;
pub fn slop_blocked_today(&self) -> Result<i64>;                                // local today

// Status
pub fn status_summary(&self) -> Result<StatusSummary>;                          // unchanged signature
pub fn status_summary_on(&self, today: NaiveDate, offset: FixedOffset) -> Result<StatusSummary>;

// Migration (private)
fn seed_learning_streak(&self) -> Result<()>;

// Free helpers (private, module level)
fn local_today_and_offset() -> (NaiveDate, FixedOffset);
fn local_day_bounds_utc(day: NaiveDate, offset: FixedOffset) -> Result<(DateTime<Utc>, DateTime<Utc>)>;
fn is_future_day(streak: &LearningStreak, today: NaiveDate) -> bool;
fn flame_action_key(action: FlameAction) -> &'static str;   // "fsrs_recall" | "frontier_quiz" | "applied_to_repo"
```

Rules every implementation must follow:

- **The `_on` variants take `today` / `offset` / `now` explicitly** so tests are deterministic. The non-`_on` wrappers are the only places that read the clock (`Local::now()` / `Utc::now()`).
- **Transactions**: write methods take `&self` and use `self.conn.unchecked_transaction()` (rusqlite 0.32), so `apply_concept_to_repo_on` can call the existing `&self` `award_xp` inside the same transaction. `apply_concept_to_repo_on` must call the private `light_flame_in_tx`, **never** the public `light_flame_on` (that would open a nested transaction and error).
- **`submit_review`**: add `self.light_flame(FlameAction::FsrsRecall)?;` right after the existing `self.award_xp(xp, Some(&skill_domain), false)?;`. No other change; signature unchanged.
- **`record_slop_block`** keeps its signature and delegates to `record_slop_block_at(…, Utc::now())`.
- **Slop day bounds**: `[local 00:00, next local 00:00)` converted to UTC, and both bounds formatted with `DateTime<Utc>::to_rfc3339()` (the `+00:00` form the rows use). Do **not** use `to_rfc3339_opts(…, true)` (`Z` suffix): `'Z'` sorts after `'.'`/`'+'` and breaks the lexical TEXT comparison.
- **`status_summary_on`**: rename the existing local `today` (UTC string) to `utc_today`; replace the legacy `(current_streak, today_stages_completed)` query and its `unwrap_or_else` fallback with a plain `completed_stages` lookup (`.optional()?.unwrap_or(0)`); fill the new fields from `learning_streak_on(today)`, `repo_applies`, and `slop_blocked_on(today, offset)`.
- **Unknown slug** in `apply_concept_to_repo_on` returns `Err(anyhow!("concept '{concept_slug}' not found"))`, same wording as `record_project_hint`.

The full reference bodies (compiled and tested on a scratch copy of `f70f984`) are in **Appendix R**. Match the behaviour exactly; small stylistic differences are fine if all Appendix T tests pass unchanged.

## Part D — CLI (`apps/cli/src/main.rs`)

1. Import: `use learnforge_game::{MAX_STREAK_FREEZES, ReviewRating};`
2. New subcommand, placed right after `Status` in `enum Commands`:

```rust
/// Check off a learned concept as applied in one of your repos (+40 Builder XP, lights today's flame)
Apply {
    /// Concept slug (see `learnforge search`)
    slug: String,
    /// Repo / project the concept was applied in (e.g. gradland)
    #[arg(long)]
    project: Option<String>,
},
```

   Dispatch: `Commands::Apply { slug, project } => cmd_apply(&cfg, &slug, project.as_deref())?,`

3. `fn cmd_apply(cfg: &AppConfig, slug: &str, project: Option<&str>) -> Result<()>`: open the store, call `store.apply_concept_to_repo(slug, project)`, print either `Applied '<slug>' in <project|a repo> -> +40 Builder XP (total: N XP)` or `'<slug>' was already applied — no XP awarded (Builder XP total: N XP).`, then one `Daily Flame` line from `out.flame` (append ` (+1 freeze banked)` when `freeze_granted`).
4. `cmd_status`: replace the single `Streak` line with these four lines (keep every other line as is):

```text
Daily Flame      : 🔥 6 day(s) · lit today          # or: ○ 6 day(s) · not lit yet (1 review / quiz / repo apply)
Streak Freezes   : 1/2
Builder XP       : 120 XP (3 repo apply/applies)
Slop Shield      : 4 blocked today
```

5. `cmd_review`: after the existing "Reviewed …" line, print `Daily Flame      : 🔥 N day(s) · freezes F/2` from `store.status_summary()?`.
6. `cmd_digest`: right after the per-item loop, before the Daily Quest note block, add:

```rust
if !dry_run {
    println!(
        "Slop Shield: {} hype/slop item(s) blocked today",
        store.slop_blocked_today()?
    );
}
```

`cmd_notify` and `export-web` need no edits; they pick up the new `current_streak` meaning and fields automatically.

## Part E — Tauri (`apps/desktop/src-tauri/src/main.rs`)

```rust
use learnforge_game::{FlameAction, ReviewRating, SkillLevel};
use learnforge_storage::{
    ConceptSummary, ProjectHintRecord, RepoApplyOutcome, ReviewItem, SearchHit, SlopBlockedRecord,
    StatusSummary, Store, StoredQuiz, TelemetrySummary,
};

// complete_quiz: after `let quest = store.award_xp(...)...?;`
store
    .light_flame(FlameAction::FrontierQuiz)
    .map_err(|e| e.to_string())?;

#[tauri::command]
fn apply_to_repo(slug: String, project: Option<String>) -> Result<RepoApplyOutcome, String> {
    let cfg = load_config()?;
    let store = Store::open(&cfg.db_path()).map_err(|e| e.to_string())?;
    store
        .apply_concept_to_repo(&slug, project.as_deref())
        .map_err(|e| e.to_string())
}
```

Add `apply_to_repo` to `tauri::generate_handler![…]` after `complete_quiz`. `get_dashboard_state` and `DashboardPayload` stay byte-identical; `status: store.status_summary()` now carries `current_streak` (flame), `streak_freezes`, `flame_lit_today`, `builder_xp`, `repo_applies`, `slop_blocked_today`.

## Part F — Desktop UI (minimal wiring only)

`apps/desktop/src/types.ts`, inside `interface StatusSummary`, after `today_stages_completed`:

```ts
  /** Lifetime Builder XP from "Applied to Repo" check-offs (+40 each). */
  builder_xp?: number;
  /** Concepts checked off as applied to a repo. */
  repo_applies?: number;
  /** Slop Shield blocks during today's local calendar day (SQLite slop_log). */
  slop_blocked_today?: number;
```

`apps/desktop/src/App.tsx`, exactly these edits:

```tsx
// line 259
const slopBlockedToday = data.status.slop_blocked_today ?? activeSlopLog.length;

// line 295
const handleApplyToRepo = (conceptId: string, slug: string) => {
  if (appliedRepos[conceptId]) return;
  if (isTauriRuntime()) {
    // Persist in SQLite; on failure (e.g. demo concept not in the DB) keep the
    // optimistic local update below.
    void invoke("apply_to_repo", { slug, project: null })
      .then(() => refresh())
      .catch(() => undefined);
  }
  // ...existing body unchanged...

// line 643
onClick={() => handleApplyToRepo(sprintConcept.id, sprintConcept.slug)}
// line 1171
onClick={() => handleApplyToRepo(c.id, c.slug)}
```

No styling or copy changes. The web/Vercel demo path (no Tauri) keeps its current behaviour because every new field is optional.

## Unit tests (required)

All tests live in the existing `#[cfg(test)] mod tests` of each crate and use `Store::open_in_memory()` (tests are in-module, so they may call the private `migrate()` and build `Store { conn }` directly). Copy Appendix T verbatim; you may add more, but not remove or weaken these.

| # | Crate | Test | Proves |
|---|---|---|---|
| T1 | game | `long_absence_never_wraps_into_a_covered_gap` | Part A fix: 258-day gap resets streak, keeps 2 freezes |
| T2 | storage | `migrate_is_idempotent_and_creates_one_streak_row` | DDL creates 3 tables; double migrate leaves exactly 1 streak row at defaults |
| T3 | storage | `existing_db_seeds_streak_from_latest_daily_quest_once` | Upgrade seeds from the latest `daily_quests` row; later rows never re-seed |
| T4 | storage | `flame_persists_extends_and_is_idempotent_per_day` | Same-day relight is a no-op; next day = 2; `flame_log` keeps first action per day |
| T5 | storage | `freezes_bank_every_7_days_and_cap_at_two` | Freezes granted at day 7 and 14 only; capped at 2 on day 21 |
| T6 | storage | `freeze_covers_a_missed_day_and_is_persisted` | Missed day spends 1 freeze, streak continues to 8, persisted |
| T7 | storage | `status_preview_resets_uncovered_gap_without_writing` | Status shows 0 after an uncovered gap but does not write; yesterday-active shows streak, not lit |
| T8 | storage | `clock_moving_backwards_never_rewrites_the_streak` | Decision 8 |
| T9 | storage | `repo_apply_awards_40_builder_xp_once_and_lights_flame` | +40 once, repeat = 0, `total_xp` and `system_design` XP = 40, flame logged `applied_to_repo`, unknown slug errors |
| T10 | storage | `slop_blocked_today_counts_only_the_local_calendar_day` | Brisbane day bounds incl. fractional-second edges: 3 of 5 rows counted |
| T11 | storage | `submitting_a_review_lights_todays_flame` | `submit_review` → `flame_lit_today`, streak 1 |

The existing `saves_searches_reviews_and_tracks_project_hint_cooldown` must still pass unchanged.

## Acceptance criteria

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` (on macOS, as CI does)
- [ ] `cargo test --workspace`: 0 failures, including T1–T11
- [ ] `cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml` (not covered by the workspace or CI; must be run on the Mac)
- [ ] Node 22: `pnpm --dir apps/desktop build`
- [ ] Observable proof, pasted into the handoff, using a **throwaway** config whose `data_dir` points at a temp folder (never Henry's real DB):
  - `learnforge --config /tmp/lf-test.toml status` shows the four new lines
  - `learnforge --config /tmp/lf-test.toml apply <slug> --project gradland` twice: +40 then "already applied"
  - `status` again shows `Builder XP : 40 XP (1 …)` and `🔥 1 day(s) · lit today`
- [ ] `git diff --stat main` touches only the files in Scope

Reference run of this design on a scratch copy of `f70f984` (Linux): `cargo test --workspace` passed with T1–T11 included; clippy showed no new warnings (the existing `unused import: std::process::Command` warnings in guard/ai/radar are Linux-only cfg artefacts and do not occur on macOS CI); `pnpm build` passed with Part F applied; `learnforge status` printed the new lines on an empty DB. The Tauri crate could not be compiled there (no GTK/WebKit), so the `cargo check` above is the first compile of Part E.

## Out of scope (follow-up tickets)

- Loading persisted repo applies back into the UI so "Applied" buttons stay disabled after a reload (needs `applied_concept_ids` in the payload).
- Routing `crates/mcp` `mark_concept_applied` (+50 XP via hint rating) through `apply_concept_to_repo`.
- Removing or migrating the legacy `daily_quests.streak_count`.
- Any new UI (Builder XP badge, freeze history, flame calendar).
- Validating `--project` against `[projects_focus].active`.

## Open questions for Henry (defaults above are what ships if unanswered)

1. **Local vs UTC day.** Default: local machine day for the flame and the slop count; legacy XP/stages stay UTC. If the flame should follow UTC like `daily_quests`, only `local_today_and_offset()` changes.
2. **`current_streak` meaning.** Default: it becomes the flame streak (what the 🔥 pill and `notify` show). The alternative is a separate `flame_streak` field and leaving `current_streak` legacy, which would make the UI pill wrong.
3. **Upgrade seed.** Default: carry over the latest legacy streak with 0 freezes. Alternative: everyone starts at 0.
4. **Two "applied" paths.** MCP `mark_concept_applied` awards +50 via a helpful hint and doesn't touch `repo_applies` or the flame. Should it call `apply_concept_to_repo` (Builder XP +40 + flame) instead? Not changed here.
5. **One apply per concept, or per concept × project?** Default: per concept (the UI has one button per concept). Per-project would change the UNIQUE to `(concept_id, project_name)`.
6. **Quiz lights the flame only on a correct answer.** Spec says "1 Frontier Concept Quiz answered"; the UI only calls `complete_quiz` on correct answers, so wrong answers don't light it. Keep?

## Handoff back to main

Leave commits on `orca/storage-motivation`. Set Ticket #2 to `review` in `docs/TICKETS.md` and tick the Done-when items you verified. Report: the five verify commands' tail output, the three CLI proof outputs, the `git diff --stat`, and any deviation from Appendix R with the reason.

---

## Appendix R — Reference implementation (storage)

### R1. `status_summary` / `status_summary_on` (replaces the existing `status_summary`)

```rust
    /// Status for the machine's local calendar day (Brisbane for Henry).
    pub fn status_summary(&self) -> Result<StatusSummary> {
        let (today, offset) = local_today_and_offset();
        self.status_summary_on(today, offset)
    }

    /// Status with an explicit local day + UTC offset (deterministic for tests).
    /// Legacy fields (`today_stages_completed`, `total_xp`, due counts) keep their
    /// existing UTC-based queries unchanged.
    pub fn status_summary_on(
        &self,
        today: NaiveDate,
        offset: FixedOffset,
    ) -> Result<StatusSummary> {
        let now = Utc::now().to_rfc3339();
        let seven_days = (Utc::now() + Duration::days(7)).to_rfc3339();
        let utc_today = Utc::now().format("%Y-%m-%d").to_string();

        let total_concepts: i64 =
            self.conn
                .query_row("SELECT COUNT(1) FROM concepts", [], |r| r.get(0))?;
        let total_quizzes: i64 = self
            .conn
            .query_row("SELECT COUNT(1) FROM quizzes", [], |r| r.get(0))?;
        let due_now: i64 = self.conn.query_row(
            "SELECT COUNT(1) FROM fsrs_cards WHERE due_at <= ?1",
            params![now],
            |r| r.get(0),
        )?;
        let due_within_7_days: i64 = self.conn.query_row(
            "SELECT COUNT(1) FROM fsrs_cards WHERE due_at <= ?1",
            params![seven_days],
            |r| r.get(0),
        )?;
        let total_xp: i64 = self.conn.query_row(
            "SELECT COALESCE(SUM(xp_earned), 0) FROM daily_quests",
            [],
            |r| r.get(0),
        )?;
        let today_stages_completed: i64 = self
            .conn
            .query_row(
                "SELECT completed_stages FROM daily_quests WHERE date = ?1",
                params![utc_today],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or(0);

        let flame = self.learning_streak_on(today)?;
        let (builder_xp, repo_applies): (i64, i64) = self.conn.query_row(
            "SELECT COALESCE(SUM(xp_awarded), 0), COUNT(1) FROM repo_applies",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let slop_blocked_today = self.slop_blocked_on(today, offset)?;

        Ok(StatusSummary {
            total_concepts,
            total_quizzes,
            due_now,
            due_within_7_days,
            total_xp,
            current_streak: flame.current_streak,
            today_stages_completed,
            streak_freezes: flame.freezes_available,
            flame_lit_today: flame.flame_lit_today,
            builder_xp,
            repo_applies,
            slop_blocked_today,
        })
    }
```

### R2. Flame, Builder XP and Slop Shield methods (new, inside `impl Store`)

```rust
    // ----- Daily Learning Flame -------------------------------------------------

    /// Raw persisted streak row (`flame_lit_today` is always false here; use
    /// [`Store::learning_streak_on`] for a view resolved against a given day).
    pub fn load_learning_streak(&self) -> Result<LearningStreak> {
        let (current_streak, freezes, last_active_date): (i64, i64, Option<String>) = self
            .conn
            .query_row(
                "SELECT current_streak, freezes_available, last_active_date
                 FROM learning_streak WHERE id = 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?
            .unwrap_or((0, 0, None));
        Ok(LearningStreak {
            current_streak: current_streak.max(0),
            freezes_available: u8::try_from(freezes.clamp(0, MAX_STREAK_FREEZES as i64))
                .unwrap_or(0),
            last_active_date,
            flame_lit_today: false,
        })
    }

    /// Read-only view of the streak as of `today`: charges missed days against
    /// freezes (or resets to 0) exactly like the next light would, without writing.
    pub fn learning_streak_on(&self, today: NaiveDate) -> Result<LearningStreak> {
        let stored = self.load_learning_streak()?;
        if is_future_day(&stored, today) {
            return Ok(LearningStreak {
                flame_lit_today: true,
                ..stored
            });
        }
        Ok(resolve_streak_gap(&stored, today))
    }

    /// Lights today's flame (local calendar day). Idempotent per day.
    pub fn light_flame(&self, action: FlameAction) -> Result<FlameOutcome> {
        let (today, _) = local_today_and_offset();
        self.light_flame_on(action, today, Utc::now())
    }

    /// Lights the flame for an explicit local `today`; `now` is the audit timestamp.
    pub fn light_flame_on(
        &self,
        action: FlameAction,
        today: NaiveDate,
        now: DateTime<Utc>,
    ) -> Result<FlameOutcome> {
        let tx = self.conn.unchecked_transaction()?;
        let outcome = self.light_flame_in_tx(action, today, now)?;
        tx.commit()?;
        Ok(outcome)
    }

    /// Core flame write. Caller MUST already hold a transaction on `self.conn`.
    fn light_flame_in_tx(
        &self,
        action: FlameAction,
        today: NaiveDate,
        now: DateTime<Utc>,
    ) -> Result<FlameOutcome> {
        let stored = self.load_learning_streak()?;
        if is_future_day(&stored, today) {
            // Clock moved backwards: never rewrite history.
            return Ok(FlameOutcome {
                streak: LearningStreak {
                    flame_lit_today: true,
                    ..stored
                },
                newly_lit: false,
                freezes_consumed: 0,
                freeze_granted: false,
            });
        }

        let resolved = resolve_streak_gap(&stored, today);
        let freezes_consumed = if resolved.last_active_date.is_some() {
            stored
                .freezes_available
                .saturating_sub(resolved.freezes_available)
        } else {
            0
        };
        if resolved.flame_lit_today {
            return Ok(FlameOutcome {
                streak: resolved,
                newly_lit: false,
                freezes_consumed: 0,
                freeze_granted: false,
            });
        }

        let next = light_daily_flame(&stored, today, action);
        let freeze_granted = next.freezes_available > resolved.freezes_available;
        let now_s = now.to_rfc3339();
        self.conn.execute(
            "UPDATE learning_streak
             SET current_streak = ?1, freezes_available = ?2, last_active_date = ?3, updated_at = ?4
             WHERE id = 1",
            params![
                next.current_streak,
                next.freezes_available as i64,
                next.last_active_date,
                now_s,
            ],
        )?;
        self.conn.execute(
            "INSERT OR IGNORE INTO flame_log (date, action, streak_after, freezes_after, lit_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                today.format("%Y-%m-%d").to_string(),
                flame_action_key(action),
                next.current_streak,
                next.freezes_available as i64,
                now_s,
            ],
        )?;

        Ok(FlameOutcome {
            streak: next,
            newly_lit: true,
            freezes_consumed,
            freeze_granted,
        })
    }

    // ----- Builder XP -------------------------------------------------------------

    /// "Applied in code" check-off for today's local day.
    pub fn apply_concept_to_repo(
        &self,
        concept_slug: &str,
        project_name: Option<&str>,
    ) -> Result<RepoApplyOutcome> {
        let (today, _) = local_today_and_offset();
        self.apply_concept_to_repo_on(concept_slug, project_name, today, Utc::now())
    }

    /// First check-off per concept awards +40 Builder XP (also counted in
    /// `total_xp` and the concept's domain XP) and lights the flame with
    /// `FlameAction::AppliedToRepo`. Repeats award nothing and light nothing.
    pub fn apply_concept_to_repo_on(
        &self,
        concept_slug: &str,
        project_name: Option<&str>,
        today: NaiveDate,
        now: DateTime<Utc>,
    ) -> Result<RepoApplyOutcome> {
        let (concept_id, skill_domain): (String, String) = self
            .conn
            .query_row(
                "SELECT id, skill_domain FROM concepts WHERE slug = ?1",
                params![concept_slug],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(|_| anyhow!("concept '{concept_slug}' not found"))?;

        let tx = self.conn.unchecked_transaction()?;
        let inserted = self.conn.execute(
            "INSERT OR IGNORE INTO repo_applies (id, concept_id, project_name, xp_awarded, applied_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                Uuid::new_v4().to_string(),
                concept_id,
                project_name,
                BUILDER_APPLY_XP,
                now.to_rfc3339(),
            ],
        )?;
        let already_applied = inserted == 0;

        let (xp_awarded, flame) = if already_applied {
            let streak = self.learning_streak_on(today)?;
            (
                0,
                FlameOutcome {
                    streak,
                    newly_lit: false,
                    freezes_consumed: 0,
                    freeze_granted: false,
                },
            )
        } else {
            self.award_xp(BUILDER_APPLY_XP, Some(&skill_domain), false)?;
            let flame = self.light_flame_in_tx(FlameAction::AppliedToRepo, today, now)?;
            (BUILDER_APPLY_XP, flame)
        };
        let builder_xp_total = self.builder_xp_total()?;
        tx.commit()?;

        Ok(RepoApplyOutcome {
            concept_slug: concept_slug.to_string(),
            project_name: project_name.map(str::to_string),
            xp_awarded,
            already_applied,
            builder_xp_total,
            flame,
        })
    }

    pub fn builder_xp_total(&self) -> Result<i64> {
        Ok(self.conn.query_row(
            "SELECT COALESCE(SUM(xp_awarded), 0) FROM repo_applies",
            [],
            |r| r.get(0),
        )?)
    }

    // ----- Slop Shield daily count -------------------------------------------------

    /// Counts `slop_log` rows with `start <= blocked_at < end`.
    /// Bounds are formatted with `to_rfc3339()` (same `+00:00` form the rows use)
    /// so lexical TEXT comparison is chronological and can use the index.
    pub fn slop_blocked_between(&self, start: DateTime<Utc>, end: DateTime<Utc>) -> Result<i64> {
        Ok(self.conn.query_row(
            "SELECT COUNT(1) FROM slop_log WHERE blocked_at >= ?1 AND blocked_at < ?2",
            params![start.to_rfc3339(), end.to_rfc3339()],
            |r| r.get(0),
        )?)
    }

    /// Slop Shield blocks during the machine's local calendar day.
    pub fn slop_blocked_today(&self) -> Result<i64> {
        let (today, offset) = local_today_and_offset();
        self.slop_blocked_on(today, offset)
    }

    /// Slop Shield blocks during local calendar `day` at `offset`.
    pub fn slop_blocked_on(&self, day: NaiveDate, offset: FixedOffset) -> Result<i64> {
        let (start, end) = local_day_bounds_utc(day, offset)?;
        self.slop_blocked_between(start, end)
    }
```

### R3. `record_slop_block` / `record_slop_block_at`

```rust
    pub fn record_slop_block(
        &self,
        source_name: &str,
        title: &str,
        url_or_path: &str,
        signal_score: u8,
        reasons: &[String],
    ) -> Result<()> {
        self.record_slop_block_at(
            source_name,
            title,
            url_or_path,
            signal_score,
            reasons,
            Utc::now(),
        )
    }

    /// Same as [`Store::record_slop_block`] with an explicit timestamp (tests).
    pub fn record_slop_block_at(
        &self,
        source_name: &str,
        title: &str,
        url_or_path: &str,
        signal_score: u8,
        reasons: &[String],
        blocked_at: DateTime<Utc>,
    ) -> Result<()> {
        let id = Uuid::new_v4().to_string();
        let reasons_json = serde_json::to_string(reasons)?;
        self.conn.execute(
            "INSERT INTO slop_log (id, source_name, title, url_or_path, signal_score, reasons_json, blocked_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                id,
                source_name,
                title,
                url_or_path,
                signal_score as i64,
                reasons_json,
                blocked_at.to_rfc3339(),
            ],
        )?;
        Ok(())
    }
```

### R4. Module-level helpers (place just above `#[cfg(test)]`)

```rust
fn local_today_and_offset() -> (NaiveDate, FixedOffset) {
    let now = Local::now();
    (now.date_naive(), *now.offset())
}

/// `[day 00:00, next day 00:00)` in `offset`, converted to UTC.
fn local_day_bounds_utc(
    day: NaiveDate,
    offset: FixedOffset,
) -> Result<(DateTime<Utc>, DateTime<Utc>)> {
    let start = day
        .and_hms_opt(0, 0, 0)
        .and_then(|naive| naive.and_local_timezone(offset).single())
        .ok_or_else(|| anyhow!("invalid local day {day}"))?
        .with_timezone(&Utc);
    Ok((start, start + Duration::days(1)))
}

fn is_future_day(streak: &LearningStreak, today: NaiveDate) -> bool {
    streak
        .last_active_date
        .as_deref()
        .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
        .is_some_and(|last| last > today)
}

fn flame_action_key(action: FlameAction) -> &'static str {
    match action {
        FlameAction::FsrsRecall => "fsrs_recall",
        FlameAction::FrontierQuiz => "frontier_quiz",
        FlameAction::AppliedToRepo => "applied_to_repo",
    }
}
```

## Appendix T — Tests

### T1 — `crates/game/src/lib.rs`

```rust
    #[test]
    fn long_absence_never_wraps_into_a_covered_gap() {
        // 258-day gap -> 257 missed days; `257 as u8 == 1` used to look coverable.
        let streak = LearningStreak {
            current_streak: 30,
            freezes_available: 2,
            last_active_date: Some("2026-01-01".into()),
            flame_lit_today: false,
        };
        let today = NaiveDate::from_ymd_opt(2026, 9, 16).unwrap();
        assert_eq!(
            (today - NaiveDate::from_ymd_opt(2026, 1, 1).unwrap()).num_days(),
            258
        );
        let resolved = resolve_streak_gap(&streak, today);
        assert_eq!(resolved.current_streak, 0);
        assert_eq!(resolved.freezes_available, 2);
        assert_eq!(resolved.last_active_date, None);
    }
```

### T2–T11 — `crates/storage/src/lib.rs` (append inside the existing `mod tests`; the module's existing `use learnforge_core::{ProjectHook, QuizDraft, SkillDomain, SourceKind};` already covers the fixture types)

```rust
    // ----- Ticket #2: flame / freeze / builder XP / slop shield -----------------

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn brisbane() -> FixedOffset {
        FixedOffset::east_opt(10 * 3600).unwrap()
    }

    fn utc(s: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
    }

    fn seed_concept(store: &mut Store, slug: &str) {
        let item = RawItem {
            id: format!("item-{slug}"),
            source_id: "yt-test".into(),
            source_name: "Test Channel".into(),
            kind: SourceKind::YoutubeChannel,
            skill_domain: SkillDomain::SystemDesign,
            title: format!("Title {slug}"),
            url_or_path: format!("https://example.com/{slug}"),
            content: "content".into(),
            content_hash: format!("hash-{slug}"),
            duration_secs: None,
            is_private: false,
            fetched_at: Utc::now(),
        };
        let concept = SynthesizedConcept {
            slug: slug.into(),
            title: format!("Concept {slug}"),
            skill_domain: SkillDomain::SystemDesign,
            category: "system_design".into(),
            difficulty: "intermediate".into(),
            signal_score: 90,
            slop_flags: vec![],
            tldr: "tldr".into(),
            mental_model: "model".into(),
            mermaid_diagram: "flowchart LR\n  A --> B".into(),
            key_takeaways: vec![],
            real_world_cases: vec![],
            project_hooks: vec![],
            highlight_start_secs: None,
            highlight_reason: None,
            tags: vec!["test".into()],
            related_topics: vec![],
            quizzes: vec![],
        };
        store
            .save_concept(&item, &concept, &format!("topics/{slug}.md"), None)
            .unwrap();
    }

    #[test]
    fn migrate_is_idempotent_and_creates_one_streak_row() {
        let store = Store::open_in_memory().unwrap();
        store.migrate().unwrap();
        store.migrate().unwrap();
        let rows: i64 = store
            .conn
            .query_row("SELECT COUNT(1) FROM learning_streak", [], |r| r.get(0))
            .unwrap();
        assert_eq!(rows, 1);
        assert_eq!(
            store.load_learning_streak().unwrap(),
            LearningStreak::default()
        );
        for table in ["learning_streak", "flame_log", "repo_applies"] {
            let n: i64 = store
                .conn
                .query_row(
                    "SELECT COUNT(1) FROM sqlite_master WHERE type = 'table' AND name = ?1",
                    params![table],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(n, 1, "missing table {table}");
        }
    }

    #[test]
    fn existing_db_seeds_streak_from_latest_daily_quest_once() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE daily_quests (
                date TEXT PRIMARY KEY,
                xp_earned INTEGER NOT NULL DEFAULT 0,
                streak_count INTEGER NOT NULL DEFAULT 0,
                completed_stages INTEGER NOT NULL DEFAULT 0
             );
             INSERT INTO daily_quests VALUES ('2026-12-09', 40, 5, 1);
             INSERT INTO daily_quests VALUES ('2026-12-10', 80, 6, 2);",
        )
        .unwrap();
        let store = Store { conn };
        store.migrate().unwrap();
        let seeded = store.load_learning_streak().unwrap();
        assert_eq!(seeded.current_streak, 6);
        assert_eq!(seeded.freezes_available, 0);
        assert_eq!(seeded.last_active_date.as_deref(), Some("2026-12-10"));

        // A later legacy row must not re-seed.
        store
            .conn
            .execute(
                "INSERT INTO daily_quests VALUES ('2026-12-11', 10, 99, 0)",
                [],
            )
            .unwrap();
        store.migrate().unwrap();
        assert_eq!(store.load_learning_streak().unwrap().current_streak, 6);
    }

    #[test]
    fn flame_persists_extends_and_is_idempotent_per_day() {
        let store = Store::open_in_memory().unwrap();
        let now = utc("2026-12-11T00:00:00+00:00");

        let first = store
            .light_flame_on(FlameAction::FsrsRecall, day(2026, 12, 1), now)
            .unwrap();
        assert!(first.newly_lit);
        assert_eq!(first.streak.current_streak, 1);

        let repeat = store
            .light_flame_on(FlameAction::FrontierQuiz, day(2026, 12, 1), now)
            .unwrap();
        assert!(!repeat.newly_lit);
        assert_eq!(repeat.streak.current_streak, 1);

        let next = store
            .light_flame_on(FlameAction::AppliedToRepo, day(2026, 12, 2), now)
            .unwrap();
        assert_eq!(next.streak.current_streak, 2);

        let stored = store.load_learning_streak().unwrap();
        assert_eq!(stored.current_streak, 2);
        assert_eq!(stored.last_active_date.as_deref(), Some("2026-12-02"));

        let actions: Vec<String> = store
            .conn
            .prepare("SELECT action FROM flame_log ORDER BY date")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        // First action of the day wins; the repeat on Dec 1 is not logged.
        assert_eq!(actions, vec!["fsrs_recall", "applied_to_repo"]);
    }

    #[test]
    fn freezes_bank_every_7_days_and_cap_at_two() {
        let store = Store::open_in_memory().unwrap();
        let now = Utc::now();
        let start = day(2026, 11, 1);
        let mut granted_on = Vec::new();
        for offset in 0..21 {
            let out = store
                .light_flame_on(FlameAction::FsrsRecall, start + Duration::days(offset), now)
                .unwrap();
            if out.freeze_granted {
                granted_on.push(out.streak.current_streak);
            }
        }
        assert_eq!(granted_on, vec![7, 14]);
        let stored = store.load_learning_streak().unwrap();
        assert_eq!(stored.current_streak, 21);
        assert_eq!(stored.freezes_available, MAX_STREAK_FREEZES);
    }

    #[test]
    fn freeze_covers_a_missed_day_and_is_persisted() {
        let store = Store::open_in_memory().unwrap();
        let now = Utc::now();
        let start = day(2026, 11, 1);
        for offset in 0..7 {
            store
                .light_flame_on(FlameAction::FsrsRecall, start + Duration::days(offset), now)
                .unwrap();
        }
        assert_eq!(store.load_learning_streak().unwrap().freezes_available, 1);

        // Nov 8 missed; light on Nov 9.
        let out = store
            .light_flame_on(FlameAction::FrontierQuiz, day(2026, 11, 9), now)
            .unwrap();
        assert!(out.newly_lit);
        assert_eq!(out.freezes_consumed, 1);
        assert_eq!(out.streak.current_streak, 8);
        assert_eq!(out.streak.freezes_available, 0);
        assert_eq!(store.load_learning_streak().unwrap().freezes_available, 0);
    }

    #[test]
    fn status_preview_resets_uncovered_gap_without_writing() {
        let store = Store::open_in_memory().unwrap();
        let now = Utc::now();
        store
            .light_flame_on(FlameAction::FsrsRecall, day(2026, 12, 1), now)
            .unwrap();
        store
            .light_flame_on(FlameAction::FsrsRecall, day(2026, 12, 2), now)
            .unwrap();

        // Dec 3 and 4 missed, 0 freezes.
        let preview = store.learning_streak_on(day(2026, 12, 5)).unwrap();
        assert_eq!(preview.current_streak, 0);
        assert!(!preview.flame_lit_today);
        let summary = store
            .status_summary_on(day(2026, 12, 5), brisbane())
            .unwrap();
        assert_eq!(summary.current_streak, 0);
        assert!(!summary.flame_lit_today);
        // Read path did not mutate the row.
        assert_eq!(store.load_learning_streak().unwrap().current_streak, 2);

        // Yesterday active -> streak still shown, flame not yet lit.
        let summary = store
            .status_summary_on(day(2026, 12, 3), brisbane())
            .unwrap();
        assert_eq!(summary.current_streak, 2);
        assert!(!summary.flame_lit_today);
        let summary = store
            .status_summary_on(day(2026, 12, 2), brisbane())
            .unwrap();
        assert!(summary.flame_lit_today);
    }

    #[test]
    fn clock_moving_backwards_never_rewrites_the_streak() {
        let store = Store::open_in_memory().unwrap();
        let now = Utc::now();
        store
            .light_flame_on(FlameAction::FsrsRecall, day(2026, 12, 10), now)
            .unwrap();
        let out = store
            .light_flame_on(FlameAction::FsrsRecall, day(2026, 12, 9), now)
            .unwrap();
        assert!(!out.newly_lit);
        let stored = store.load_learning_streak().unwrap();
        assert_eq!(stored.current_streak, 1);
        assert_eq!(stored.last_active_date.as_deref(), Some("2026-12-10"));
    }

    #[test]
    fn repo_apply_awards_40_builder_xp_once_and_lights_flame() {
        let mut store = Store::open_in_memory().unwrap();
        seed_concept(&mut store, "outbox-pattern");
        let today = day(2026, 12, 11);
        let now = Utc::now();

        let first = store
            .apply_concept_to_repo_on("outbox-pattern", Some("gradland"), today, now)
            .unwrap();
        assert_eq!(first.xp_awarded, BUILDER_APPLY_XP);
        assert!(!first.already_applied);
        assert_eq!(first.builder_xp_total, 40);
        assert!(first.flame.newly_lit);
        assert_eq!(first.flame.streak.current_streak, 1);

        let again = store
            .apply_concept_to_repo_on("outbox-pattern", Some("gradland"), today, now)
            .unwrap();
        assert!(again.already_applied);
        assert_eq!(again.xp_awarded, 0);
        assert_eq!(again.builder_xp_total, 40);
        assert!(!again.flame.newly_lit);

        let summary = store.status_summary_on(today, brisbane()).unwrap();
        assert_eq!(summary.builder_xp, 40);
        assert_eq!(summary.repo_applies, 1);
        assert_eq!(summary.total_xp, 40);
        assert!(summary.flame_lit_today);
        let system_design = store
            .skill_tree()
            .unwrap()
            .into_iter()
            .find(|s| s.domain == "system_design")
            .unwrap();
        assert_eq!(system_design.xp, 40);

        let logged: String = store
            .conn
            .query_row(
                "SELECT action FROM flame_log WHERE date = '2026-12-11'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(logged, "applied_to_repo");

        assert!(
            store
                .apply_concept_to_repo_on("no-such-concept", None, today, now)
                .is_err()
        );
    }

    #[test]
    fn slop_blocked_today_counts_only_the_local_calendar_day() {
        let store = Store::open_in_memory().unwrap();
        let reasons = vec!["clickbait".to_string()];
        for ts in [
            "2026-12-10T13:59:59.999+00:00", // Dec 10, 23:59 Brisbane -> excluded
            "2026-12-10T14:00:00+00:00",     // Dec 11, 00:00 Brisbane -> included
            "2026-12-11T03:30:00.123456+00:00",
            "2026-12-11T13:59:59.5+00:00", // Dec 11, 23:59 Brisbane -> included
            "2026-12-11T14:00:00+00:00",   // Dec 12, 00:00 Brisbane -> excluded
        ] {
            store
                .record_slop_block_at(
                    "src",
                    "You WON'T believe",
                    "https://x",
                    20,
                    &reasons,
                    utc(ts),
                )
                .unwrap();
        }
        assert_eq!(
            store
                .slop_blocked_on(day(2026, 12, 11), brisbane())
                .unwrap(),
            3
        );
        assert_eq!(
            store
                .status_summary_on(day(2026, 12, 11), brisbane())
                .unwrap()
                .slop_blocked_today,
            3
        );
        assert_eq!(
            store
                .slop_blocked_on(day(2026, 12, 12), brisbane())
                .unwrap(),
            1
        );
        assert_eq!(store.recent_slop_blocks(20).unwrap().len(), 5);
    }

    #[test]
    fn submitting_a_review_lights_todays_flame() {
        let mut store = Store::open_in_memory().unwrap();
        seed_concept(&mut store, "idempotency-keys");
        store
            .submit_review("idempotency-keys", ReviewRating::Good)
            .unwrap();
        let summary = store.status_summary().unwrap();
        assert!(summary.flame_lit_today);
        assert_eq!(summary.current_streak, 1);
    }
```
