use chrono::{Duration, NaiveDate, Utc};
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
    pub next_action: String,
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

    let today = Utc::now().date_naive();
    // Prefer the Obsidian job-search vault (one note per application) when it is
    // present; fall back to the older funnel.csv.
    let stats = match load_vault_applications(job_search_dir) {
        Some(apps) => vault_stats(&apps, today),
        None => {
            let funnel_path = job_search_dir.join("funnel.csv");
            let funnel_csv = std::fs::read_to_string(&funnel_path).unwrap_or_default();
            parse_funnel_csv(&funnel_csv, today)
        }
    };

    let next_action = if stats.followups_due > 0 {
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
        next_action,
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
}

fn parse_funnel_csv(csv_text: &str, today: NaiveDate) -> FunnelStats {
    let mut stats = FunnelStats::default();
    let week_ago = today - Duration::days(7);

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
            && d >= week_ago
        {
            stats.applied_this_week += 1;
        }
        if status == "active" || status.is_empty() {
            stats.active_applications += 1;
            let explicit_due = followup.is_some_and(|f| f <= today);
            let stale_applied =
                stage == "applied" && date_applied.is_some_and(|d| (today - d).num_days() >= 5);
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
            _ => VaultStage::Closed, // 被拒, 無回應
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
        if let Ok(text) = std::fs::read_to_string(&path)
            && let Some(app) = parse_application_note(&text)
        {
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
    let week_ago = today - Duration::days(7);
    for app in apps.iter().filter(|a| !a.suspected_scam) {
        let stage = app.stage();
        if stage == VaultStage::NotApplied {
            continue;
        }
        stats.total_applied += 1;
        if app.applied.is_some_and(|d| d >= week_ago) {
            stats.applied_this_week += 1;
        }
        let active = matches!(stage, VaultStage::Applied | VaultStage::Interviewing);
        if active {
            stats.active_applications += 1;
            let explicit_due = app.next.is_some_and(|n| n <= today);
            let stale_applied = stage == VaultStage::Applied
                && app.next.is_none()
                && app.applied.is_some_and(|d| (today - d).num_days() >= 5);
            if explicit_due || stale_applied {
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
        assert_eq!(stats.total_applied, 3);
        assert_eq!(stats.applied_this_week, 2);
        assert_eq!(stats.active_applications, 2);
        assert_eq!(stats.interviews, 1);
        assert_eq!(stats.followups_due, 2);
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
        ];
        let s = vault_stats(&apps, today);
        assert_eq!(s.total_applied, 4);
        assert_eq!(s.applied_this_week, 1);
        assert_eq!(s.active_applications, 2);
        assert_eq!(s.interviews, 1);
        assert_eq!(s.offers, 1);
        assert_eq!(s.followups_due, 1); // the 已投遞 from 12-01 is 6 days old with no next date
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
}
