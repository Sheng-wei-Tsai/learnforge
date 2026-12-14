use chrono::{Datelike, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Privacy-safe aggregate summary of ~/job-search scores and funnel.csv.
/// Never exposes personal contact info, resume text, or private company notes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobHuntSummary {
    pub resume_score: Option<i64>,
    pub linkedin_score: Option<i64>,
    pub github_score: Option<i64>,
    pub market_postings: i64,
    pub total_applied: usize,
    pub applied_this_week: usize,
    pub weekly_target: usize,
    pub active_applications: usize,
    pub interviews: usize,
    pub offers: usize,
    pub followups_due: usize,
    /// Applications still at 已投遞. 無回應 is closed and is not counted here.
    #[serde(default)]
    pub awaiting_reply: usize,
    /// Brisbane Monday of the week used for `applied_this_week` (`YYYY-MM-DD`).
    #[serde(default)]
    pub week_start: String,
    /// Non-flagged vault notes for the private desktop list. Empty for funnel.csv.
    #[serde(default)]
    pub applications: Vec<ApplicationRow>,
    /// Suspected scams, kept out of pipeline counts and actions.
    #[serde(default)]
    pub flagged: Vec<ApplicationRow>,
    /// Roles from the Career shortlist alias. Empty until that file is present.
    #[serde(default)]
    pub shortlist: Vec<ShortlistRole>,
    /// Career document aliases that exist (symlink or file).
    #[serde(default)]
    pub career_docs: Vec<String>,
    pub next_action: String,
    /// True when the vault applications folder or funnel.csv exists.
    /// False means the zero counts are unknown, not a real empty week.
    /// Missing on older snapshots, which were exported from a live load.
    #[serde(default = "legacy_source_present")]
    pub source_present: bool,
}

fn legacy_source_present() -> bool {
    true
}

pub fn load_job_hunt_summary(job_search_dir: &Path, weekly_target: usize) -> JobHuntSummary {
    let resume_json = read_json(job_search_dir.join("resume-score.json"));
    let linkedin_json = read_json(job_search_dir.join("linkedin-score.json"));
    let github_json = read_json(job_search_dir.join("github-score.json"));

    let resume_score = resume_json
        .as_ref()
        .and_then(|v| v.get("score"))
        .and_then(|v| v.as_i64());
    let market_postings = resume_json
        .as_ref()
        .and_then(|v| v.get("postings"))
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    let linkedin_score = linkedin_json
        .as_ref()
        .and_then(|v| v.get("score"))
        .and_then(|v| v.as_i64());
    let github_score = github_json
        .as_ref()
        .and_then(|v| v.get("score"))
        .and_then(|v| v.as_i64());

    let today = brisbane_today(Utc::now());
    // Prefer the Obsidian job-search vault (one note per application) when it is
    // present; fall back to the older funnel.csv. A missing folder is not a
    // zero week: source_present stays false and the counts are unknown.
    let vault_apps = load_vault_applications(job_search_dir);
    let funnel_path = job_search_dir.join("funnel.csv");
    let source_present = vault_apps.is_some() || funnel_path.is_file();
    let (applications, flagged) = vault_apps
        .as_ref()
        .map(|apps| split_application_rows(apps, today))
        .unwrap_or_default();
    let stats = if let Some(apps) = vault_apps {
        vault_stats(&apps, today)
    } else if source_present {
        let funnel_csv = std::fs::read_to_string(&funnel_path).unwrap_or_default();
        parse_funnel_csv(&funnel_csv, today)
    } else {
        FunnelStats::default()
    };

    let next_action = if !source_present {
        "尚未讀到求職來源。".into()
    } else if stats.followups_due > 0 {
        format!(
            "今天有 {} 筆投遞到期需 Follow-up（回信或 LinkedIn 追蹤）！",
            stats.followups_due
        )
    } else if stats.applied_this_week < weekly_target {
        let remaining = weekly_target - stats.applied_this_week;
        format!(
            "本週投遞 {}/{}：再精準投 {} 份 Brisbane / AU-Remote 職缺並用 funnel.py add 打卡！",
            stats.applied_this_week,
            weekly_target,
            remaining.min(2)
        )
    } else {
        "本週投遞目標達成！專注準備面試、刷 3/7 天 FSRS 系統設計卡並跟進回覆。".into()
    };

    JobHuntSummary {
        resume_score,
        linkedin_score,
        github_score,
        market_postings,
        total_applied: stats.total_applied,
        applied_this_week: stats.applied_this_week,
        weekly_target,
        active_applications: stats.active_applications,
        interviews: stats.interviews,
        offers: stats.offers,
        followups_due: stats.followups_due,
        awaiting_reply: stats.awaiting_reply,
        week_start: brisbane_week_start(today).format("%Y-%m-%d").to_string(),
        applications,
        flagged,
        shortlist: Vec::new(),
        career_docs: Vec::new(),
        next_action,
        source_present,
    }
}

#[derive(Default)]
struct FunnelStats {
    total_applied: usize,
    applied_this_week: usize,
    active_applications: usize,
    interviews: usize,
    offers: usize,
    followups_due: usize,
    awaiting_reply: usize,
}

/// Monday through `today` on the calendar date the caller passes.
/// `load_job_hunt_summary` passes the Brisbane civil date (UTC+10, no DST).
pub fn brisbane_today(utc: chrono::DateTime<Utc>) -> NaiveDate {
    (utc + Duration::hours(10)).date_naive()
}

pub fn brisbane_week_start(today: NaiveDate) -> NaiveDate {
    let offset = i64::from(today.weekday().num_days_from_monday());
    today - Duration::days(offset)
}

fn in_brisbane_week(date: NaiveDate, today: NaiveDate) -> bool {
    date >= brisbane_week_start(today) && date <= today
}

