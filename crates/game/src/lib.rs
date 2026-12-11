use chrono::{DateTime, Duration, NaiveDate, Utc};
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

/// XP awarded when a concept is checked off as applied in an active repo.
pub const BUILDER_APPLY_XP: i64 = 40;

/// Maximum streak freezes a learner can bank (busy-shift protection).
pub const MAX_STREAK_FREEZES: u8 = 2;

/// Concrete 5-minute actions that light the Daily Learning Flame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlameAction {
    /// One FSRS active-recall card graded.
    FsrsRecall,
    /// One Frontier Concept Quiz answered.
    FrontierQuiz,
    /// One "Applied to Repo" check-off.
    AppliedToRepo,
}

/// Daily Learning Flame streak + freeze inventory (Duolingo-style).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct LearningStreak {
    pub current_streak: i64,
    pub freezes_available: u8,
    /// Last calendar day the flame was lit (`YYYY-MM-DD`).
    pub last_active_date: Option<String>,
    pub flame_lit_today: bool,
}

fn parse_day(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
}

fn format_day(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

/// Awards +1 freeze at each 7-day milestone, capped at [`MAX_STREAK_FREEZES`].
pub fn grant_freeze_for_milestone(streak_days: i64, freezes: u8) -> u8 {
    if streak_days > 0 && streak_days % 7 == 0 {
        freezes.saturating_add(1).min(MAX_STREAK_FREEZES)
    } else {
        freezes.min(MAX_STREAK_FREEZES)
    }
}

/// Resolves missed calendar days before lighting today's flame.
/// Consumes one freeze per missed day (max 2 banked). If freezes cannot
/// cover the gap, the streak resets to 0.
pub fn resolve_streak_gap(streak: &LearningStreak, today: NaiveDate) -> LearningStreak {
    let Some(last_s) = streak.last_active_date.as_deref() else {
        return LearningStreak {
            flame_lit_today: false,
            ..streak.clone()
        };
    };
    let Some(last) = parse_day(last_s) else {
        return LearningStreak {
            current_streak: 0,
            freezes_available: streak.freezes_available.min(MAX_STREAK_FREEZES),
            last_active_date: None,
            flame_lit_today: false,
        };
    };

    if last == today {
        return LearningStreak {
            flame_lit_today: true,
            ..streak.clone()
        };
    }

    let gap = (today - last).num_days();
    if gap <= 1 {
        // Consecutive or same-day already handled; yesterday → ready to extend.
        return LearningStreak {
            flame_lit_today: false,
            last_active_date: Some(last_s.to_string()),
            ..streak.clone()
        };
    }

    // `as u8` would wrap for gaps >= 257 days and could "cover" a long absence
    // with zero freezes; saturate instead.
    let missed = u8::try_from(gap - 1).unwrap_or(u8::MAX);
    if missed <= streak.freezes_available {
        LearningStreak {
            current_streak: streak.current_streak,
            freezes_available: streak.freezes_available - missed,
            last_active_date: Some(format_day(today - Duration::days(1))),
            flame_lit_today: false,
        }
    } else {
        LearningStreak {
            current_streak: 0,
            freezes_available: streak.freezes_available,
            last_active_date: None,
            flame_lit_today: false,
        }
    }
}

/// Lights the Daily Learning Flame after a concrete 5-minute action.
/// Idempotent for the same calendar day. Grants a freeze at 7-day milestones.
pub fn light_daily_flame(
    streak: &LearningStreak,
    today: NaiveDate,
    _action: FlameAction,
) -> LearningStreak {
    let resolved = resolve_streak_gap(streak, today);
    if resolved.flame_lit_today {
        return resolved;
    }

    let next_streak = if resolved.last_active_date.is_some() {
        resolved.current_streak + 1
    } else {
        1
    };
    let freezes = grant_freeze_for_milestone(next_streak, resolved.freezes_available);

    LearningStreak {
        current_streak: next_streak,
        freezes_available: freezes,
        last_active_date: Some(format_day(today)),
        flame_lit_today: true,
    }
}

/// Builder XP for applying a concept to an active repo (+40).
pub fn award_builder_xp(current_xp: i64) -> i64 {
    current_xp + BUILDER_APPLY_XP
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

    #[test]
    fn lights_flame_and_extends_streak() {
        let day0 = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let day1 = NaiveDate::from_ymd_opt(2026, 12, 2).unwrap();

        let s0 = light_daily_flame(&LearningStreak::default(), day0, FlameAction::FsrsRecall);
        assert_eq!(s0.current_streak, 1);
        assert!(s0.flame_lit_today);
        assert_eq!(s0.freezes_available, 0);

        // Same day is idempotent.
        let again = light_daily_flame(&s0, day0, FlameAction::FrontierQuiz);
        assert_eq!(again.current_streak, 1);

        let s1 = light_daily_flame(
            &LearningStreak {
                flame_lit_today: false,
                ..s0.clone()
            },
            day1,
            FlameAction::AppliedToRepo,
        );
        assert_eq!(s1.current_streak, 2);
        assert!(s1.flame_lit_today);
    }

    #[test]
    fn grants_freeze_at_7_day_milestone_capped_at_two() {
        assert_eq!(grant_freeze_for_milestone(7, 0), 1);
        assert_eq!(grant_freeze_for_milestone(14, 1), 2);
        assert_eq!(grant_freeze_for_milestone(21, 2), 2); // capped
        assert_eq!(grant_freeze_for_milestone(6, 0), 0);
        assert_eq!(grant_freeze_for_milestone(0, 0), 0);

        let mut streak = LearningStreak::default();
        let start = NaiveDate::from_ymd_opt(2026, 11, 1).unwrap();
        for offset in 0..7 {
            let day = start + Duration::days(offset);
            streak = light_daily_flame(
                &LearningStreak {
                    flame_lit_today: false,
                    ..streak
                },
                day,
                FlameAction::FsrsRecall,
            );
        }
        assert_eq!(streak.current_streak, 7);
        assert_eq!(streak.freezes_available, 1);
    }

    #[test]
    fn streak_freeze_covers_missed_day_then_resets_when_exhausted() {
        let mut streak = LearningStreak {
            current_streak: 10,
            freezes_available: 1,
            last_active_date: Some("2026-12-01".into()),
            flame_lit_today: false,
        };

        // Miss Dec 2; light on Dec 3 → consume 1 freeze, keep streak, then +1.
        let day = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
        streak = light_daily_flame(&streak, day, FlameAction::FrontierQuiz);
        assert_eq!(streak.current_streak, 11);
        assert_eq!(streak.freezes_available, 0);
        assert!(streak.flame_lit_today);

        // Miss two days with 0 freezes → streak resets, then lights as day 1.
        streak.flame_lit_today = false;
        let broken = light_daily_flame(
            &streak,
            NaiveDate::from_ymd_opt(2026, 12, 6).unwrap(),
            FlameAction::FsrsRecall,
        );
        assert_eq!(broken.current_streak, 1);
        assert_eq!(broken.freezes_available, 0);
    }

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

    #[test]
    fn awards_builder_xp_for_repo_apply() {
        assert_eq!(BUILDER_APPLY_XP, 40);
        assert_eq!(award_builder_xp(410), 450);
        assert_eq!(award_builder_xp(0), 40);
    }
}
