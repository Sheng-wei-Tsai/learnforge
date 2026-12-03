use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

/// Review rating aligned with FSRS active-recall grading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewRating {
    Again,
    Hard,
    Good,
    Easy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FsrsState {
    pub stability: f64,
    pub difficulty: f64,
    pub reps: i64,
    pub lapses: i64,
    pub state: String,
    pub due_at: DateTime<Utc>,
}

/// Computes the next FSRS-calibrated review schedule honoring the user's
/// Day 1 -> Day 3 -> Day 7 -> Day 21+ learning cadence.
pub fn schedule_next_review(
    current: &FsrsState,
    rating: ReviewRating,
    now: DateTime<Utc>,
) -> FsrsState {
    let mut stability = current.stability.max(1.0);
    let mut difficulty = current.difficulty.clamp(1.0, 10.0);
    let mut reps = current.reps;
    let mut lapses = current.lapses;

    let (next_days, next_state) = match rating {
        ReviewRating::Again => {
            lapses += 1;
            reps = 0;
            difficulty = (difficulty + 1.0).min(10.0);
            stability = 1.0;
            (1, "relearning")
        }
        ReviewRating::Hard => {
            reps += 1;
            difficulty = (difficulty + 0.4).min(10.0);
            let days = if reps <= 1 {
                2.0
            } else {
                (stability * 1.3).clamp(2.0, 14.0)
            };
            stability = days;
            (days.round() as i64, "review")
        }
        ReviewRating::Good => {
            reps += 1;
            difficulty = (difficulty - 0.15).max(1.0);
            // Default milestones: rep 1 -> Day 3, rep 2 -> Day 7, rep 3 -> Day 21, then 2.5x
            let days = match reps {
                1 => 3.0,
                2 => 7.0,
                3 => 21.0,
                _ => (stability * 2.4).min(180.0),
            };
            stability = days;
            (days.round() as i64, "review")
        }
        ReviewRating::Easy => {
            reps += 1;
            difficulty = (difficulty - 0.5).max(1.0);
            let days = match reps {
                1 => 7.0,
                2 => 14.0,
                _ => (stability * 3.0).min(240.0),
            };
            stability = days;
            (days.round() as i64, "review")
        }
    };

    FsrsState {
        stability,
        difficulty,
        reps,
        lapses,
        state: next_state.to_string(),
        due_at: now + Duration::days(next_days),
    }
}

/// Computes XP awarded for a review or quiz action with combo bonus.
pub fn compute_xp(base_xp: i64, combo: i64) -> i64 {
    let clamped_combo = combo.clamp(0, 5);
    base_xp + (clamped_combo * 10)
}

/// Computes skill level and progress percentage from domain XP (200 XP per level).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillLevel {
    pub domain: String,
    pub label: String,
    pub xp: i64,
    pub level: i64,
    pub progress_pct: u8,
    pub concepts_count: i64,
}

pub fn skill_level_from_xp(domain: &str, xp: i64, concepts_count: i64) -> SkillLevel {
    let per_level = 200;
    let level = (xp / per_level) + 1;
    let progress_pct = (((xp % per_level) as f64 / per_level as f64) * 100.0).round() as u8;
    let label = match domain {
        "ai_workflow" => "AI Engineering & Workflows",
        "system_design" => "System Design & Distributed",
        "dsa_algorithms" => "DSA & Algorithms (Real Cases)",
        "reverse_eng" => "Reverse Engineering & Internals",
        "rust_systems" => "Rust & Native Systems",
        "frontend_craft" => "Frontend / UI Craft",
        _ => domain,
    }
    .to_string();

    SkillLevel {
        domain: domain.to_string(),
        label,
        xp,
        level,
        progress_pct,
        concepts_count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_3_7_21_cadence_on_good_ratings() {
        let now = Utc::now();
        let initial = FsrsState {
            stability: 3.0,
            difficulty: 5.0,
            reps: 0,
            lapses: 0,
            state: "new".into(),
            due_at: now,
        };

        let r1 = schedule_next_review(&initial, ReviewRating::Good, now);
        assert_eq!((r1.due_at - now).num_days(), 3);

        let r2 = schedule_next_review(&r1, ReviewRating::Good, now);
        assert_eq!((r2.due_at - now).num_days(), 7);

        let r3 = schedule_next_review(&r2, ReviewRating::Good, now);
        assert_eq!((r3.due_at - now).num_days(), 21);

        let relapse = schedule_next_review(&r3, ReviewRating::Again, now);
        assert_eq!((relapse.due_at - now).num_days(), 1);
        assert_eq!(relapse.lapses, 1);
    }

    #[test]
    fn computes_skill_levels_and_combo_xp() {
        assert_eq!(compute_xp(50, 3), 80);
        let lvl = skill_level_from_xp("system_design", 250, 4);
        assert_eq!(lvl.level, 2);
        assert_eq!(lvl.progress_pct, 25);
    }
}