fn parse_funnel_csv(csv_text: &str, today: NaiveDate) -> FunnelStats {
    let mut stats = FunnelStats::default();

    let mut lines = csv_text.lines();
    let Some(header_line) = lines.next() else {
        return stats;
    };
    let headers: Vec<String> = split_csv_row(header_line)
        .into_iter()
        .map(|h| h.trim().to_ascii_lowercase())
        .collect();

    let col_idx = |name: &str| headers.iter().position(|h| h == name);
    let idx_date = col_idx("date_applied");
    let idx_stage = col_idx("stage");
    let idx_status = col_idx("status");
    let idx_followup = col_idx("follow_up");

    for raw in lines {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let cols = split_csv_row(trimmed);
        if cols.len() < 4 {
            continue;
        }
        stats.total_applied += 1;

        let get = |idx: Option<usize>| {
            idx.and_then(|i| cols.get(i))
                .map(|s| s.trim())
                .unwrap_or("")
        };

        let date_applied = NaiveDate::parse_from_str(get(idx_date), "%Y-%m-%d").ok();
        let stage = get(idx_stage).to_ascii_lowercase();
        let status = get(idx_status).to_ascii_lowercase();
        let followup = NaiveDate::parse_from_str(get(idx_followup), "%Y-%m-%d").ok();

        if let Some(d) = date_applied
            && in_brisbane_week(d, today)
        {
            stats.applied_this_week += 1;
        }
        let waiting = stage == "applied" && (status == "active" || status.is_empty());
        if waiting {
            stats.awaiting_reply += 1;
        }
        if status == "active" || status.is_empty() {
            stats.active_applications += 1;
            let explicit_due = followup.is_some_and(|f| f <= today);
            let stale_applied = waiting
                && followup.is_none()
                && date_applied.is_some_and(|d| (today - d).num_days() >= 5);
            if explicit_due || stale_applied {
                stats.followups_due += 1;
            }
        }
        if matches!(stage.as_str(), "screen" | "second" | "third" | "final") {
            stats.interviews += 1;
        }
        if stage == "offer" || matches!(status.as_str(), "offer" | "accepted") {
            stats.offers += 1;
        }
    }

    stats
}

/// Folder of application notes inside the Obsidian job-search vault.
pub const VAULT_APPLICATIONS_DIR: &str = "Applications 申請";

/// One application note's frontmatter. Company, role and free text are read
/// for local use only and never leave the machine through the aggregate
/// summary or the MCP tools.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VaultApplication {
    pub company: String,
    pub role: String,
    pub status: String,
    pub applied: Option<NaiveDate>,
    pub next: Option<NaiveDate>,
    pub skills: Vec<String>,
    pub suspected_scam: bool,
    /// Note file name only, never a path.
    pub file_name: String,
    pub resume_version: String,
}

/// Pipeline stage of a vault note, from its Chinese `status` value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultStage {
    NotApplied,
    Applied,
    Interviewing,
    Offer,
    Closed,
}

impl VaultApplication {
    pub fn stage(&self) -> VaultStage {
        match self.status.trim() {
            "待投" | "" => VaultStage::NotApplied,
            "已投遞" => VaultStage::Applied,
            "HR 電話" | "技術面試" | "最終面試" => VaultStage::Interviewing,
            "Offer" => VaultStage::Offer,
            "被拒" | "無回應" => VaultStage::Closed,
            _ => VaultStage::Closed,
        }
    }

    /// Waiting on a reply. 無回應 is closed, so it is not awaiting.
    pub fn is_awaiting_reply(&self) -> bool {
        !self.suspected_scam && self.stage() == VaultStage::Applied
    }

    /// Due when an explicit next date is today or earlier, or a waiting
    /// application has no next date and was applied at least 5 days ago.
    pub fn is_due(&self, today: NaiveDate) -> bool {
        if self.suspected_scam {
            return false;
        }
        match self.stage() {
            VaultStage::Applied | VaultStage::Interviewing => {
                if let Some(next) = self.next {
                    next <= today
                } else {
                    self.stage() == VaultStage::Applied
                        && self.applied.is_some_and(|d| (today - d).num_days() >= 5)
                }
            }
            _ => false,
        }
    }
}

/// Reads every note in `<dir>/Applications 申請/`. Returns `None` when the
/// folder does not exist (not a vault), so callers can fall back to funnel.csv.
pub fn load_vault_applications(job_search_dir: &Path) -> Option<Vec<VaultApplication>> {
    let apps_dir = job_search_dir.join(VAULT_APPLICATIONS_DIR);
    let entries = std::fs::read_dir(&apps_dir).ok()?;
    let mut apps = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let symlink = std::fs::symlink_metadata(&path)
            .map(|meta| meta.file_type().is_symlink())
            .unwrap_or(true);
        if symlink {
            continue;
        }
        let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !validate_note_file_name(file_name) {
            continue;
        }
        if let Ok(text) = std::fs::read_to_string(&path)
            && let Some(mut app) = parse_application_note(&text)
        {
            app.file_name = file_name.to_string();
            apps.push(app);
        }
    }
    Some(apps)
}

/// Parses the YAML frontmatter subset the vault uses: `key: value`,
/// `key: [a, b]` and `key:` followed by `- item` lines.
pub fn parse_application_note(text: &str) -> Option<VaultApplication> {
    let mut lines = text.lines();
    if lines.next()?.trim() != "---" {
        return None;
    }
    let mut app = VaultApplication::default();
    let mut list_key: Option<String> = None;
    for line in lines {
        if line.trim() == "---" {
            return Some(app);
        }
        if let Some(item) = line.trim_start().strip_prefix("- ")
            && list_key.as_deref() == Some("skills")
        {
            push_skill(&mut app.skills, item);
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim();
        list_key = value.is_empty().then(|| key.clone());
        match key.as_str() {
            "company" => app.company = value.to_string(),
            "role" => app.role = value.to_string(),
            "status" => app.status = value.to_string(),
            "applied" => app.applied = NaiveDate::parse_from_str(value, "%Y-%m-%d").ok(),
            "next" => app.next = NaiveDate::parse_from_str(value, "%Y-%m-%d").ok(),
            "resume_version" => app.resume_version = value.to_string(),
            "scam" => app.suspected_scam = !value.is_empty(),
            "skills" => {
                for item in value
                    .trim_start_matches('[')
                    .trim_end_matches(']')
                    .split(',')
                {
                    push_skill(&mut app.skills, item);
                }
            }
            _ => {}
        }
    }
    None // unterminated frontmatter
}

fn push_skill(skills: &mut Vec<String>, raw: &str) {
    let skill = raw.trim().trim_matches(|c| c == '"' || c == '\'').trim();
    if !skill.is_empty() && !skills.iter().any(|s| s.eq_ignore_ascii_case(skill)) {
        skills.push(skill.to_string());
    }
}

fn vault_stats(apps: &[VaultApplication], today: NaiveDate) -> FunnelStats {
    let mut stats = FunnelStats::default();
    for app in apps.iter().filter(|a| !a.suspected_scam) {
        let stage = app.stage();
        if stage == VaultStage::NotApplied {
            continue;
        }
        stats.total_applied += 1;
        if app.applied.is_some_and(|d| in_brisbane_week(d, today)) {
            stats.applied_this_week += 1;
        }
        if app.is_awaiting_reply() {
            stats.awaiting_reply += 1;
        }
        let active = matches!(stage, VaultStage::Applied | VaultStage::Interviewing);
        if active {
            stats.active_applications += 1;
            if app.is_due(today) {
                stats.followups_due += 1;
            }
        }
        if stage == VaultStage::Interviewing {
            stats.interviews += 1;
        }
        if stage == VaultStage::Offer {
            stats.offers += 1;
        }
    }
    stats
}

/// A skill to revise before an interview: aggregated across interview-stage
/// applications, with the earliest upcoming date. Carries no company names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InterviewSkill {
    pub skill: String,
    pub applications: usize,
    pub next_date: Option<NaiveDate>,
}

