use anyhow::{Context, Result, anyhow};
use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoursesFile {
    pub courses: Vec<CourseTrack>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseTrack {
    pub id: String,
    pub platform: String,
    pub title: String,
    pub skill_domain: String,
    pub completed_lessons: u32,
    pub total_lessons: u32,
    pub resume_url: String,
    #[serde(default)]
    pub last_lesson: Option<String>,
    #[serde(default)]
    pub last_studied_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseProgressView {
    pub id: String,
    pub platform: String,
    pub title: String,
    pub skill_domain: String,
    pub completed_lessons: u32,
    pub total_lessons: u32,
    pub progress_pct: u8,
    pub resume_url: String,
    pub last_lesson: Option<String>,
    pub last_studied_at: Option<String>,
    pub stale_days: Option<i64>,
    pub nudge: Option<String>,
}

impl CoursesFile {
    pub fn load(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read courses config at {}", path.display()))?;
        toml::from_str(&raw).with_context(|| format!("invalid TOML in {}", path.display()))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let out = toml::to_string_pretty(self)?;
        std::fs::write(path, out)
            .with_context(|| format!("failed to save courses config at {}", path.display()))
    }

    pub fn views(&self) -> Vec<CourseProgressView> {
        let today = Utc::now().date_naive();
        self.courses
            .iter()
            .map(|c| {
                let pct = if c.total_lessons == 0 {
                    0
                } else {
                    (((c.completed_lessons.min(c.total_lessons) as f64) / (c.total_lessons as f64))
                        * 100.0)
                        .round() as u8
                };
                let stale_days = c.last_studied_at.as_deref().and_then(|d| {
                    NaiveDate::parse_from_str(d, "%Y-%m-%d")
                        .ok()
                        .map(|parsed| (today - parsed).num_days().max(0))
                });
                let nudge = match stale_days {
                    Some(days) if days >= 5 && pct < 100 => Some(format!(
                        "已 {days} 天未進度更新 — 回顧上一節 2 分鐘即可無痛接續"
                    )),
                    None if c.completed_lessons == 0 => {
                        Some("尚未開始記錄 — 看完一堂課用 Bookmarklet 或 CLI 一鍵打卡".into())
                    }
                    _ => None,
                };
                CourseProgressView {
                    id: c.id.clone(),
                    platform: c.platform.clone(),
                    title: c.title.clone(),
                    skill_domain: c.skill_domain.clone(),
                    completed_lessons: c.completed_lessons,
                    total_lessons: c.total_lessons,
                    progress_pct: pct,
                    resume_url: c.resume_url.clone(),
                    last_lesson: c.last_lesson.clone(),
                    last_studied_at: c.last_studied_at.clone(),
                    stale_days,
                    nudge,
                }
            })
            .collect()
    }
}

/// Logs a completed video lesson, updates progress + resume URL, and optionally
/// writes a Feynman takeaway note into `~/workspace/brain/raw/` for Day 3/7 review.
pub fn log_course_lesson(
    courses_path: &Path,
    brain_dir: &Path,
    course_id: &str,
    lesson_title: &str,
    url: Option<&str>,
    note: Option<&str>,
) -> Result<CourseTrack> {
    let mut file = CoursesFile::load(courses_path)?;
    let today = Utc::now().format("%Y-%m-%d").to_string();

    let course = file
        .courses
        .iter_mut()
        .find(|c| c.id.eq_ignore_ascii_case(course_id))
        .ok_or_else(|| {
            anyhow!(
                "course id '{course_id}' not found in {}",
                courses_path.display()
            )
        })?;

    course.completed_lessons = (course.completed_lessons + 1).min(course.total_lessons.max(1));
    course.last_lesson = Some(lesson_title.to_string());
    course.last_studied_at = Some(today.clone());
    if let Some(u) = url
        && !u.trim().is_empty()
    {
        course.resume_url = u.trim().to_string();
    }
    let updated = course.clone();
    file.save(courses_path)?;

    if let Some(takeaway) = note
        && !takeaway.trim().is_empty()
    {
        let raw_dir = brain_dir.join("raw");
        std::fs::create_dir_all(&raw_dir)?;
        let slug: String = lesson_title
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .take(40)
            .collect();
        let file_path = raw_dir.join(format!(
            "{}-{}-{}.md",
            today,
            updated.id,
            slug.trim_matches('-')
        ));
        let body = format!(
            "# {} — {}\n\n- Platform: {}\n- URL: {}\n- Date: {}\n\n## My Feynman Takeaway\n\n{}\n",
            updated.platform,
            lesson_title,
            updated.platform,
            updated.resume_url,
            today,
            takeaway.trim()
        );
        std::fs::write(file_path, body)?;
    }

    Ok(updated)
}

pub fn infer_course_id_from_url(url: &str) -> &'static str {
    let lower = url.to_ascii_lowercase();
    if lower.contains("frontendmasters") || lower.contains("master.dev") {
        "frontendmasters"
    } else if lower.contains("boot.dev") {
        "bootdev"
    } else if lower.contains("jsmastery") {
        "jsmastery"
    } else if lower.contains("scrimba") {
        "scrimba"
    } else if lower.contains("zerotomastery") {
        "ztm"
    } else if lower.contains("lowlevel.academy") {
        "lowlevel"
    } else if lower.contains("codinggopher") {
        "codinggopher"
    } else if lower.contains("designcourse") {
        "designcourse"
    } else {
        "frontendmasters"
    }
}
