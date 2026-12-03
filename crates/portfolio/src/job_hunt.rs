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

    let funnel_path = job_search_dir.join("funnel.csv");
    let funnel_csv = std::fs::read_to_string(&funnel_path).unwrap_or_default();
    let today = Utc::now().date_naive();
    let stats = parse_funnel_csv(&funnel_csv, today);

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
}