/// Skills listed on applications in HR 電話 / 技術面試 / 最終面試, soonest
/// interview first, then by how many applications ask for the skill.
pub fn interview_skills(apps: &[VaultApplication]) -> Vec<InterviewSkill> {
    let mut out: Vec<InterviewSkill> = Vec::new();
    for app in apps
        .iter()
        .filter(|a| !a.suspected_scam && a.stage() == VaultStage::Interviewing)
    {
        for skill in &app.skills {
            match out.iter_mut().find(|s| s.skill.eq_ignore_ascii_case(skill)) {
                Some(existing) => {
                    existing.applications += 1;
                    existing.next_date = match (existing.next_date, app.next) {
                        (Some(a), Some(b)) => Some(a.min(b)),
                        (a, b) => a.or(b),
                    };
                }
                None => out.push(InterviewSkill {
                    skill: skill.clone(),
                    applications: 1,
                    next_date: app.next,
                }),
            }
        }
    }
    out.sort_by(|a, b| {
        let key = |s: &InterviewSkill| s.next_date.unwrap_or(NaiveDate::MAX);
        key(a)
            .cmp(&key(b))
            .then(b.applications.cmp(&a.applications))
            .then(a.skill.cmp(&b.skill))
    });
    out
}

/// A learned LearnForge concept that matches an interview skill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusCard {
    pub title: String,
    /// Path relative to the brain vault, e.g. `topics/tries.md`.
    pub wiki_path: String,
    pub tldr: String,
}

/// Note file written into the job-search vault by `learnforge career --write`.
pub const INTERVIEW_FOCUS_NOTE: &str = "Interview Focus 面試重點.md";

/// Renders the Obsidian note listing each interview skill with matching cards.
/// `link_cards` is true when the job-search vault sits inside the brain vault,
/// so `[[topics/...]]` wikilinks resolve; otherwise the paths are plain text.
pub fn render_interview_focus(
    today: NaiveDate,
    skills: &[(InterviewSkill, Vec<FocusCard>)],
    link_cards: bool,
) -> String {
    let mut md = format!(
        "---\ngenerated_by: learnforge career\nupdated: {today}\ntags: [interview-prep]\n---\n# 面試重點 · Interview focus\n\n"
    );
    if skills.is_empty() {
        md.push_str(
            "沒有進入面試階段、且列了 `skills` 的申請。在申請筆記的 frontmatter 加上 `skills: [React, SQL]`，狀態改成 HR 電話 / 技術面試 / 最終面試，這裡就會列出要複習的內容。\n",
        );
        return md;
    }
    for (skill, cards) in skills {
        let when = skill
            .next_date
            .map(|d| format!("{d}（{} 天後）", (d - today).num_days()))
            .unwrap_or_else(|| "日期未定".into());
        md.push_str(&format!(
            "## {} · {} 個申請 · 下次 {}\n",
            skill.skill, skill.applications, when
        ));
        if cards.is_empty() {
            md.push_str("- 還沒有相關卡片，用 MCP `drop_learning_seed` 或放進 `brain/raw/` 讓 LearnForge 補上。\n\n");
            continue;
        }
        for c in cards {
            let target = c.wiki_path.trim_end_matches(".md");
            let link = if link_cards {
                format!("[[{target}|{}]]", c.title)
            } else {
                format!("{} (`{}`)", c.title, c.wiki_path)
            };
            md.push_str(&format!("- {link} — {}\n", c.tldr));
        }
        md.push('\n');
    }
    md
}

/// One vault note row for the private desktop list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplicationRow {
    pub file_name: String,
    pub company: String,
    pub role: String,
    pub applied: Option<String>,
    /// Original frontmatter value, or `unknown` when the note has none.
    pub resume_version: String,
    pub status: String,
    /// awaiting, interview, offer, closed, or draft.
    pub bucket: String,
    pub next: Option<String>,
    pub overdue: bool,
}

fn date_string(date: Option<NaiveDate>) -> Option<String> {
    date.map(|d| d.format("%Y-%m-%d").to_string())
}

fn row_bucket(app: &VaultApplication) -> &'static str {
    if app.suspected_scam {
        return "flagged";
    }
    match app.stage() {
        VaultStage::Applied => "awaiting",
        VaultStage::Interviewing => "interview",
        VaultStage::Offer => "offer",
        VaultStage::Closed => "closed",
        VaultStage::NotApplied => "draft",
    }
}

fn split_application_rows(
    apps: &[VaultApplication],
    today: NaiveDate,
) -> (Vec<ApplicationRow>, Vec<ApplicationRow>) {
    let mut pipeline = Vec::new();
    let mut flagged = Vec::new();
    for app in apps {
        if app.file_name.is_empty() || !validate_note_file_name(&app.file_name) {
            continue;
        }
        let row = ApplicationRow {
            file_name: app.file_name.clone(),
            company: app.company.clone(),
            role: app.role.clone(),
            applied: date_string(app.applied),
            resume_version: if app.resume_version.trim().is_empty() {
                "unknown".into()
            } else {
                app.resume_version.clone()
            },
            status: app.status.clone(),
            bucket: row_bucket(app).into(),
            next: date_string(app.next),
            overdue: app.is_due(today),
        };
        if app.suspected_scam {
            flagged.push(row);
        } else if app.stage() != VaultStage::NotApplied {
            pipeline.push(row);
        }
    }
    (pipeline, flagged)
}

pub const ALLOWED_STATUSES: &[&str] = &[
    "待投",
    "已投遞",
    "HR 電話",
    "技術面試",
    "最終面試",
    "Offer",
    "被拒",
    "無回應",
];

pub fn validate_note_file_name(name: &str) -> bool {
    if !(4..=180).contains(&name.len()) || !name.ends_with(".md") || name.starts_with('.') {
        return false;
    }
    if name.contains("..") || name.contains('/') || name.contains('\\') || name.contains('\0') {
        return false;
    }
    name.chars()
        .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '_' | '-' | '.' | '(' | ')' | '+'))
}

