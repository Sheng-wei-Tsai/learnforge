use anyhow::{Context, Result, anyhow};
use chrono::{DateTime, Duration, FixedOffset, Local, NaiveDate, Utc};
use learnforge_core::{RawItem, RealWorldCase, SynthesizedConcept, TelemetryRecord};
use learnforge_game::{
    BUILDER_APPLY_XP, FlameAction, FsrsState, LearningStreak, MAX_STREAK_FREEZES, ReviewRating,
    SkillLevel, light_daily_flame, resolve_streak_gap, schedule_next_review, skill_level_from_xp,
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::path::Path;
use uuid::Uuid;

pub struct Store {
    conn: Connection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub slug: String,
    pub title: String,
    pub skill_domain: String,
    pub tldr: String,
    pub wiki_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConceptSummary {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub skill_domain: String,
    pub category: String,
    pub difficulty: String,
    pub signal_score: u8,
    pub tldr: String,
    pub mental_model: String,
    pub mermaid_diagram: String,
    pub key_takeaways: Vec<String>,
    pub real_world_cases: Vec<RealWorldCase>,
    pub wiki_path: String,
    pub source_name: String,
    pub source_url: String,
    pub duration_secs: Option<u64>,
    pub clip_path: Option<String>,
    pub tags: Vec<String>,
    pub learned_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlopBlockedRecord {
    pub id: String,
    pub source_name: String,
    pub title: String,
    pub url_or_path: String,
    pub signal_score: u8,
    pub reasons: Vec<String>,
    pub blocked_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredQuiz {
    pub id: String,
    pub concept_slug: String,
    pub concept_title: String,
    pub skill_domain: String,
    pub question_type: String,
    pub prompt: String,
    pub options: Vec<String>,
    pub correct_index: usize,
    pub explanation: String,
    pub xp_reward: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewItem {
    pub concept_slug: String,
    pub title: String,
    pub skill_domain: String,
    pub tldr: String,
    pub mermaid_diagram: String,
    pub due_at: String,
    pub reps: i64,
    pub wiki_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyQuestState {
    pub date: String,
    pub xp_earned: i64,
    pub streak_count: i64,
    pub completed_stages: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectHintRecord {
    pub id: String,
    pub project_name: String,
    pub file_context: String,
    pub concept_slug: String,
    pub concept_title: String,
    pub concept_tldr: String,
    pub wiki_path: String,
    pub similarity_score: f64,
    pub user_feedback: Option<String>,
    pub shown_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetrySummary {
    pub total_runs: i64,
    pub local_runs: i64,
    pub cloud_runs: i64,
    pub overloaded_events: i64,
    pub peak_ollama_rss_mb: f64,
    pub avg_local_latency_ms: f64,
}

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

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("failed to create db dir {}", parent.display()))?;
        }
        let conn = Connection::open(path)
            .with_context(|| format!("failed to open sqlite db at {}", path.display()))?;
        let store = Self { conn };
        store.migrate()?;
        Ok(store)
    }

    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let store = Self { conn };
        store.migrate()?;
        Ok(store)
    }

    fn migrate(&self) -> Result<()> {
        self.conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS items (
                id TEXT PRIMARY KEY,
                source_id TEXT NOT NULL,
                source_name TEXT NOT NULL,
                kind TEXT NOT NULL,
                title TEXT NOT NULL,
                url_or_path TEXT NOT NULL,
                content_hash TEXT NOT NULL UNIQUE,
                duration_secs INTEGER,
                clip_path TEXT,
                fetched_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS concepts (
                id TEXT PRIMARY KEY,
                item_id TEXT NOT NULL REFERENCES items(id) ON DELETE CASCADE,
                slug TEXT NOT NULL UNIQUE,
                title TEXT NOT NULL,
                skill_domain TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT 'engineering',
                difficulty TEXT NOT NULL DEFAULT 'intermediate',
                signal_score INTEGER NOT NULL DEFAULT 80,
                tldr TEXT NOT NULL,
                mental_model TEXT NOT NULL,
                mermaid_diagram TEXT NOT NULL,
                key_takeaways_json TEXT NOT NULL DEFAULT '[]',
                real_world_cases_json TEXT NOT NULL DEFAULT '[]',
                wiki_path TEXT NOT NULL,
                tags_json TEXT NOT NULL,
                learned_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS slop_log (
                id TEXT PRIMARY KEY,
                source_name TEXT NOT NULL,
                title TEXT NOT NULL,
                url_or_path TEXT NOT NULL,
                signal_score INTEGER NOT NULL,
                reasons_json TEXT NOT NULL DEFAULT '[]',
                blocked_at TEXT NOT NULL
            );

            CREATE VIRTUAL TABLE IF NOT EXISTS concepts_fts USING fts5(
                slug UNINDEXED,
                title,
                tldr,
                mental_model,
                tags
            );

            CREATE TABLE IF NOT EXISTS quizzes (
                id TEXT PRIMARY KEY,
                concept_id TEXT NOT NULL REFERENCES concepts(id) ON DELETE CASCADE,
                question_type TEXT NOT NULL,
                prompt TEXT NOT NULL,
                options_json TEXT NOT NULL,
                correct_index INTEGER NOT NULL,
                explanation TEXT NOT NULL,
                xp_reward INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS fsrs_cards (
                concept_id TEXT PRIMARY KEY REFERENCES concepts(id) ON DELETE CASCADE,
                stability REAL NOT NULL,
                difficulty REAL NOT NULL,
                reps INTEGER NOT NULL,
                lapses INTEGER NOT NULL,
                state TEXT NOT NULL,
                due_at TEXT NOT NULL,
                last_review_at TEXT
            );

            CREATE TABLE IF NOT EXISTS daily_quests (
                date TEXT PRIMARY KEY,
                xp_earned INTEGER NOT NULL DEFAULT 0,
                streak_count INTEGER NOT NULL DEFAULT 0,
                completed_stages INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS domain_xp (
                skill_domain TEXT PRIMARY KEY,
                xp INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS project_hints (
                id TEXT PRIMARY KEY,
                project_name TEXT NOT NULL,
                file_context TEXT NOT NULL,
                concept_id TEXT NOT NULL REFERENCES concepts(id) ON DELETE CASCADE,
                similarity_score REAL NOT NULL,
                user_feedback TEXT,
                shown_at TEXT NOT NULL
            );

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

            CREATE TABLE IF NOT EXISTS telemetry_runs (
                id TEXT PRIMARY KEY,
                recorded_at TEXT NOT NULL,
                provider TEXT NOT NULL,
                model TEXT NOT NULL,
                task_kind TEXT NOT NULL,
                decision TEXT NOT NULL,
                latency_ms INTEGER NOT NULL,
                ram_before_pct REAL NOT NULL,
                ram_after_pct REAL NOT NULL,
                ollama_rss_mb REAL NOT NULL,
                cpu_before_pct REAL NOT NULL,
                memory_pressure TEXT NOT NULL,
                overloaded INTEGER NOT NULL
            );
            ",
        )?;
        // Backwards-compatible column migrations for existing local DBs.
        let _ = self.conn.execute(
            "ALTER TABLE concepts ADD COLUMN category TEXT NOT NULL DEFAULT 'engineering'",
            [],
        );
        let _ = self.conn.execute(
            "ALTER TABLE concepts ADD COLUMN difficulty TEXT NOT NULL DEFAULT 'intermediate'",
            [],
        );
        let _ = self.conn.execute(
            "ALTER TABLE concepts ADD COLUMN signal_score INTEGER NOT NULL DEFAULT 80",
            [],
        );
        let _ = self.conn.execute(
            "ALTER TABLE concepts ADD COLUMN real_world_cases_json TEXT NOT NULL DEFAULT '[]'",
            [],
        );
        let _ = self.conn.execute(
            "ALTER TABLE concepts ADD COLUMN key_takeaways_json TEXT NOT NULL DEFAULT '[]'",
            [],
        );
        let _ = self
            .conn
            .execute("ALTER TABLE items ADD COLUMN duration_secs INTEGER", []);
        self.seed_learning_streak()?;
        Ok(())
    }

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

    pub fn has_item_hash(&self, content_hash: &str) -> Result<bool> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(1) FROM items WHERE content_hash = ?1",
            params![content_hash],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    pub fn save_concept(
        &mut self,
        item: &RawItem,
        concept: &SynthesizedConcept,
        wiki_path: &str,
        clip_path: Option<&str>,
    ) -> Result<String> {
        let tx = self.conn.transaction()?;
        let now = Utc::now();
        let concept_id = Uuid::new_v4().to_string();

        tx.execute(
            "INSERT INTO items (id, source_id, source_name, kind, title, url_or_path, content_hash, duration_secs, clip_path, fetched_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                item.id,
                item.source_id,
                item.source_name,
                item.kind.to_string(),
                item.title,
                item.url_or_path,
                item.content_hash,
                item.duration_secs.map(|d| d as i64),
                clip_path,
                item.fetched_at.to_rfc3339(),
            ],
        )?;

        let tags_json = serde_json::to_string(&concept.tags)?;
        let tags_space = format!(
            "{} {} {}",
            concept.category,
            concept.difficulty,
            concept.tags.join(" ")
        );
        let takeaways_json = serde_json::to_string(&concept.key_takeaways)?;
        let cases_json = serde_json::to_string(&concept.real_world_cases)?;

        tx.execute(
            "INSERT INTO concepts (id, item_id, slug, title, skill_domain, category, difficulty, signal_score, tldr, mental_model, mermaid_diagram, key_takeaways_json, real_world_cases_json, wiki_path, tags_json, learned_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            params![
                concept_id,
                item.id,
                concept.slug,
                concept.title,
                concept.skill_domain.to_string(),
                concept.category,
                concept.difficulty,
                concept.signal_score as i64,
                concept.tldr,
                concept.mental_model,
                concept.mermaid_diagram,
                takeaways_json,
                cases_json,
                wiki_path,
                tags_json,
                now.to_rfc3339(),
            ],
        )?;

        tx.execute(
            "INSERT INTO concepts_fts (slug, title, tldr, mental_model, tags)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                concept.slug,
                concept.title,
                concept.tldr,
                concept.mental_model,
                tags_space,
            ],
        )?;

        for quiz in &concept.quizzes {
            let quiz_id = Uuid::new_v4().to_string();
            let options_json = serde_json::to_string(&quiz.options)?;
            tx.execute(
                "INSERT INTO quizzes (id, concept_id, question_type, prompt, options_json, correct_index, explanation, xp_reward)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    quiz_id,
                    concept_id,
                    quiz.question_type,
                    quiz.prompt,
                    options_json,
                    quiz.correct_index as i64,
                    quiz.explanation,
                    quiz.xp_reward as i64,
                ],
            )?;
        }

        // First active-recall checkpoint at Day +3.
        let first_review_due = now + Duration::days(3);
        tx.execute(
            "INSERT INTO fsrs_cards (concept_id, stability, difficulty, reps, lapses, state, due_at, last_review_at)
             VALUES (?1, 3.0, 5.0, 0, 0, 'new', ?2, NULL)",
            params![concept_id, first_review_due.to_rfc3339()],
        )?;

        tx.commit()?;
        Ok(concept_id)
    }

    pub fn list_concepts(&self, limit: usize) -> Result<Vec<ConceptSummary>> {
        let mut stmt = self.conn.prepare(
            "SELECT c.id, c.slug, c.title, c.skill_domain, c.category, c.difficulty,
                    c.signal_score, c.tldr, c.mental_model, c.mermaid_diagram,
                    c.key_takeaways_json, c.real_world_cases_json, c.wiki_path, i.source_name,
                    i.url_or_path, i.duration_secs, i.clip_path, c.tags_json, c.learned_at
             FROM concepts c
             JOIN items i ON i.id = c.item_id
             ORDER BY c.learned_at DESC
             LIMIT ?1",
        )?;

        let rows = stmt.query_map(params![limit as i64], |row| {
            let takeaways_raw: String = row.get(10)?;
            let cases_raw: String = row.get(11)?;
            let tags_raw: String = row.get(17)?;
            let key_takeaways: Vec<String> =
                serde_json::from_str(&takeaways_raw).unwrap_or_default();
            let real_world_cases: Vec<RealWorldCase> =
                serde_json::from_str(&cases_raw).unwrap_or_default();
            let tags: Vec<String> = serde_json::from_str(&tags_raw).unwrap_or_default();
            let duration_secs: Option<i64> = row.get(15)?;
            Ok(ConceptSummary {
                id: row.get(0)?,
                slug: row.get(1)?,
                title: row.get(2)?,
                skill_domain: row.get(3)?,
                category: row.get(4)?,
                difficulty: row.get(5)?,
                signal_score: row.get::<_, i64>(6)?.clamp(0, 100) as u8,
                tldr: row.get(7)?,
                mental_model: row.get(8)?,
                mermaid_diagram: row.get(9)?,
                key_takeaways,
                real_world_cases,
                wiki_path: row.get(12)?,
                source_name: row.get(13)?,
                source_url: row.get(14)?,
                duration_secs: duration_secs.and_then(|d| u64::try_from(d).ok()),
                clip_path: row.get(16)?,
                tags,
                learned_at: row.get(18)?,
            })
        })?;

        let mut list = Vec::new();
        for r in rows {
            list.push(r?);
        }
        Ok(list)
    }

    pub fn get_concept_by_slug(&self, slug: &str) -> Result<Option<ConceptSummary>> {
        let mut stmt = self.conn.prepare(
            "SELECT c.id, c.slug, c.title, c.skill_domain, c.category, c.difficulty,
                    c.signal_score, c.tldr, c.mental_model, c.mermaid_diagram,
                    c.key_takeaways_json, c.real_world_cases_json, c.wiki_path, i.source_name,
                    i.url_or_path, i.duration_secs, i.clip_path, c.tags_json, c.learned_at
             FROM concepts c
             JOIN items i ON i.id = c.item_id
             WHERE c.slug = ?1",
        )?;

        let mut rows = stmt.query_map(params![slug], |row| {
            let takeaways_raw: String = row.get(10)?;
            let cases_raw: String = row.get(11)?;
            let tags_raw: String = row.get(17)?;
            let key_takeaways: Vec<String> =
                serde_json::from_str(&takeaways_raw).unwrap_or_default();
            let real_world_cases: Vec<RealWorldCase> =
                serde_json::from_str(&cases_raw).unwrap_or_default();
            let tags: Vec<String> = serde_json::from_str(&tags_raw).unwrap_or_default();
            let duration_secs: Option<i64> = row.get(15)?;
            Ok(ConceptSummary {
                id: row.get(0)?,
                slug: row.get(1)?,
                title: row.get(2)?,
                skill_domain: row.get(3)?,
                category: row.get(4)?,
                difficulty: row.get(5)?,
                signal_score: row.get::<_, i64>(6)?.clamp(0, 100) as u8,
                tldr: row.get(7)?,
                mental_model: row.get(8)?,
                mermaid_diagram: row.get(9)?,
                key_takeaways,
                real_world_cases,
                wiki_path: row.get(12)?,
                source_name: row.get(13)?,
                source_url: row.get(14)?,
                duration_secs: duration_secs.and_then(|d| u64::try_from(d).ok()),
                clip_path: row.get(16)?,
                tags,
                learned_at: row.get(18)?,
            })
        })?;

        match rows.next() {
            Some(r) => Ok(Some(r?)),
            None => Ok(None),
        }
    }

    pub fn list_recent_quizzes(&self, limit: usize) -> Result<Vec<StoredQuiz>> {
        let mut stmt = self.conn.prepare(
            "SELECT q.id, c.slug, c.title, c.skill_domain, q.question_type,
                    q.prompt, q.options_json, q.correct_index, q.explanation, q.xp_reward
             FROM quizzes q
             JOIN concepts c ON c.id = q.concept_id
             ORDER BY c.learned_at DESC
             LIMIT ?1",
        )?;

        let rows = stmt.query_map(params![limit as i64], |row| {
            let options_raw: String = row.get(6)?;
            let options: Vec<String> = serde_json::from_str(&options_raw).unwrap_or_default();
            Ok(StoredQuiz {
                id: row.get(0)?,
                concept_slug: row.get(1)?,
                concept_title: row.get(2)?,
                skill_domain: row.get(3)?,
                question_type: row.get(4)?,
                prompt: row.get(5)?,
                options,
                correct_index: row.get::<_, i64>(7)? as usize,
                explanation: row.get(8)?,
                xp_reward: row.get(9)?,
            })
        })?;

        let mut list = Vec::new();
        for r in rows {
            list.push(r?);
        }
        Ok(list)
    }

    pub fn search_concepts(&self, query: &str, limit: usize) -> Result<Vec<SearchHit>> {
        self.search_concepts_filtered(query, None, limit)
    }

    pub fn search_concepts_filtered(
        &self,
        query: &str,
        tag_filter: Option<&str>,
        limit: usize,
    ) -> Result<Vec<SearchHit>> {
        let combined_q = match tag_filter {
            Some(tag) if !tag.trim().is_empty() => format!("{query} {tag}"),
            _ => query.to_string(),
        };
        let cleaned = combined_q
            .split(|c: char| !c.is_alphanumeric() && c != '_' && c != '-')
            .filter(|w| w.len() >= 2)
            .take(12)
            .map(|w| format!("\"{}\"", w.replace('"', "")))
            .collect::<Vec<_>>()
            .join(" OR ");
        if cleaned.is_empty() {
            return Ok(Vec::new());
        }

        let mut stmt = self.conn.prepare(
            "SELECT c.slug, c.title, c.skill_domain, c.tldr, c.wiki_path, c.tags_json, c.category
             FROM concepts_fts f
             JOIN concepts c ON c.slug = f.slug
             WHERE concepts_fts MATCH ?1
             ORDER BY bm25(concepts_fts)
             LIMIT ?2",
        )?;

        let fetch_limit = if tag_filter.is_some() {
            (limit * 3) as i64
        } else {
            limit as i64
        };
        let rows = stmt.query_map(params![cleaned, fetch_limit], |row| {
            Ok((
                SearchHit {
                    slug: row.get(0)?,
                    title: row.get(1)?,
                    skill_domain: row.get(2)?,
                    tldr: row.get(3)?,
                    wiki_path: row.get(4)?,
                },
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
            ))
        })?;

        let mut hits = Vec::new();
        for row in rows {
            let (hit, tags_json, category) = row?;
            if let Some(tag) = tag_filter {
                let needle = tag.to_ascii_lowercase();
                if !tags_json.to_ascii_lowercase().contains(&needle)
                    && !category.to_ascii_lowercase().contains(&needle)
                    && !hit.skill_domain.to_ascii_lowercase().contains(&needle)
                {
                    continue;
                }
            }
            hits.push(hit);
            if hits.len() >= limit {
                break;
            }
        }
        Ok(hits)
    }

    pub fn upcoming_reviews(&self, within_days: i64) -> Result<Vec<ReviewItem>> {
        let cutoff = (Utc::now() + Duration::days(within_days)).to_rfc3339();
        let mut stmt = self.conn.prepare(
            "SELECT c.slug, c.title, c.skill_domain, c.tldr, c.mermaid_diagram,
                    f.due_at, f.reps, c.wiki_path
             FROM fsrs_cards f
             JOIN concepts c ON c.id = f.concept_id
             WHERE f.due_at <= ?1
             ORDER BY f.due_at ASC
             LIMIT 20",
        )?;

        let rows = stmt.query_map(params![cutoff], |row| {
            Ok(ReviewItem {
                concept_slug: row.get(0)?,
                title: row.get(1)?,
                skill_domain: row.get(2)?,
                tldr: row.get(3)?,
                mermaid_diagram: row.get(4)?,
                due_at: row.get(5)?,
                reps: row.get(6)?,
                wiki_path: row.get(7)?,
            })
        })?;

        let mut list = Vec::new();
        for item in rows {
            list.push(item?);
        }
        Ok(list)
    }

    /// Grades an active-recall review with FSRS, updates due date (3d -> 7d -> 21d),
    /// and awards XP + updates streak.
    pub fn submit_review(&mut self, concept_slug: &str, rating: ReviewRating) -> Result<FsrsState> {
        let (concept_id, skill_domain, stability, difficulty, reps, lapses, state, due_raw): (
            String,
            String,
            f64,
            f64,
            i64,
            i64,
            String,
            String,
        ) = self
            .conn
            .query_row(
                "SELECT c.id, c.skill_domain, f.stability, f.difficulty, f.reps, f.lapses, f.state, f.due_at
                 FROM concepts c
                 JOIN fsrs_cards f ON f.concept_id = c.id
                 WHERE c.slug = ?1",
                params![concept_slug],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                        r.get(7)?,
                    ))
                },
            )
            .with_context(|| format!("concept '{concept_slug}' not found for review"))?;

        let now = Utc::now();
        let due_at = DateTime::parse_from_rfc3339(&due_raw)
            .map(|dt| dt.with_timezone(&Utc))
            .unwrap_or(now);

        let current = FsrsState {
            stability,
            difficulty,
            reps,
            lapses,
            state,
            due_at,
        };
        let next = schedule_next_review(&current, rating, now);

        self.conn.execute(
            "UPDATE fsrs_cards
             SET stability = ?1, difficulty = ?2, reps = ?3, lapses = ?4, state = ?5, due_at = ?6, last_review_at = ?7
             WHERE concept_id = ?8",
            params![
                next.stability,
                next.difficulty,
                next.reps,
                next.lapses,
                next.state,
                next.due_at.to_rfc3339(),
                now.to_rfc3339(),
                concept_id,
            ],
        )?;

        let xp = match rating {
            ReviewRating::Again => 10,
            ReviewRating::Hard => 25,
            ReviewRating::Good => 40,
            ReviewRating::Easy => 50,
        };
        self.award_xp(xp, Some(&skill_domain), false)?;
        self.light_flame(FlameAction::FsrsRecall)?;
        Ok(next)
    }

    pub fn award_xp(
        &self,
        xp: i64,
        skill_domain: Option<&str>,
        increment_stage: bool,
    ) -> Result<DailyQuestState> {
        let today = Utc::now().format("%Y-%m-%d").to_string();
        let yesterday = (Utc::now() - Duration::days(1))
            .format("%Y-%m-%d")
            .to_string();

        let prev_streak: i64 = self
            .conn
            .query_row(
                "SELECT streak_count FROM daily_quests WHERE date = ?1",
                params![yesterday],
                |r| r.get(0),
            )
            .unwrap_or(0);

        let existing: Option<(i64, i64, i64)> = self
            .conn
            .query_row(
                "SELECT xp_earned, streak_count, completed_stages FROM daily_quests WHERE date = ?1",
                params![today],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .ok();

        let (new_xp, new_streak, new_stages) = match existing {
            Some((cur_xp, cur_streak, cur_stages)) => {
                let stages = if increment_stage {
                    (cur_stages + 1).min(3)
                } else {
                    cur_stages
                };
                (cur_xp + xp, cur_streak.max(1), stages)
            }
            None => {
                let stages = if increment_stage { 1 } else { 0 };
                (xp, prev_streak + 1, stages)
            }
        };

        self.conn.execute(
            "INSERT INTO daily_quests (date, xp_earned, streak_count, completed_stages)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(date) DO UPDATE SET
                xp_earned = excluded.xp_earned,
                streak_count = excluded.streak_count,
                completed_stages = excluded.completed_stages",
            params![today, new_xp, new_streak, new_stages],
        )?;

        if let Some(domain) = skill_domain {
            self.conn.execute(
                "INSERT INTO domain_xp (skill_domain, xp) VALUES (?1, ?2)
                 ON CONFLICT(skill_domain) DO UPDATE SET xp = xp + excluded.xp",
                params![domain, xp],
            )?;
        }

        Ok(DailyQuestState {
            date: today,
            xp_earned: new_xp,
            streak_count: new_streak,
            completed_stages: new_stages,
        })
    }

    pub fn skill_tree(&self) -> Result<Vec<SkillLevel>> {
        let domains = [
            "ai_workflow",
            "system_design",
            "dsa_algorithms",
            "reverse_eng",
            "rust_systems",
            "frontend_craft",
        ];

        let mut tree = Vec::new();
        for domain in domains {
            let xp: i64 = self
                .conn
                .query_row(
                    "SELECT COALESCE(xp, 0) FROM domain_xp WHERE skill_domain = ?1",
                    params![domain],
                    |r| r.get(0),
                )
                .unwrap_or(0);
            let count: i64 = self
                .conn
                .query_row(
                    "SELECT COUNT(1) FROM concepts WHERE skill_domain = ?1",
                    params![domain],
                    |r| r.get(0),
                )
                .unwrap_or(0);
            tree.push(skill_level_from_xp(domain, xp, count));
        }
        Ok(tree)
    }

    /// Checks project-hint cooldowns (max 3/day and 14-day per-concept cooldown).
    pub fn can_emit_project_hint(&self, concept_slug: &str, max_per_day: i64) -> Result<bool> {
        let day_ago = (Utc::now() - Duration::hours(24)).to_rfc3339();
        let today_count: i64 = self.conn.query_row(
            "SELECT COUNT(1) FROM project_hints WHERE shown_at >= ?1",
            params![day_ago],
            |r| r.get(0),
        )?;
        if today_count >= max_per_day {
            return Ok(false);
        }

        let fortnight_ago = (Utc::now() - Duration::days(14)).to_rfc3339();
        let recent_same: i64 = self.conn.query_row(
            "SELECT COUNT(1)
             FROM project_hints h
             JOIN concepts c ON c.id = h.concept_id
             WHERE c.slug = ?1 AND h.shown_at >= ?2",
            params![concept_slug, fortnight_ago],
            |r| r.get(0),
        )?;
        Ok(recent_same == 0)
    }

    pub fn record_project_hint(
        &self,
        project_name: &str,
        file_context: &str,
        concept_slug: &str,
        similarity_score: f64,
    ) -> Result<String> {
        let concept_id: String = self
            .conn
            .query_row(
                "SELECT id FROM concepts WHERE slug = ?1",
                params![concept_slug],
                |r| r.get(0),
            )
            .map_err(|_| anyhow!("concept '{concept_slug}' not found"))?;

        let id = Uuid::new_v4().to_string();
        self.conn.execute(
            "INSERT INTO project_hints (id, project_name, file_context, concept_id, similarity_score, user_feedback, shown_at)
             VALUES (?1, ?2, ?3, ?4, ?5, NULL, ?6)",
            params![
                id,
                project_name,
                file_context,
                concept_id,
                similarity_score,
                Utc::now().to_rfc3339(),
            ],
        )?;
        Ok(id)
    }

    pub fn rate_project_hint(&self, hint_id: &str, feedback: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE project_hints SET user_feedback = ?1 WHERE id = ?2",
            params![feedback, hint_id],
        )?;

        if feedback == "helpful" {
            let domain: Option<String> = self
                .conn
                .query_row(
                    "SELECT c.skill_domain
                     FROM project_hints h
                     JOIN concepts c ON c.id = h.concept_id
                     WHERE h.id = ?1",
                    params![hint_id],
                    |r| r.get(0),
                )
                .ok();
            self.award_xp(30, domain.as_deref(), false)?;
        }
        Ok(())
    }

    pub fn recent_project_hints(&self, limit: usize) -> Result<Vec<ProjectHintRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT h.id, h.project_name, h.file_context, c.slug, c.title, c.tldr,
                    c.wiki_path, h.similarity_score, h.user_feedback, h.shown_at
             FROM project_hints h
             JOIN concepts c ON c.id = h.concept_id
             ORDER BY h.shown_at DESC
             LIMIT ?1",
        )?;

        let rows = stmt.query_map(params![limit as i64], |r| {
            Ok(ProjectHintRecord {
                id: r.get(0)?,
                project_name: r.get(1)?,
                file_context: r.get(2)?,
                concept_slug: r.get(3)?,
                concept_title: r.get(4)?,
                concept_tldr: r.get(5)?,
                wiki_path: r.get(6)?,
                similarity_score: r.get(7)?,
                user_feedback: r.get(8)?,
                shown_at: r.get(9)?,
            })
        })?;

        let mut list = Vec::new();
        for item in rows {
            list.push(item?);
        }
        Ok(list)
    }

    pub fn record_telemetry(&self, rec: &TelemetryRecord) -> Result<()> {
        self.conn.execute(
            "INSERT INTO telemetry_runs (
                id, recorded_at, provider, model, task_kind, decision,
                latency_ms, ram_before_pct, ram_after_pct, ollama_rss_mb,
                cpu_before_pct, memory_pressure, overloaded
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                rec.id,
                rec.recorded_at.to_rfc3339(),
                rec.provider,
                rec.model,
                rec.task_kind,
                rec.decision,
                rec.latency_ms as i64,
                rec.ram_before_pct,
                rec.ram_after_pct,
                rec.ollama_rss_mb,
                rec.cpu_before_pct,
                rec.memory_pressure,
                if rec.overloaded { 1 } else { 0 },
            ],
        )?;
        Ok(())
    }

    pub fn telemetry_summary(&self, days: i64) -> Result<TelemetrySummary> {
        let since: DateTime<Utc> = Utc::now() - Duration::days(days);
        let since_str = since.to_rfc3339();

        let total_runs: i64 = self.conn.query_row(
            "SELECT COUNT(1) FROM telemetry_runs WHERE recorded_at >= ?1",
            params![since_str],
            |r| r.get(0),
        )?;
        let local_runs: i64 = self.conn.query_row(
            "SELECT COUNT(1) FROM telemetry_runs WHERE recorded_at >= ?1 AND provider = 'ollama'",
            params![since_str],
            |r| r.get(0),
        )?;
        let cloud_runs: i64 = self.conn.query_row(
            "SELECT COUNT(1) FROM telemetry_runs WHERE recorded_at >= ?1 AND provider = 'gemini'",
            params![since_str],
            |r| r.get(0),
        )?;
        let overloaded_events: i64 = self.conn.query_row(
            "SELECT COUNT(1) FROM telemetry_runs WHERE recorded_at >= ?1 AND overloaded = 1",
            params![since_str],
            |r| r.get(0),
        )?;
        let peak_ollama_rss_mb: f64 = self.conn.query_row(
            "SELECT COALESCE(MAX(ollama_rss_mb), 0.0) FROM telemetry_runs WHERE recorded_at >= ?1",
            params![since_str],
            |r| r.get(0),
        )?;
        let avg_local_latency_ms: f64 = self.conn.query_row(
            "SELECT COALESCE(AVG(latency_ms), 0.0) FROM telemetry_runs WHERE recorded_at >= ?1 AND provider = 'ollama'",
            params![since_str],
            |r| r.get(0),
        )?;

        Ok(TelemetrySummary {
            total_runs,
            local_runs,
            cloud_runs,
            overloaded_events,
            peak_ollama_rss_mb,
            avg_local_latency_ms,
        })
    }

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

    pub fn recent_slop_blocks(&self, limit: usize) -> Result<Vec<SlopBlockedRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, source_name, title, url_or_path, signal_score, reasons_json, blocked_at
             FROM slop_log
             ORDER BY blocked_at DESC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            let raw: String = row.get(5)?;
            let reasons: Vec<String> = serde_json::from_str(&raw).unwrap_or_default();
            Ok(SlopBlockedRecord {
                id: row.get(0)?,
                source_name: row.get(1)?,
                title: row.get(2)?,
                url_or_path: row.get(3)?,
                signal_score: row.get::<_, i64>(4)?.clamp(0, 100) as u8,
                reasons,
                blocked_at: row.get(6)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use learnforge_core::{ProjectHook, QuizDraft, SkillDomain, SourceKind};

    #[test]
    fn saves_searches_reviews_and_tracks_project_hint_cooldown() {
        let mut store = Store::open_in_memory().unwrap();
        let item = RawItem {
            id: "item-1".into(),
            source_id: "yt-ibm".into(),
            source_name: "IBM Technology".into(),
            kind: SourceKind::YoutubeChannel,
            skill_domain: SkillDomain::SystemDesign,
            title: "Outbox Pattern Explained".into(),
            url_or_path: "https://youtube.com/watch?v=abc".into(),
            content: "Transactional outbox prevents dual writes.".into(),
            content_hash: "hash-123".into(),
            duration_secs: Some(3720),
            is_private: false,
            fetched_at: Utc::now(),
        };
        let concept = SynthesizedConcept {
            slug: "outbox-pattern".into(),
            title: "Transactional Outbox Pattern".into(),
            skill_domain: SkillDomain::SystemDesign,
            category: "system_design".into(),
            difficulty: "intermediate".into(),
            signal_score: 91,
            slop_flags: vec![],
            tldr: "Avoid dual-write bugs between DB and message broker.".into(),
            mental_model: "Write domain row and event row in one ACID transaction.".into(),
            mermaid_diagram: "flowchart LR\n  App --> DB[(DB + Outbox)]\n  Relay --> Broker".into(),
            key_takeaways: vec!["Single ACID transaction".into()],
            real_world_cases: vec![RealWorldCase {
                company_or_system: "Stripe / Payment Webhooks".into(),
                problem: "Payment succeeded in DB but webhook crashed before sending.".into(),
                how_concept_solves_it:
                    "Outbox table written in same transaction guarantees delivery.".into(),
                interview_pitch:
                    "Transactional Outbox removes the dual-write race between Postgres and Kafka."
                        .into(),
            }],
            project_hooks: vec![ProjectHook {
                project: "gradland".into(),
                idea: "Use outbox for async email notifications".into(),
            }],
            highlight_start_secs: Some(120),
            highlight_reason: Some("Core dual-write failure diagram".into()),
            tags: vec!["system-design".into(), "distributed".into()],
            related_topics: vec!["idempotency".into()],
            quizzes: vec![QuizDraft {
                question_type: "scenario".into(),
                prompt: "Why does writing to DB then publishing to Kafka fail?".into(),
                options: vec!["Dual-write crash window".into(), "Kafka is slow".into()],
                correct_index: 0,
                explanation: "App can crash after DB commit before broker publish.".into(),
                xp_reward: 50,
            }],
        };

        store
            .save_concept(&item, &concept, "topics/outbox-pattern.md", None)
            .unwrap();
        assert!(store.has_item_hash("hash-123").unwrap());

        let hits = store.search_concepts("outbox dual", 5).unwrap();
        assert_eq!(hits.len(), 1);

        // Submit FSRS review and verify XP + next schedule
        let next = store
            .submit_review("outbox-pattern", ReviewRating::Good)
            .unwrap();
        assert_eq!(next.reps, 1);
        assert!(store.status_summary().unwrap().total_xp >= 40);

        // Project hint cooldown
        assert!(store.can_emit_project_hint("outbox-pattern", 3).unwrap());
        let hint_id = store
            .record_project_hint("gradland", "src/queue.ts", "outbox-pattern", 0.88)
            .unwrap();
        assert!(!store.can_emit_project_hint("outbox-pattern", 3).unwrap());
        store.rate_project_hint(&hint_id, "helpful").unwrap();
        assert!(store.status_summary().unwrap().total_xp >= 70);
    }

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
}