/// Rewrites only the `status` and `next` keys inside the first frontmatter
/// block. Every other line, including the body, is preserved.
pub fn rewrite_note_status_next(
    text: &str,
    status: &str,
    next: Option<&str>,
) -> Result<String, String> {
    if !ALLOWED_STATUSES.contains(&status) {
        return Err("status not allowed".into());
    }
    if let Some(day) = next
        && NaiveDate::parse_from_str(day, "%Y-%m-%d").is_err()
    {
        return Err("invalid date".into());
    }
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text
        .split('\n')
        .map(|line| line.trim_end_matches('\r').to_string())
        .collect();
    if lines.first().map(|l| l.trim()) != Some("---") {
        return Err("missing frontmatter".into());
    }
    let end = lines
        .iter()
        .skip(1)
        .position(|l| l.trim() == "---")
        .map(|idx| idx + 1)
        .ok_or_else(|| "missing frontmatter".to_string())?;
    let mut saw_status = false;
    let mut saw_next = false;
    for line in lines.iter_mut().take(end).skip(1) {
        let Some((key, _)) = line.split_once(':') else {
            continue;
        };
        match key.trim().to_ascii_lowercase().as_str() {
            "status" => {
                *line = format!("status: {status}");
                saw_status = true;
            }
            "next" => {
                *line = match next {
                    Some(day) => format!("next: {day}"),
                    None => "next:".into(),
                };
                saw_next = true;
            }
            _ => {}
        }
    }
    if !saw_status {
        lines.insert(end, format!("status: {status}"));
    }
    if next.is_some() && !saw_next {
        let insert_at = if saw_status {
            lines
                .iter()
                .take(end + usize::from(!saw_status))
                .rposition(|l| l.to_ascii_lowercase().starts_with("status:"))
                .map(|idx| idx + 1)
                .unwrap_or(end)
        } else {
            end + 1
        };
        lines.insert(insert_at, format!("next: {}", next.unwrap_or_default()));
    }
    let mut out = lines.join(newline);
    if text.ends_with('\n') && !out.ends_with('\n') {
        out.push('\n');
    }
    Ok(out)
}

/// Writes status and next for one existing note. Rejects path traversal and symlinks.
pub fn save_application_status(
    job_search_dir: &Path,
    file_name: &str,
    status: &str,
    next: Option<&str>,
) -> Result<(), String> {
    if !validate_note_file_name(file_name) {
        return Err("invalid file name".into());
    }
    let apps_dir = job_search_dir.join(VAULT_APPLICATIONS_DIR);
    let path = apps_dir.join(file_name);
    if path.file_name().and_then(|n| n.to_str()) != Some(file_name) {
        return Err("invalid file name".into());
    }
    let parent_meta =
        std::fs::symlink_metadata(&apps_dir).map_err(|_| "note not found".to_string())?;
    if parent_meta.file_type().is_symlink() || !parent_meta.is_dir() {
        return Err("refusing symlink".into());
    }
    let meta = std::fs::symlink_metadata(&path).map_err(|_| "note not found".to_string())?;
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err("refusing symlink".into());
    }
    let text = std::fs::read_to_string(&path).map_err(|_| "unreadable note".to_string())?;
    if parse_application_note(&text).is_some_and(|app| app.suspected_scam) {
        return Err("refusing suspected scam".into());
    }
    let updated = rewrite_note_status_next(&text, status, next)?;
    write_private_atomic(&apps_dir, &path, updated.as_bytes())
}

/// Exclusive 0600 temp in `dir`, then rename onto `dest`. Removes the temp if the write or rename fails.
fn write_private_atomic(dir: &Path, dest: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;

    for attempt in 0..8u32 {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let tmp = dir.join(format!(
            ".status-{}-{}-{attempt}.tmp",
            std::process::id(),
            nanos
        ));
        if tmp.parent() != Some(dir) {
            return Err("write failed".into());
        }
        let opened = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&tmp);
        let mut file = match opened {
            Ok(file) => file,
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => return Err("write failed".into()),
        };
        if file.write_all(bytes).and_then(|_| file.sync_all()).is_err() {
            let _ = std::fs::remove_file(&tmp);
            return Err("write failed".into());
        }
        drop(file);
        if std::fs::rename(&tmp, dest).is_err() {
            let _ = std::fs::remove_file(&tmp);
            return Err("write failed".into());
        }
        return Ok(());
    }
    Err("write failed".into())
}

/// Fixed Career folder aliases. Callers must not pass any other names.
pub const CAREER_ALIASES: &[&str] = &[
    "shortlist.json",
    "resume-score.json",
    "linkedin-score.json",
    "github-score.json",
    "cv.docx",
    "ai.pdf",
    "backend.pdf",
    "ai-letter.pdf",
    "backend-letter.pdf",
];

pub const CAREER_DOC_ALIASES: &[&str] = &[
    "cv.docx",
    "ai.pdf",
    "backend.pdf",
    "ai-letter.pdf",
    "backend-letter.pdf",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShortlistRole {
    pub company: String,
    pub title: String,
    pub matched: Vec<String>,
    pub missing: Vec<String>,
    pub recommended: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoleTrack {
    AiSystems,
    FullstackBackend,
}

impl RoleTrack {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AiSystems => "ai",
            Self::FullstackBackend => "backend",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::AiSystems => "AI Systems",
            Self::FullstackBackend => "Full-Stack Backend",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "ai" => Some(Self::AiSystems),
            "backend" => Some(Self::FullstackBackend),
            _ => None,
        }
    }

    pub fn resume_alias(self) -> &'static str {
        match self {
            Self::AiSystems => "ai.pdf",
            Self::FullstackBackend => "backend.pdf",
        }
    }

    pub fn letter_alias(self) -> &'static str {
        match self {
            Self::AiSystems => "ai-letter.pdf",
            Self::FullstackBackend => "backend-letter.pdf",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CareerBrief {
    pub track: String,
    pub recommended: String,
    pub tips: Vec<String>,
    pub draft: String,
    pub resume_alias: String,
    pub letter_alias: String,
}

pub fn default_career_dir(home: &Path) -> std::path::PathBuf {
    home.join("Library")
        .join("Application Support")
        .join("LearnForge")
        .join("Career")
}

fn career_alias_path(career_dir: &Path, alias: &str) -> Option<std::path::PathBuf> {
    if !CAREER_ALIASES.contains(&alias) {
        return None;
    }
    let path = career_dir.join(alias);
    (path.parent() == Some(career_dir)).then_some(path)
}

/// Fills scores, shortlist, and doc flags from the fixed Career aliases only.
pub fn merge_career_pack(summary: &mut JobHuntSummary, career_dir: &Path) {
    if let Some(score) = read_score_alias(career_dir, "resume-score.json") {
        summary.resume_score = score.score;
        if let Some(postings) = score.postings {
            summary.market_postings = postings;
        }
    }
    if let Some(score) = read_score_alias(career_dir, "linkedin-score.json") {
        summary.linkedin_score = score.score;
    }
    if let Some(score) = read_score_alias(career_dir, "github-score.json") {
        summary.github_score = score.score;
    }
    if let Some(roles) = read_shortlist(career_dir) {
        summary.shortlist = roles;
    }
    summary.career_docs = CAREER_DOC_ALIASES
        .iter()
        .filter(|alias| {
            career_alias_path(career_dir, alias)
                .map(|path| path.is_file())
                .unwrap_or(false)
        })
        .map(|alias| (*alias).to_string())
        .collect();
}

struct ScoreFile {
    score: Option<i64>,
    postings: Option<i64>,
}

fn read_score_alias(career_dir: &Path, alias: &str) -> Option<ScoreFile> {
    let path = career_alias_path(career_dir, alias)?;
    let text = std::fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    Some(ScoreFile {
        score: value.get("score").and_then(|v| v.as_i64()),
        postings: value.get("postings").and_then(|v| v.as_i64()),
    })
}

fn clip_text(raw: &str, max: usize) -> String {
    let trimmed = raw.trim();
    trimmed.chars().take(max).collect()
}

fn read_shortlist(career_dir: &Path) -> Option<Vec<ShortlistRole>> {
    let path = career_alias_path(career_dir, "shortlist.json")?;
    let text = std::fs::read_to_string(path).ok()?;
    let raw: Vec<serde_json::Value> = serde_json::from_str(&text).ok()?;
    let mut roles = Vec::new();
    for item in raw.into_iter().take(40) {
        let company = item.get("company").and_then(|v| v.as_str()).unwrap_or("");
        let title = item.get("title").and_then(|v| v.as_str()).unwrap_or("");
        if company.trim().is_empty() || title.trim().is_empty() {
            continue;
        }
        let matched = string_list(item.get("matched"));
        let missing = string_list(item.get("missing"));
        let recommended = recommend_track(title, &matched, &missing)
            .as_str()
            .to_string();
        roles.push(ShortlistRole {
            company: clip_text(company, 120),
            title: clip_text(title, 160),
            matched,
            missing,
            recommended,
        });
    }
    Some(roles)
}

fn string_list(value: Option<&serde_json::Value>) -> Vec<String> {
    let Some(items) = value.and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in items.iter().take(24) {
        let Some(text) = item.as_str() else { continue };
        let clipped = clip_text(text, 80);
        if clipped.is_empty()
            || out
                .iter()
                .any(|s: &String| s.eq_ignore_ascii_case(&clipped))
        {
            continue;
        }
        out.push(clipped);
    }
    out
}

const AI_TERMS: &[&str] = &[
    "ai systems",
    "ai engineer",
    "machine learning",
    "llm",
    "rag",
    "pytorch",
    "tensorflow",
    "genai",
    "generative",
    "nlp",
    "transformer",
    "langchain",
    "embedding",
    "inference",
];

const BACKEND_TERMS: &[&str] = &[
    "fullstack",
    "full-stack",
    "full stack",
    "backend",
    "back-end",
    "react",
    "node",
    "typescript",
    "javascript",
    "postgres",
    "postgresql",
    "graphql",
    "spring",
    "django",
    "express",
    "next.js",
    "nextjs",
];

fn term_hits(text: &str, terms: &[&str]) -> usize {
    let lower = text.to_lowercase();
    terms.iter().filter(|term| lower.contains(*term)).count()
}

pub fn recommend_track(title: &str, matched: &[String], missing: &[String]) -> RoleTrack {
    let skills = format!("{} {}", matched.join(" "), missing.join(" "));
    let ai = term_hits(title, AI_TERMS) * 2 + term_hits(&skills, AI_TERMS);
    let backend = term_hits(title, BACKEND_TERMS) * 2 + term_hits(&skills, BACKEND_TERMS);
    if ai > backend {
        RoleTrack::AiSystems
    } else if backend > ai {
        RoleTrack::FullstackBackend
    } else if title.to_lowercase().contains("ai") {
        RoleTrack::AiSystems
    } else {
        RoleTrack::FullstackBackend
    }
}

pub fn tailoring_tips(role: &ShortlistRole, track: RoleTrack) -> Vec<String> {
    let mut tips = Vec::new();
    if role.matched.is_empty() {
        tips.push(format!(
            "The shortlist has no matched skills for {} at {}. Leave tools out of the summary.",
            role.title, role.company
        ));
    } else {
        tips.push(format!(
            "For the {} {} version, mention only matched skills: {}.",
            role.title,
            track.label(),
            role.matched.join(", ")
        ));
    }
    for gap in role.missing.iter().take(3) {
        tips.push(format!(
            "Do not add \"{gap}\". It is missing, so it stays out of the CV summary."
        ));
    }
    if let Some(lead) = role.matched.first() {
        tips.push(format!(
            "Open the summary with \"{lead}\" so the matched skill is visible."
        ));
    }
    tips
}

fn join_skills(skills: &[&str]) -> String {
    match skills {
        [] => String::new(),
        [one] => (*one).to_string(),
        [first, second] => format!("{first} and {second}"),
        _ => {
            let (last, rest) = skills.split_last().unwrap();
            format!("{}, and {last}", rest.join(", "))
        }
    }
}

pub fn summary_draft(role: &ShortlistRole, track: RoleTrack) -> String {
    let skills: Vec<&str> = role
        .matched
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .take(4)
        .collect();
    let opener = if skills.is_empty() {
        "Engineer".to_string()
    } else {
        format!("Engineer experienced in {}", join_skills(&skills))
    };
    let project = match track {
        RoleTrack::AiSystems => {
            "Built a resume analyser and an interview mentor, with evaluation tests."
        }
        RoleTrack::FullstackBackend => {
            "Built a service that ingests home loan rates from bank APIs."
        }
    };
    format!(
        "{opener}. {project} Focused on the {} role at {}.",
        role.title.trim(),
        role.company.trim()
    )
}

pub fn shortlist_brief(
    career_dir: &Path,
    index: usize,
    track: &str,
) -> Result<CareerBrief, String> {
    let roles = read_shortlist(career_dir).ok_or_else(|| "shortlist missing".to_string())?;
    let role = roles.get(index).ok_or_else(|| "role missing".to_string())?;
    let track_override = if track.is_empty() {
        None
    } else {
        Some(RoleTrack::parse(track).ok_or_else(|| "track not allowed".to_string())?)
    };
    Ok(career_brief(role, track_override))
}

pub fn career_brief(role: &ShortlistRole, track_override: Option<RoleTrack>) -> CareerBrief {
    let recommended = RoleTrack::parse(&role.recommended)
        .unwrap_or_else(|| recommend_track(&role.title, &role.matched, &role.missing));
    let track = track_override.unwrap_or(recommended);
    CareerBrief {
        track: track.as_str().into(),
        recommended: recommended.as_str().into(),
        tips: tailoring_tips(role, track),
        draft: summary_draft(role, track),
        resume_alias: track.resume_alias().into(),
        letter_alias: track.letter_alias().into(),
    }
}

pub fn career_doc_path(career_dir: &Path, alias: &str) -> Result<std::path::PathBuf, String> {
    if !CAREER_DOC_ALIASES.contains(&alias) {
        return Err("document not allowed".into());
    }
    career_alias_path(career_dir, alias).ok_or_else(|| "document not allowed".into())
}

/// Opens one whitelisted Career alias with `/usr/bin/open`.
pub fn open_career_doc(career_dir: &Path, alias: &str) -> Result<(), String> {
    let path = career_doc_path(career_dir, alias)?;
    let meta = std::fs::symlink_metadata(&path).map_err(|_| "document missing".to_string())?;
    if !(meta.file_type().is_symlink() || meta.is_file()) {
        return Err("document missing".into());
    }
    if !path.is_file() {
        return Err("document missing".into());
    }
    let status = std::process::Command::new("/usr/bin/open")
        .arg(&path)
        .status()
        .map_err(|_| "open failed".to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err("open failed".into())
    }
}

fn read_json(path: impl AsRef<Path>) -> Option<serde_json::Value> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn split_csv_row(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                if in_quotes && chars.peek() == Some(&'"') {
                    cur.push('"');
                    chars.next();
                } else {
                    in_quotes = !in_quotes;
                }
            }
            ',' if !in_quotes => out.push(std::mem::take(&mut cur)),
            _ => cur.push(ch),
        }
    }
    out.push(cur);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_funnel_weekly_counts_and_followups_due() {
        let csv = "\
id,date_applied,company,role,channel,stage,stage_date,status,resume_version,next_action,follow_up
1,2026-12-02,Octopus Deploy,Software Engineer,cold,screen,2026-12-03,active,v2,prep,2026-12-03
2,2026-11-26,SafetyCulture,Full-Stack Engineer,job-board,applied,2026-11-26,active,v2,follow up,
3,2026-11-20,Acme,Dev,cold,applied,2026-11-20,rejected,v1,,
";
        let today = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
        let stats = parse_funnel_csv(csv, today);
        assert_eq!(today.weekday(), chrono::Weekday::Thu);
        assert_eq!(
            brisbane_week_start(today),
            NaiveDate::from_ymd_opt(2026, 11, 30).unwrap()
        );
        assert_eq!(stats.total_applied, 3);
        // 2026-11-26 is the previous Brisbane week, so only 2026-12-02 counts.
        assert_eq!(stats.applied_this_week, 1);
        assert_eq!(stats.awaiting_reply, 1);
        assert_eq!(stats.active_applications, 2);
        assert_eq!(stats.interviews, 1);
        assert_eq!(stats.followups_due, 2);
    }

    #[test]
    fn brisbane_week_is_monday_through_today() {
        let monday = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
        assert_eq!(monday.weekday(), chrono::Weekday::Mon);
        let csv = "\
id,date_applied,company,role,channel,stage,stage_date,status,resume_version,next_action,follow_up
1,2026-12-07,A,Dev,cold,applied,2026-12-07,active,v1,,
2,2026-12-06,B,Dev,cold,applied,2026-12-06,active,v1,,
";
        let stats = parse_funnel_csv(csv, monday);
        assert_eq!(stats.applied_this_week, 1);
        assert_eq!(stats.awaiting_reply, 2);
        assert!(!in_brisbane_week(monday + Duration::days(1), monday));
        let sunday_utc = "2026-12-06T14:00:00Z".parse().unwrap();
        assert_eq!(brisbane_today(sunday_utc), monday);
    }

    const NOTE: &str = "---\ntracker_id: x\ncompany: Acme\nrole: Junior Dev\nstatus: 技術面試\nsource: SEEK\napplied: 2026-12-01\nnext: 2026-12-09\nskills: [React, PostgreSQL, \"system design\"]\ntags: [application]\n---\n# Body\nskills: ignored in body\n";

    #[test]
    fn parses_application_frontmatter() {
        let app = parse_application_note(NOTE).unwrap();
        assert_eq!(app.company, "Acme");
        assert_eq!(app.stage(), VaultStage::Interviewing);
        assert_eq!(app.applied, NaiveDate::from_ymd_opt(2026, 12, 1));
        assert_eq!(app.next, NaiveDate::from_ymd_opt(2026, 12, 9));
        assert_eq!(app.skills, vec!["React", "PostgreSQL", "system design"]);
        assert!(!app.suspected_scam);
    }

    #[test]
    fn parses_block_list_skills_and_rejects_non_notes() {
        let note = "---\nstatus: 已投遞\nskills:\n  - Go\n  - go\n  - Docker\n---\n";
        let app = parse_application_note(note).unwrap();
        assert_eq!(app.skills, vec!["Go", "Docker"]);
        assert!(parse_application_note("# no frontmatter").is_none());
        assert!(parse_application_note("---\nstatus: 已投遞\n").is_none());
    }

    #[test]
    fn vault_stats_skip_unsent_and_suspected_scams() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
        let d = |m, day| NaiveDate::from_ymd_opt(2026, m, day);
        let apps = vec![
            VaultApplication {
                status: "待投".into(),
                ..Default::default()
            },
            VaultApplication {
                status: "已投遞".into(),
                applied: d(12, 1),
                ..Default::default()
            },
            VaultApplication {
                status: "技術面試".into(),
                applied: d(11, 20),
                next: d(12, 9),
                ..Default::default()
            },
            VaultApplication {
                status: "Offer".into(),
                applied: d(11, 1),
                ..Default::default()
            },
            VaultApplication {
                status: "被拒".into(),
                applied: d(11, 2),
                ..Default::default()
            },
            VaultApplication {
                status: "待投".into(),
                suspected_scam: true,
                ..Default::default()
            },
            VaultApplication {
                status: "已投遞".into(),
                applied: d(12, 6),
                suspected_scam: true,
                ..Default::default()
            },
            VaultApplication {
                status: "無回應".into(),
                applied: d(12, 7),
                next: d(12, 1),
                ..Default::default()
            },
        ];
        let s = vault_stats(&apps, today);
        assert_eq!(today.weekday(), chrono::Weekday::Mon);
        assert_eq!(s.total_applied, 5);
        // Monday 2026-12-07 counts; 2026-12-01 is the previous week. 無回應 is closed.
        assert_eq!(s.applied_this_week, 1);
        assert_eq!(s.awaiting_reply, 1);
        assert_eq!(s.active_applications, 2);
        assert_eq!(s.interviews, 1);
        assert_eq!(s.offers, 1);
        assert_eq!(s.followups_due, 1); // the 已投遞 from 12-01 is 6 days old with no next date
    }

    #[test]
    fn no_reply_is_closed_and_save_rewrites_only_status_and_next() {
        let note = "---\ncompany: Acme\nstatus: 無回應\napplied: 2026-12-01\nresume_version: ai-v3\n---\n# Body\nstatus: keep me\n";
        let app = parse_application_note(note).unwrap();
        assert_eq!(app.stage(), VaultStage::Closed);
        assert!(!app.is_awaiting_reply());
        assert_eq!(app.resume_version, "ai-v3");
        let today = NaiveDate::from_ymd_opt(2026, 12, 12).unwrap();
        assert!(!app.is_due(today));

        let updated = rewrite_note_status_next(note, "技術面試", Some("2026-12-20")).unwrap();
        assert!(updated.contains("company: Acme"));
        assert!(updated.contains("status: 技術面試"));
        assert!(updated.contains("next: 2026-12-20"));
        assert!(updated.contains("resume_version: ai-v3"));
        assert!(updated.contains("# Body\nstatus: keep me\n"));
        assert!(rewrite_note_status_next(note, "n/a", None).is_err());

        let (_cleanup, dir) = temp_job_dir("save");
        let apps_dir = dir.join(VAULT_APPLICATIONS_DIR);
        std::fs::create_dir_all(&apps_dir).unwrap();
        std::fs::write(apps_dir.join("Acme Role.md"), note).unwrap();
        save_application_status(&dir, "Acme Role.md", "已投遞", Some("2026-12-18")).unwrap();
        let saved = std::fs::read_to_string(apps_dir.join("Acme Role.md")).unwrap();
        assert!(saved.contains("status: 已投遞"));
        assert!(saved.contains("applied: 2026-12-01"));
        assert!(saved.contains("# Body"));
        assert!(save_application_status(&dir, "../Acme Role.md", "已投遞", None).is_err());
        assert!(save_application_status(&dir, "nope.txt", "已投遞", None).is_err());
        let link = apps_dir.join("link.md");
        std::os::unix::fs::symlink(apps_dir.join("Acme Role.md"), &link).unwrap();
        assert!(save_application_status(&dir, "link.md", "已投遞", None).is_err());
        let untouched = std::fs::read_to_string(apps_dir.join("Acme Role.md")).unwrap();
        assert!(untouched.contains("status: 已投遞"));
    }

    #[test]
    fn save_rejects_scam_and_symlinked_parent_and_uses_private_temp() {
        use std::os::unix::fs::PermissionsExt;

        let note = "---\ncompany: Acme\nstatus: 已投遞\nscam: flagged\n---\n# Body\n";
        let (_cleanup, dir) = temp_job_dir("scam");
        let apps_dir = dir.join(VAULT_APPLICATIONS_DIR);
        std::fs::create_dir_all(&apps_dir).unwrap();
        let note_path = apps_dir.join("Acme Role.md");
        std::fs::write(&note_path, note).unwrap();
        let err = save_application_status(&dir, "Acme Role.md", "被拒", None).unwrap_err();
        assert_eq!(err, "refusing suspected scam");
        assert_eq!(std::fs::read_to_string(&note_path).unwrap(), note);
        assert!(
            std::fs::read_dir(&apps_dir)
                .unwrap()
                .flatten()
                .all(|entry| { entry.file_name().to_string_lossy().ends_with(".md") })
        );

        let clean = "---\ncompany: Acme\nstatus: 已投遞\n---\n# Body\n";
        std::fs::write(&note_path, clean).unwrap();
        let predictable = apps_dir.join(".Acme Role.tmp");
        std::fs::write(&predictable, "sentinel").unwrap();
        save_application_status(&dir, "Acme Role.md", "技術面試", Some("2026-12-20")).unwrap();
        assert_eq!(std::fs::read_to_string(&predictable).unwrap(), "sentinel");
        let saved = std::fs::read_to_string(&note_path).unwrap();
        assert!(saved.contains("status: 技術面試"));
        assert!(saved.contains("next: 2026-12-20"));
        let mode = std::fs::metadata(&note_path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        assert!(
            std::fs::read_dir(&apps_dir)
                .unwrap()
                .flatten()
                .all(|entry| {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    name == "Acme Role.md" || name == ".Acme Role.tmp"
                })
        );

        let (_real_cleanup, real) = temp_job_dir("real-parent");
        let real_apps = real.join(VAULT_APPLICATIONS_DIR);
        std::fs::create_dir_all(&real_apps).unwrap();
        let real_note = real_apps.join("Acme Role.md");
        std::fs::write(&real_note, clean).unwrap();
        let (_link_cleanup, linked) = temp_job_dir("linked-parent");
        std::fs::create_dir_all(&linked).unwrap();
        std::os::unix::fs::symlink(&real_apps, linked.join(VAULT_APPLICATIONS_DIR)).unwrap();
        let err = save_application_status(&linked, "Acme Role.md", "被拒", None).unwrap_err();
        assert_eq!(err, "refusing symlink");
        assert_eq!(std::fs::read_to_string(&real_note).unwrap(), clean);
    }

    #[test]
    fn career_pack_uses_fixed_aliases_and_draft_stays_on_matched_skills() {
        let role = ShortlistRole {
            company: "Northwind".into(),
            title: "AI Systems Engineer".into(),
            matched: vec!["Rust".into(), "PostgreSQL".into()],
            missing: vec!["PyTorch".into()],
            recommended: String::new(),
        };
        assert_eq!(
            recommend_track(&role.title, &role.matched, &role.missing),
            RoleTrack::AiSystems
        );
        let backend = recommend_track(
            "Full-Stack Backend Engineer",
            &["React".into(), "PostgreSQL".into()],
            &["Kubernetes".into()],
        );
        assert_eq!(backend, RoleTrack::FullstackBackend);
        let brief = career_brief(&role, Some(RoleTrack::FullstackBackend));
        assert_eq!(brief.track, "backend");
        assert_eq!(brief.recommended, "ai");
        assert_eq!(brief.resume_alias, "backend.pdf");
        assert_eq!(brief.letter_alias, "backend-letter.pdf");
        assert!(brief.draft.contains("Rust"));
        assert!(brief.draft.contains("PostgreSQL"));
        assert!(brief.draft.contains("home loan rates"));
        assert!(
            brief
                .draft
                .ends_with("Focused on the AI Systems Engineer role at Northwind.")
        );
        assert!(!brief.draft.contains("PyTorch"));
        assert!(!brief.draft.to_lowercase().contains("applying"));
        assert!(!brief.draft.to_lowercase().contains("shortlist"));
        assert!(!brief.draft.to_lowercase().contains("draft"));
        let ai = summary_draft(&role, RoleTrack::AiSystems);
        assert!(ai.contains("resume analyser"));
        assert!(ai.contains("evaluation tests"));
        assert!(ai.ends_with("Focused on the AI Systems Engineer role at Northwind."));
        let many = ShortlistRole {
            matched: vec![
                "Rust".into(),
                "PostgreSQL".into(),
                "Go".into(),
                "Docker".into(),
                "Kafka".into(),
            ],
            missing: vec!["PyTorch".into()],
            ..role.clone()
        };
        let capped = summary_draft(&many, RoleTrack::AiSystems);
        assert!(capped.contains("Rust, PostgreSQL, Go, and Docker"));
        assert!(!capped.contains("Kafka"));
        assert!(!capped.contains("PyTorch"));
        assert!(
            brief
                .tips
                .iter()
                .any(|tip| tip.contains("PyTorch") && tip.contains("Do not add"))
        );

        let (_cleanup, dir) = temp_job_dir("career");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("shortlist.json"),
            r#"[{"company":"Northwind","title":"AI Systems Engineer","matched":["Rust"],"missing":["PyTorch"]}]"#,
        )
        .unwrap();
        std::fs::write(
            dir.join("resume-score.json"),
            r#"{"score":91,"postings":4}"#,
        )
        .unwrap();
        std::fs::write(dir.join("extra.json"), r#"{"score":1}"#).unwrap();
        std::fs::write(dir.join("cv.docx"), "not-a-real-docx").unwrap();
        let mut summary = JobHuntSummary {
            resume_score: Some(1),
            linkedin_score: None,
            github_score: None,
            market_postings: 0,
            total_applied: 0,
            applied_this_week: 0,
            weekly_target: 10,
            active_applications: 0,
            interviews: 0,
            offers: 0,
            followups_due: 0,
            awaiting_reply: 0,
            week_start: String::new(),
            applications: Vec::new(),
            flagged: Vec::new(),
            shortlist: Vec::new(),
            career_docs: Vec::new(),
            next_action: String::new(),
            source_present: false,
        };
        merge_career_pack(&mut summary, &dir);
        assert_eq!(summary.resume_score, Some(91));
        assert_eq!(summary.market_postings, 4);
        assert_eq!(summary.shortlist.len(), 1);
        assert_eq!(summary.shortlist[0].recommended, "ai");
        assert_eq!(summary.career_docs, vec!["cv.docx".to_string()]);
        assert!(career_doc_path(&dir, "cv.docx").is_ok());
        assert!(career_doc_path(&dir, "../cv.docx").is_err());
        assert!(career_doc_path(&dir, "shortlist.json").is_err());
        assert!(career_doc_path(&dir, "extra.json").is_err());
    }

    #[test]
    fn interview_skills_merge_and_sort_by_soonest_date() {
        let d = |day| NaiveDate::from_ymd_opt(2026, 12, day);
        let app = |status: &str, next, skills: &[&str]| VaultApplication {
            status: status.into(),
            next,
            skills: skills.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        };
        let apps = vec![
            app("技術面試", d(12), &["React", "SQL"]),
            app("最終面試", d(9), &["sql", "System Design"]),
            app("已投遞", d(8), &["Kubernetes"]),
        ];
        let skills = interview_skills(&apps);
        let names: Vec<_> = skills.iter().map(|s| s.skill.as_str()).collect();
        assert_eq!(names, vec!["SQL", "System Design", "React"]);
        assert_eq!(skills[0].applications, 2);
        assert_eq!(skills[0].next_date, d(9));
    }

    #[test]
    fn renders_focus_note_with_wikilinks_or_plain_paths() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
        let skill = InterviewSkill {
            skill: "SQL".into(),
            applications: 2,
            next_date: NaiveDate::from_ymd_opt(2026, 12, 9),
        };
        let card = FocusCard {
            title: "Postgres indexes".into(),
            wiki_path: "topics/postgres-indexes.md".into(),
            tldr: "B-tree vs GIN".into(),
        };
        let linked = render_interview_focus(today, &[(skill.clone(), vec![card.clone()])], true);
        assert!(linked.contains("## SQL · 2 個申請 · 下次 2026-12-09（2 天後）"));
        assert!(linked.contains("[[topics/postgres-indexes|Postgres indexes]] — B-tree vs GIN"));
        let plain = render_interview_focus(today, &[(skill, vec![card])], false);
        assert!(plain.contains("Postgres indexes (`topics/postgres-indexes.md`)"));
        assert!(render_interview_focus(today, &[], true).contains("沒有進入面試階段"));
    }

    #[test]
    fn loads_vault_dir_and_falls_back_when_missing() {
        let dir = std::env::temp_dir().join(format!("lf-vault-{}", std::process::id()));
        let apps_dir = dir.join(VAULT_APPLICATIONS_DIR);
        std::fs::create_dir_all(&apps_dir).unwrap();
        std::fs::write(apps_dir.join("a.md"), NOTE).unwrap();
        std::fs::write(apps_dir.join("ignore.txt"), "x").unwrap();
        let apps = load_vault_applications(&dir).unwrap();
        assert_eq!(apps.len(), 1);
        assert!(load_vault_applications(&dir.join("nope")).is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn temp_job_dir(label: &str) -> (Cleanup, std::path::PathBuf) {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("lf-job-{label}-{}-{nanos}", std::process::id()));
        (Cleanup(dir.clone()), dir)
    }

    #[test]
    fn missing_job_dir_is_not_a_zero_week() {
        let (_cleanup, dir) = temp_job_dir("missing");
        let summary = load_job_hunt_summary(&dir, 10);
        assert!(!summary.source_present);
        assert!(summary.resume_score.is_none());
        assert!(summary.linkedin_score.is_none());
        assert!(summary.github_score.is_none());
        assert_eq!(summary.applied_this_week, 0);
        assert_eq!(summary.interviews, 0);
        assert_eq!(summary.followups_due, 0);
        assert_eq!(summary.next_action, "尚未讀到求職來源。");
    }

    #[test]
    fn empty_funnel_is_a_real_zero_and_score_zero_is_not_missing() {
        let (_cleanup, dir) = temp_job_dir("zero");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("funnel.csv"),
            "id,date_applied,company,role,channel,stage,stage_date,status,resume_version,next_action,follow_up\n",
        )
        .unwrap();
        std::fs::write(dir.join("resume-score.json"), r#"{"score":0,"postings":0}"#).unwrap();
        let summary = load_job_hunt_summary(&dir, 10);
        assert!(summary.source_present);
        assert_eq!(summary.resume_score, Some(0));
        assert_eq!(summary.market_postings, 0);
        assert_eq!(summary.applied_this_week, 0);
        assert_eq!(summary.weekly_target, 10);
        assert_eq!(summary.interviews, 0);
        assert_eq!(summary.followups_due, 0);
        assert!(summary.linkedin_score.is_none());
    }

    #[test]
    fn empty_vault_dir_is_present_with_zero_counts() {
        let (_cleanup, dir) = temp_job_dir("vault");
        std::fs::create_dir_all(dir.join(VAULT_APPLICATIONS_DIR)).unwrap();
        let summary = load_job_hunt_summary(&dir, 10);
        assert!(summary.source_present);
        assert_eq!(summary.applied_this_week, 0);
        assert_eq!(summary.interviews, 0);
        assert_eq!(summary.followups_due, 0);
    }
}
