//! Local career tools. Persistence is a JSON file under Application Support.
//! Tests use a temp directory and synthetic rows only.

use learnforge_portfolio::JobHuntSummary;
use learnforge_portfolio::job_hunt::ApplicationRow;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_TEXT: usize = 500;
const MAX_DRAFT: usize = 3000;
const MILESTONES: [u16; 2] = [5, 10];
const GITHUB_USER: &str = "Sheng-wei-Tsai";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Contact {
    pub id: String,
    pub company: String,
    pub role: String,
    pub name: String,
    pub last_contact: String,
    pub notes: String,
    pub next_action: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ContactInput {
    pub id: Option<String>,
    pub company: String,
    pub role: String,
    pub name: String,
    pub last_contact: String,
    pub notes: String,
    pub next_action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WeekMetric {
    pub week_start: String,
    pub impressions: u32,
    pub views: u32,
    pub searches: u32,
    pub connections: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WeekTrend {
    pub week_start: String,
    pub impressions_delta: Option<i64>,
    pub views_delta: Option<i64>,
    pub searches_delta: Option<i64>,
    pub connections_delta: Option<i64>,
}

/// One displayed week. Manual store rows stay `u32`. Sync gaps stay `None`, never zero.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct WeekRow {
    pub week_start: String,
    pub impressions: Option<u32>,
    pub views: Option<u32>,
    pub searches: Option<u32>,
    pub connections: Option<u32>,
    pub source: String,
    pub observed_on: Option<String>,
    pub recorded_at: Option<String>,
    pub status: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WeekInput {
    pub week_start: String,
    pub impressions: u32,
    pub views: u32,
    pub searches: u32,
    pub connections: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReminderSource {
    pub file_name: String,
    pub company: String,
    pub role: String,
    pub applied: Option<String>,
    pub status: String,
    pub bucket: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ReminderItem {
    pub file_name: String,
    pub company: String,
    pub role: String,
    pub milestone: u16,
    pub due_on: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ReminderBoard {
    pub overdue: Vec<ReminderItem>,
    pub next: Vec<ReminderItem>,
    pub assumptions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PremiumPeriod {
    pub id: String,
    pub kind: String,
    pub start: String,
    pub end: String,
    pub cost_aud: f64,
    pub replies: u32,
    pub interviews: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PremiumView {
    pub id: String,
    pub kind: String,
    pub start: String,
    pub end: String,
    pub cost_aud: f64,
    pub replies: u32,
    pub interviews: u32,
    pub cost_per_reply: Option<f64>,
    pub cost_per_interview: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PremiumInput {
    pub id: Option<String>,
    pub kind: String,
    pub start: String,
    pub end: String,
    pub cost_aud: f64,
    pub replies: u32,
    pub interviews: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PublicRepo {
    pub name: String,
    pub description: String,
    pub html_url: String,
    pub language: String,
    pub pushed_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RadarRepo {
    pub repo: PublicRepo,
    pub draft: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Store {
    contacts: Vec<Contact>,
    weeks: Vec<WeekMetric>,
    acks: Vec<String>,
    premium: Vec<PremiumPeriod>,
    radar: Vec<PublicRepo>,
    drafts: Vec<(String, String)>,
    radar_fetched_at: Option<String>,
    seq: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CareerToolsView {
    pub contacts: Vec<Contact>,
    pub weeks: Vec<WeekRow>,
    pub trends: Vec<WeekTrend>,
    pub sync_error: Option<String>,
    pub reminders: ReminderBoard,
    pub premium: Vec<PremiumView>,
    pub radar: Vec<RadarRepo>,
    pub radar_fetched_at: Option<String>,
    pub radar_error: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum CareerOp {
    Load {
        applications: Vec<ReminderSource>,
    },
    UpsertContact {
        contact: ContactInput,
        applications: Vec<ReminderSource>,
    },
    DeleteContact {
        id: String,
        applications: Vec<ReminderSource>,
    },
    UpsertWeek {
        week: WeekInput,
        applications: Vec<ReminderSource>,
    },
    AckReminder {
        file_name: String,
        milestone: u16,
        applications: Vec<ReminderSource>,
    },
    UpsertPremium {
        period: PremiumInput,
        applications: Vec<ReminderSource>,
    },
    DeletePremium {
        id: String,
        applications: Vec<ReminderSource>,
    },
    RefreshRadar {
        applications: Vec<ReminderSource>,
    },
    SaveDraft {
        repo: String,
        draft: String,
        applications: Vec<ReminderSource>,
    },
}

pub fn default_store_path() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME").ok_or_else(|| "home unavailable".to_string())?;
    Ok(PathBuf::from(home).join("Library/Application Support/learnforge/career-tools.json"))
}

fn store_guard() -> MutexGuard<'static, ()> {
    static STORE: Mutex<()> = Mutex::new(());
    STORE.lock().unwrap_or_else(|err| err.into_inner())
}

pub fn handle(op: CareerOp) -> Result<CareerToolsView, String> {
    let _guard = store_guard();
    let path = default_store_path()?;
    let applications = match op {
        CareerOp::Load { applications } => {
            let store = load_store(&path)?;
            return Ok(view(&store, &applications, None, &path));
        }
        CareerOp::UpsertContact {
            contact,
            applications,
        } => {
            let mut store = load_store(&path)?;
            upsert_contact(&mut store, contact)?;
            save_store(&path, &store)?;
            applications
        }
        CareerOp::DeleteContact { id, applications } => {
            let mut store = load_store(&path)?;
            store.contacts.retain(|c| c.id != id);
            save_store(&path, &store)?;
            applications
        }
        CareerOp::UpsertWeek { week, applications } => {
            let mut store = load_store(&path)?;
            upsert_week(&mut store, week)?;
            save_store(&path, &store)?;
            applications
        }
        CareerOp::AckReminder {
            file_name,
            milestone,
            applications,
        } => {
            let mut store = load_store(&path)?;
            ack_reminder(&mut store, &file_name, milestone)?;
            save_store(&path, &store)?;
            applications
        }
        CareerOp::UpsertPremium {
            period,
            applications,
        } => {
            let mut store = load_store(&path)?;
            upsert_premium(&mut store, period)?;
            save_store(&path, &store)?;
            applications
        }
        CareerOp::DeletePremium { id, applications } => {
            let mut store = load_store(&path)?;
            store.premium.retain(|p| p.id != id);
            save_store(&path, &store)?;
            applications
        }
        CareerOp::RefreshRadar { .. } => {
            return Err("refresh loads the store after the GitHub fetch".into());
        }
        CareerOp::SaveDraft {
            repo,
            draft,
            applications,
        } => {
            let mut store = load_store(&path)?;
            save_draft(&mut store, &repo, &draft)?;
            save_store(&path, &store)?;
            applications
        }
    };
    let store = load_store(&path)?;
    Ok(view(&store, &applications, None, &path))
}

fn view(
    store: &Store,
    apps: &[ReminderSource],
    radar_error: Option<String>,
    store_path: &Path,
) -> CareerToolsView {
    let today = brisbane_today(unix_now());
    let (sync, sync_error) = match load_sync(&sync_sidecar(store_path)) {
        Ok(rows) => (rows, None),
        Err(err) => (Vec::new(), Some(err)),
    };
    let weeks = merged_weeks(&store.weeks, &sync);
    CareerToolsView {
        contacts: store.contacts.clone(),
        weeks: weeks.clone(),
        trends: display_trends(&weeks),
        sync_error,
        reminders: reminder_board(apps, &store.acks, today),
        premium: store.premium.iter().map(premium_view).collect(),
        radar: store
            .radar
            .iter()
            .map(|repo| RadarRepo {
                draft: draft_for(store, repo),
                repo: repo.clone(),
            })
            .collect(),
        radar_fetched_at: store.radar_fetched_at.clone(),
        radar_error,
    }
}

fn clip(value: &str) -> String {
    let trimmed = value.trim();
    trimmed.chars().take(MAX_TEXT).collect()
}

fn next_id(store: &mut Store, prefix: &str) -> String {
    store.seq += 1;
    format!("{prefix}-{}", store.seq)
}

fn upsert_contact(store: &mut Store, input: ContactInput) -> Result<(), String> {
    let company = clip(&input.company);
    let name = clip(&input.name);
    if company.is_empty() || name.is_empty() {
        return Err("company and name are required".into());
    }
    if let Some(day) = nonempty(&input.last_contact) {
        parse_date(&day)?;
    }
    let contact = Contact {
        id: match input
            .id
            .map(|id| id.trim().to_string())
            .filter(|id| !id.is_empty())
        {
            Some(id) => id,
            None => next_id(store, "c"),
        },
        company,
        role: clip(&input.role),
        name,
        last_contact: clip(&input.last_contact),
        notes: clip(&input.notes),
        next_action: clip(&input.next_action),
    };
    if let Some(existing) = store.contacts.iter_mut().find(|c| c.id == contact.id) {
        *existing = contact;
    } else {
        store.contacts.push(contact);
    }
    Ok(())
}

fn upsert_week(store: &mut Store, input: WeekInput) -> Result<(), String> {
    let start = monday_of(&parse_date(input.week_start.trim())?)?;
    let metric = WeekMetric {
        week_start: format_date(start),
        impressions: input.impressions,
        views: input.views,
        searches: input.searches,
        connections: input.connections,
    };
    if let Some(existing) = store
        .weeks
        .iter_mut()
        .find(|w| w.week_start == metric.week_start)
    {
        *existing = metric;
    } else {
        store.weeks.push(metric);
    }
    Ok(())
}

fn ack_reminder(store: &mut Store, file_name: &str, milestone: u16) -> Result<(), String> {
    if !MILESTONES.contains(&milestone) {
        return Err("milestone must be 5 or 10".into());
    }
    let key = ack_key(file_name.trim(), milestone);
    if key.contains("..") || key.contains('/') || key.contains('\\') {
        return Err("bad application key".into());
    }
    if !store.acks.iter().any(|k| k == &key) {
        store.acks.push(key);
    }
    Ok(())
}

fn ack_key(file_name: &str, milestone: u16) -> String {
    format!("{file_name}#{milestone}")
}

fn upsert_premium(store: &mut Store, input: PremiumInput) -> Result<(), String> {
    if input.kind != "trial" && input.kind != "paid" {
        return Err("kind must be trial or paid".into());
    }
    let start = parse_date(input.start.trim())?;
    let end = parse_date(input.end.trim())?;
    if end.0 < start.0 {
        return Err("end is before start".into());
    }
    if !input.cost_aud.is_finite() || input.cost_aud < 0.0 {
        return Err("cost must be a non-negative number".into());
    }
    let period = PremiumPeriod {
        id: match input
            .id
            .map(|id| id.trim().to_string())
            .filter(|id| !id.is_empty())
        {
            Some(id) => id,
            None => next_id(store, "p"),
        },
        kind: input.kind,
        start: format_date(start),
        end: format_date(end),
        cost_aud: (input.cost_aud * 100.0).round() / 100.0,
        replies: input.replies,
        interviews: input.interviews,
    };
    if let Some(existing) = store.premium.iter_mut().find(|p| p.id == period.id) {
        *existing = period;
    } else {
        store.premium.push(period);
    }
    Ok(())
}

pub fn cost_per_result(cost_aud: f64, results: u32) -> Option<f64> {
    if results == 0 || !cost_aud.is_finite() || cost_aud < 0.0 {
        None
    } else {
        Some((cost_aud / f64::from(results) * 100.0).round() / 100.0)
    }
}

fn premium_view(period: &PremiumPeriod) -> PremiumView {
    PremiumView {
        id: period.id.clone(),
        kind: period.kind.clone(),
        start: period.start.clone(),
        end: period.end.clone(),
        cost_aud: period.cost_aud,
        replies: period.replies,
        interviews: period.interviews,
        cost_per_reply: cost_per_result(period.cost_aud, period.replies),
        cost_per_interview: cost_per_result(period.cost_aud, period.interviews),
    }
}

fn save_draft(store: &mut Store, repo: &str, draft: &str) -> Result<(), String> {
    let name = clip(repo);
    if name.is_empty() || !store.radar.iter().any(|r| r.name == name) {
        return Err("unknown public repo".into());
    }
    if draft.trim().chars().count() > MAX_DRAFT {
        return Err(format!("draft exceeds {MAX_DRAFT} characters"));
    }
    let text = draft.trim().to_string();
    if let Some(slot) = store.drafts.iter_mut().find(|(n, _)| n == &name) {
        slot.1 = text;
    } else {
        store.drafts.push((name, text));
    }
    Ok(())
}

fn draft_for(store: &Store, repo: &PublicRepo) -> String {
    store
        .drafts
        .iter()
        .find(|(name, _)| name == &repo.name)
        .map(|(_, text)| text.clone())
        .unwrap_or_else(|| linkedin_draft(repo))
}

pub fn linkedin_draft(repo: &PublicRepo) -> String {
    let language = if repo.language.is_empty() {
        "software".to_string()
    } else {
        repo.language.clone()
    };
    let about = if repo.description.is_empty() {
        "Public GitHub project.".to_string()
    } else {
        repo.description.clone()
    };
    format!(
        "{name}\n{about}\nBuilt with {language}.\n{url}",
        name = repo.name,
        about = about,
        language = language,
        url = repo.html_url
    )
}

fn week_trends(store: &Store) -> Vec<WeekTrend> {
    display_trends(&merged_weeks(&store.weeks, &[]))
}

fn sync_sidecar(store_path: &Path) -> PathBuf {
    store_path.with_file_name("linkedin-weekly.json")
}

#[derive(Debug, Clone, Deserialize)]
struct SyncFile {
    weeks: Vec<SyncWeek>,
}

#[derive(Debug, Clone, Deserialize)]
struct SyncWeek {
    week_start: String,
    observed_on: String,
    #[serde(default)]
    recorded_at: String,
    impressions: Option<u32>,
    views: Option<u32>,
    searches: Option<u32>,
    connections: Option<u32>,
    #[serde(default)]
    #[allow(dead_code)]
    status: String,
}

fn load_sync(path: &Path) -> Result<Vec<SyncWeek>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let file: SyncFile = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let mut best: Vec<SyncWeek> = Vec::new();
    for row in file.weeks {
        let start = monday_of(&parse_date(row.week_start.trim())?)?;
        let observed = parse_date(row.observed_on.trim())?;
        if format_date(start) != format_date(monday_of(&observed)?) {
            return Err("sync week is not the monday of observed_on".into());
        }
        let mut row = row;
        row.week_start = format_date(start);
        row.observed_on = format_date(observed);
        if let Some(slot) = best
            .iter_mut()
            .find(|item| item.week_start == row.week_start)
        {
            if (row.observed_on.as_str(), row.recorded_at.as_str())
                >= (slot.observed_on.as_str(), slot.recorded_at.as_str())
            {
                *slot = row;
            }
        } else {
            best.push(row);
        }
    }
    Ok(best)
}

fn merged_weeks(manual: &[WeekMetric], sync: &[SyncWeek]) -> Vec<WeekRow> {
    let mut rows: Vec<WeekRow> = manual
        .iter()
        .map(|week| WeekRow {
            week_start: week.week_start.clone(),
            impressions: Some(week.impressions),
            views: Some(week.views),
            searches: Some(week.searches),
            connections: Some(week.connections),
            source: "manual".into(),
            observed_on: None,
            recorded_at: None,
            status: "manual".into(),
        })
        .collect();
    for row in sync {
        if rows.iter().any(|item| item.week_start == row.week_start) {
            continue;
        }
        let complete = row.impressions.is_some()
            && row.views.is_some()
            && row.searches.is_some()
            && row.connections.is_some();
        rows.push(WeekRow {
            week_start: row.week_start.clone(),
            impressions: row.impressions,
            views: row.views,
            searches: row.searches,
            connections: row.connections,
            source: "sync".into(),
            observed_on: Some(row.observed_on.clone()),
            recorded_at: if row.recorded_at.is_empty() {
                None
            } else {
                Some(row.recorded_at.clone())
            },
            status: if complete {
                "complete".into()
            } else {
                "partial".into()
            },
        });
    }
    rows.sort_by(|a, b| a.week_start.cmp(&b.week_start));
    rows
}

fn metric_delta(newer: Option<u32>, older: Option<u32>) -> Option<i64> {
    Some(i64::from(newer?) - i64::from(older?))
}

fn display_trends(weeks: &[WeekRow]) -> Vec<WeekTrend> {
    let mut trends = Vec::new();
    for pair in weeks.windows(2) {
        let Some(gap) = day_gap(&pair[0].week_start, &pair[1].week_start) else {
            continue;
        };
        if gap != 7 {
            continue;
        }
        trends.push(WeekTrend {
            week_start: pair[1].week_start.clone(),
            impressions_delta: metric_delta(pair[1].impressions, pair[0].impressions),
            views_delta: metric_delta(pair[1].views, pair[0].views),
            searches_delta: metric_delta(pair[1].searches, pair[0].searches),
            connections_delta: metric_delta(pair[1].connections, pair[0].connections),
        });
    }
    trends
}

fn day_gap(older: &str, newer: &str) -> Option<i64> {
    let older = parse_date(older).ok()?;
    let newer = parse_date(newer).ok()?;
    Some(newer.0 - older.0)
}

pub fn reminder_board(apps: &[ReminderSource], acks: &[String], today: Ymd) -> ReminderBoard {
    let mut overdue = Vec::new();
    let mut next = Vec::new();
    for app in apps {
        if !eligible(app) {
            continue;
        }
        let Some(applied) = app.applied.as_deref().and_then(|d| parse_date(d).ok()) else {
            continue;
        };
        for milestone in MILESTONES {
            let key = ack_key(&app.file_name, milestone);
            if acks.iter().any(|ack| ack == &key) {
                continue;
            }
            let due = add_business_days(applied, milestone);
            let item = ReminderItem {
                file_name: app.file_name.clone(),
                company: app.company.clone(),
                role: app.role.clone(),
                milestone,
                due_on: format_date(due),
                kind: if due.0 <= today.0 {
                    "overdue".into()
                } else {
                    "next".into()
                },
            };
            if due.0 <= today.0 {
                overdue.push(item);
            } else if !next
                .iter()
                .any(|n: &ReminderItem| n.file_name == app.file_name)
            {
                next.push(item);
            }
        }
    }
    overdue.sort_by(|a, b| a.due_on.cmp(&b.due_on).then(a.file_name.cmp(&b.file_name)));
    next.sort_by(|a, b| a.due_on.cmp(&b.due_on));
    ReminderBoard {
        overdue,
        next,
        assumptions: assumption_lines(),
    }
}

fn assumption_lines() -> Vec<String> {
    vec![
        "Dates use Australia/Brisbane (UTC+10, no daylight saving).".into(),
        "Business days are Monday–Friday. Public holidays are not skipped.".into(),
        "Day 0 is the applied date. Milestones are 5 and 10 business days after that.".into(),
        "Only awaiting applications with an applied date are included.".into(),
        "Closed, rejected, no-response, interview, and offer rows are treated as replied or finished.".into(),
        "Acknowledged milestones stay hidden. The note files are not modified.".into(),
    ]
}

fn eligible(app: &ReminderSource) -> bool {
    if app.file_name.trim().is_empty() {
        return false;
    }
    let status = app.status.trim();
    let bucket = app.bucket.trim();
    if matches!(
        status,
        "被拒" | "無回應" | "HR 電話" | "技術面試" | "最終面試" | "Offer" | "待投" | ""
    ) {
        return false;
    }
    if matches!(
        bucket,
        "closed" | "interview" | "offer" | "draft" | "flagged"
    ) {
        return false;
    }
    let folded = status.to_ascii_lowercase();
    if folded.contains("replied") || folded.contains("closed") {
        return false;
    }
    status == "已投遞" || bucket == "awaiting"
}

pub fn add_business_days(start: Ymd, days: u16) -> Ymd {
    let mut cursor = start;
    let mut left = days;
    while left > 0 {
        cursor = cursor.add_days(1);
        if cursor.weekday() < 5 {
            left -= 1;
        }
    }
    cursor
}

fn monday_of(date: &Ymd) -> Result<Ymd, String> {
    let back = i64::from(date.weekday());
    date.add_days(-back).checked()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ymd(i64);

impl Ymd {
    fn weekday(self) -> u16 {
        // Unix epoch Thursday. Monday = 0.
        ((self.0 + 3).rem_euclid(7)) as u16
    }

    fn add_days(self, days: i64) -> Ymd {
        Ymd(self.0 + days)
    }

    fn checked(self) -> Result<Ymd, String> {
        let (y, _, _) = civil_from_days(self.0);
        if !(1970..=2100).contains(&y) {
            return Err("date out of range".into());
        }
        Ok(self)
    }
}

fn parse_date(text: &str) -> Result<Ymd, String> {
    let parts: Vec<&str> = text.split('-').collect();
    if parts.len() != 3 {
        return Err("use YYYY-MM-DD".into());
    }
    let y: i32 = parts[0].parse().map_err(|_| "bad year")?;
    let m: u32 = parts[1].parse().map_err(|_| "bad month")?;
    let d: u32 = parts[2].parse().map_err(|_| "bad day")?;
    if !(1970..=2100).contains(&y) || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return Err("date out of range".into());
    }
    let days = days_from_civil(y, m, d);
    let (yy, mm, dd) = civil_from_days(days);
    if yy != y || mm != m || dd != d {
        return Err("invalid calendar date".into());
    }
    Ok(Ymd(days))
}

fn format_date(date: Ymd) -> String {
    let (y, m, d) = civil_from_days(date.0);
    format!("{y:04}-{m:02}-{d:02}")
}

fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = y as i64;
    let m = m as i64;
    let d = d as i64;
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m as u32, d as u32)
}

pub fn brisbane_today(unix_secs: i64) -> Ymd {
    Ymd(unix_secs.div_euclid(86_400)
        + if unix_secs.rem_euclid(86_400) + 10 * 3600 >= 86_400 {
            1
        } else {
            0
        })
}

fn today_iso(date: Ymd) -> String {
    format_date(date)
}

pub fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn nonempty(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn load_store(path: &Path) -> Result<Store, String> {
    if !path.exists() {
        return Ok(Store::default());
    }
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

fn save_store(path: &Path, store: &Store) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = serde_json::to_vec_pretty(store).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&tmp)
        .map_err(|e| e.to_string())?;
    file.write_all(&body).map_err(|e| e.to_string())?;
    file.flush().map_err(|e| e.to_string())?;
    drop(file);
    fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| e.to_string())?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn read_acks(path: &Path) -> Result<Vec<String>, String> {
    Ok(load_store(path)?.acks)
}

/// Rewrites vault overdue flags, unique follow-up counts, and the next action
/// from business-day reminders plus persisted acks. An explicit next date wins.
/// An empty application list is left untouched so funnel.csv totals stay as loaded.
pub fn align_job_followups(job: &mut JobHuntSummary, acks: &[String], today: Ymd) {
    if job.applications.is_empty() {
        return;
    }
    let mut due_count = 0usize;
    for row in &mut job.applications {
        let due = application_due(row, acks, today);
        row.overdue = due;
        if due {
            due_count += 1;
        }
    }
    job.followups_due = due_count;
    job.next_action = followup_next_action(due_count, job.applied_this_week, job.weekly_target);
}

fn application_due(row: &ApplicationRow, acks: &[String], today: Ymd) -> bool {
    let bucket = row.bucket.trim().to_ascii_lowercase();
    if bucket != "awaiting" && bucket != "interview" {
        return false;
    }
    if let Some(next) = row.next.as_deref().map(str::trim).filter(|d| !d.is_empty()) {
        return parse_date(next).is_ok_and(|date| date.0 <= today.0);
    }
    let source = ReminderSource {
        file_name: row.file_name.clone(),
        company: row.company.clone(),
        role: row.role.clone(),
        applied: row.applied.clone(),
        status: row.status.clone(),
        bucket: row.bucket.clone(),
    };
    if !eligible(&source) {
        return false;
    }
    let Some(applied) = source.applied.as_deref().and_then(|d| parse_date(d).ok()) else {
        return false;
    };
    MILESTONES.iter().any(|milestone| {
        let key = ack_key(&source.file_name, *milestone);
        if acks.iter().any(|ack| ack == &key) {
            return false;
        }
        add_business_days(applied, *milestone).0 <= today.0
    })
}

fn followup_next_action(
    followups_due: usize,
    applied_this_week: usize,
    weekly_target: usize,
) -> String {
    if followups_due > 0 {
        format!("今天有 {followups_due} 筆投遞到期需 Follow-up（回信或 LinkedIn 追蹤）！")
    } else if applied_this_week < weekly_target {
        let remaining = (weekly_target - applied_this_week).min(2);
        format!(
            "本週投遞 {applied_this_week}/{weekly_target}：再精準投 {remaining} 份 Brisbane / AU-Remote 職缺並用 funnel.py add 打卡！"
        )
    } else {
        "本週投遞目標達成！專注準備面試、刷 3/7 天 FSRS 系統設計卡並跟進回覆。".into()
    }
}

/// Applies a finished GitHub fetch. The store is read only after `fetched` is ready.
/// Callers keep the network outside this lock, which is the same one `handle` uses.
pub fn apply_radar_fetch(
    fetched: Result<Vec<PublicRepo>, String>,
    applications: Vec<ReminderSource>,
) -> Result<CareerToolsView, String> {
    let _guard = store_guard();
    let path = default_store_path()?;
    let mut store = load_store(&path)?;
    let radar_error = match fetched {
        Ok(repos) => {
            store.radar = repos;
            store.radar_fetched_at = Some(today_iso(brisbane_today(unix_now())));
            save_store(&path, &store)?;
            None
        }
        Err(err) => Some(err),
    };
    Ok(view(&store, &applications, radar_error, &path))
}

pub fn github_curl_args(url: &str) -> Vec<String> {
    vec![
        "-q".into(),
        "-fsS".into(),
        "--max-time".into(),
        "12".into(),
        "-H".into(),
        "Accept: application/vnd.github+json".into(),
        "-H".into(),
        "User-Agent: learnforge-career-tools".into(),
        url.into(),
    ]
}

pub fn fetch_public_repos() -> Result<Vec<PublicRepo>, String> {
    let url = format!(
        "https://api.github.com/users/{GITHUB_USER}/repos?per_page=12&sort=updated&type=public"
    );
    let output = Command::new("/usr/bin/curl")
        .args(github_curl_args(&url))
        .output()
        .map_err(|e| format!("refresh failed: {e}"))?;
    if !output.status.success() {
        return Err("GitHub refresh failed. Cached projects stay available.".into());
    }
    let body = String::from_utf8(output.stdout).map_err(|_| "GitHub response was not text")?;
    parse_public_repos(&body)
}

pub fn parse_public_repos(body: &str) -> Result<Vec<PublicRepo>, String> {
    let value: Value =
        serde_json::from_str(body).map_err(|_| "GitHub response was not a repo list")?;
    let rows = value
        .as_array()
        .ok_or("GitHub response was not a repo list")?;
    let mut repos = Vec::new();
    for row in rows {
        if row.get("private").and_then(Value::as_bool).unwrap_or(false) {
            continue;
        }
        if row.get("fork").and_then(Value::as_bool).unwrap_or(false) {
            continue;
        }
        let name = row.get("name").and_then(Value::as_str).unwrap_or("").trim();
        let html_url = row
            .get("html_url")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        if name.is_empty() || !html_url.starts_with(&format!("https://github.com/{GITHUB_USER}/")) {
            continue;
        }
        repos.push(PublicRepo {
            name: clip(name),
            description: clip(row.get("description").and_then(Value::as_str).unwrap_or("")),
            html_url: html_url.to_string(),
            language: clip(row.get("language").and_then(Value::as_str).unwrap_or("")),
            pushed_at: clip(row.get("pushed_at").and_then(Value::as_str).unwrap_or("")),
        });
    }
    Ok(repos)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn app(status: &str, bucket: &str, applied: &str) -> ReminderSource {
        ReminderSource {
            file_name: format!("{status}-{applied}.md"),
            company: "Example Co".into(),
            role: "Engineer".into(),
            applied: Some(applied.into()),
            status: status.into(),
            bucket: bucket.into(),
        }
    }

    #[test]
    fn friday_plus_one_business_day_is_monday() {
        let friday = parse_date("2026-12-11").unwrap();
        assert_eq!(friday.weekday(), 4);
        assert_eq!(format_date(add_business_days(friday, 1)), "2026-12-14");
        assert_eq!(format_date(add_business_days(friday, 5)), "2026-12-18");
        assert_eq!(format_date(add_business_days(friday, 10)), "2026-12-25");
    }

    #[test]
    fn reminders_skip_closed_and_replied_and_honor_ack() {
        let today = parse_date("2026-12-18").unwrap();
        let rows = vec![
            app("已投遞", "awaiting", "2026-12-11"),
            app("被拒", "closed", "2026-12-01"),
            app("HR 電話", "interview", "2026-12-01"),
            app("replied", "awaiting", "2026-12-01"),
        ];
        let board = reminder_board(&rows, &[], today);
        assert!(
            board
                .overdue
                .iter()
                .all(|item| item.file_name.starts_with("已投遞"))
        );
        assert!(board.overdue.iter().any(|item| item.milestone == 5));
        let acked = ack_key(&rows[0].file_name, 5);
        let after = reminder_board(&rows, &[acked], today);
        assert!(after.overdue.iter().all(|item| item.milestone != 5));
        assert!(!board.assumptions.is_empty());
    }

    fn sample_job(rows: Vec<ApplicationRow>, followups: usize) -> JobHuntSummary {
        JobHuntSummary {
            resume_score: None,
            linkedin_score: None,
            github_score: None,
            market_postings: 0,
            total_applied: rows.len(),
            applied_this_week: 1,
            weekly_target: 10,
            active_applications: rows.len(),
            interviews: 0,
            offers: 0,
            followups_due: followups,
            awaiting_reply: rows.len(),
            week_start: "2026-12-07".into(),
            applications: rows,
            flagged: Vec::new(),
            shortlist: Vec::new(),
            career_docs: Vec::new(),
            next_action: "old calendar nudge".into(),
            source_present: true,
        }
    }

    fn row(status: &str, bucket: &str, applied: &str, next: Option<&str>) -> ApplicationRow {
        ApplicationRow {
            file_name: format!("{status}-{applied}.md"),
            company: "Example Co".into(),
            role: "Engineer".into(),
            applied: Some(applied.into()),
            resume_version: "unknown".into(),
            status: status.into(),
            bucket: bucket.into(),
            next: next.map(str::to_string),
            overdue: true,
        }
    }

    #[test]
    fn friday_weekends_acks_and_next_date_drive_dashboard_dues() {
        let friday = parse_date("2026-12-11").unwrap();
        assert_eq!(friday.weekday(), 4);
        let applied = "2026-12-11";
        let mut waiting = sample_job(vec![row("已投遞", "awaiting", applied, None)], 1);
        align_job_followups(&mut waiting, &[], parse_date("2026-12-13").unwrap());
        assert!(!waiting.applications[0].overdue);
        assert_eq!(waiting.followups_due, 0);
        assert!(waiting.next_action.contains("本週投遞"));

        align_job_followups(&mut waiting, &[], parse_date("2026-12-16").unwrap());
        assert!(!waiting.applications[0].overdue);

        align_job_followups(&mut waiting, &[], parse_date("2026-12-18").unwrap());
        assert!(waiting.applications[0].overdue);
        assert_eq!(waiting.followups_due, 1);
        assert!(waiting.next_action.starts_with("今天有 1 筆"));

        let both = vec![
            ack_key(&waiting.applications[0].file_name, 5),
            ack_key(&waiting.applications[0].file_name, 10),
        ];
        align_job_followups(&mut waiting, &both, parse_date("2026-12-26").unwrap());
        assert!(!waiting.applications[0].overdue);
        assert_eq!(waiting.followups_due, 0);

        let mut dated = sample_job(
            vec![row("已投遞", "awaiting", "2026-12-01", Some("2026-12-20"))],
            1,
        );
        align_job_followups(&mut dated, &[], parse_date("2026-12-18").unwrap());
        assert!(!dated.applications[0].overdue);
        align_job_followups(&mut dated, &[], parse_date("2026-12-20").unwrap());
        assert!(dated.applications[0].overdue);

        let mut interview = sample_job(
            vec![row(
                "技術面試",
                "interview",
                "2026-12-01",
                Some("2026-12-18"),
            )],
            0,
        );
        align_job_followups(&mut interview, &both, parse_date("2026-12-18").unwrap());
        assert!(interview.applications[0].overdue);
        assert_eq!(interview.followups_due, 1);
        align_job_followups(&mut interview, &[], parse_date("2026-12-17").unwrap());
        assert!(!interview.applications[0].overdue);
    }

    #[test]
    fn closed_row_with_stale_next_is_not_due() {
        let mut job = sample_job(
            vec![row("被拒", "closed", "2026-12-01", Some("2026-12-01"))],
            1,
        );
        align_job_followups(&mut job, &[], parse_date("2026-12-18").unwrap());
        assert!(!job.applications[0].overdue);
        assert_eq!(job.followups_due, 0);
    }

    #[test]
    fn oversized_draft_is_rejected() {
        let mut store = Store::default();
        store.radar.push(PublicRepo {
            name: "demo".into(),
            description: String::new(),
            html_url: "https://github.com/Sheng-wei-Tsai/demo".into(),
            language: "Rust".into(),
            pushed_at: String::new(),
        });
        let err = save_draft(&mut store, "demo", &"x".repeat(3001)).unwrap_err();
        assert!(err.contains("3000"));
        save_draft(&mut store, "demo", &"x".repeat(3000)).unwrap();
        assert_eq!(store.drafts[0].1.chars().count(), 3000);
    }

    #[test]
    fn csv_followups_stay_when_there_are_no_vault_rows() {
        let mut job = sample_job(Vec::new(), 2);
        job.applications.clear();
        align_job_followups(&mut job, &[], parse_date("2026-12-18").unwrap());
        assert_eq!(job.followups_due, 2);
        assert_eq!(job.next_action, "old calendar nudge");
    }

    #[test]
    fn store_file_is_owner_read_write_and_curl_ignores_config() {
        let dir = std::env::temp_dir().join(format!(
            "lf-career-mode-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("career-tools.json");
        save_store(&path, &Store::default()).unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        let args = github_curl_args("https://api.github.com/users/example/repos");
        assert_eq!(args[0], "-q");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn week_edit_is_unique_and_trends_are_deltas() {
        let dir = std::env::temp_dir().join(format!(
            "lf-career-week-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("career-tools.json");
        let mut store = Store::default();
        upsert_week(
            &mut store,
            WeekInput {
                week_start: "2026-12-09".into(),
                impressions: 10,
                views: 2,
                searches: 1,
                connections: 0,
            },
        )
        .unwrap();
        upsert_week(
            &mut store,
            WeekInput {
                week_start: "2026-12-11".into(),
                impressions: 40,
                views: 5,
                searches: 1,
                connections: 2,
            },
        )
        .unwrap();
        upsert_week(
            &mut store,
            WeekInput {
                week_start: "2026-12-14".into(),
                impressions: 30,
                views: 9,
                searches: 4,
                connections: 1,
            },
        )
        .unwrap();
        assert_eq!(store.weeks.len(), 2);
        let sync_only = merged_weeks(
            &[],
            &[SyncWeek {
                week_start: "2026-12-07".into(),
                observed_on: "2026-12-09".into(),
                recorded_at: "2026-12-09T09:00:00+10:00".into(),
                impressions: Some(8),
                views: None,
                searches: Some(0),
                connections: None,
                status: "partial".into(),
            }],
        );
        assert_eq!(sync_only[0].views, None);
        assert_eq!(sync_only[0].searches, Some(0));
        assert_eq!(sync_only[0].source, "sync");
        let mixed = merged_weeks(&store.weeks, &{
            let mut extra = Vec::new();
            extra.push(SyncWeek {
                week_start: "2026-12-07".into(),
                observed_on: "2026-12-13".into(),
                recorded_at: "later".into(),
                impressions: Some(99),
                views: Some(99),
                searches: Some(99),
                connections: Some(99),
                status: "complete".into(),
            });
            extra.push(SyncWeek {
                week_start: "2026-12-21".into(),
                observed_on: "2026-12-21".into(),
                recorded_at: "gap".into(),
                impressions: Some(1),
                views: None,
                searches: None,
                connections: Some(0),
                status: "partial".into(),
            });
            extra
        });
        assert_eq!(
            mixed
                .iter()
                .find(|w| w.week_start == "2026-12-07")
                .unwrap()
                .source,
            "manual"
        );
        assert_eq!(
            mixed
                .iter()
                .find(|w| w.week_start == "2026-12-07")
                .unwrap()
                .impressions,
            Some(40)
        );
        assert_eq!(
            mixed
                .iter()
                .find(|w| w.week_start == "2026-12-21")
                .unwrap()
                .views,
            None
        );
        let adjacent = display_trends(&mixed);
        let into_gap_week = adjacent
            .iter()
            .find(|t| t.week_start == "2026-12-21")
            .unwrap();
        assert_eq!(into_gap_week.views_delta, None);
        assert_eq!(into_gap_week.searches_delta, None);
        assert_eq!(into_gap_week.connections_delta, Some(-1));
        let skipped = merged_weeks(
            &[WeekMetric {
                week_start: "2026-12-07".into(),
                impressions: 10,
                views: 2,
                searches: 1,
                connections: 0,
            }],
            &[SyncWeek {
                week_start: "2026-12-21".into(),
                observed_on: "2026-12-21".into(),
                recorded_at: "gap".into(),
                impressions: Some(1),
                views: Some(1),
                searches: Some(1),
                connections: Some(1),
                status: "complete".into(),
            }],
        );
        assert!(display_trends(&skipped).is_empty());
        assert_eq!(
            store
                .weeks
                .iter()
                .find(|w| w.week_start == "2026-12-07")
                .unwrap()
                .impressions,
            40
        );
        let trends = week_trends(&store);
        assert_eq!(trends[0].impressions_delta, Some(-10));
        save_store(&path, &store).unwrap();
        let loaded = load_store(&path).unwrap();
        assert_eq!(loaded.weeks.len(), 2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn linkedin_sync_script_uses_a_temp_dir() {
        let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/linkedin_sync.py");
        let output = Command::new("/usr/bin/python3")
            .arg(&script)
            .arg("--self-test")
            .output()
            .expect("python3");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn premium_zero_results_have_no_cost_per_result() {
        assert_eq!(cost_per_result(0.0, 0), None);
        assert_eq!(cost_per_result(39.99, 0), None);
        assert_eq!(cost_per_result(40.0, 2), Some(20.0));
        assert_eq!(cost_per_result(0.0, 3), Some(0.0));
        let mut store = Store::default();
        upsert_premium(
            &mut store,
            PremiumInput {
                id: None,
                kind: "trial".into(),
                start: "2026-12-01".into(),
                end: "2026-12-31".into(),
                cost_aud: 0.0,
                replies: 0,
                interviews: 1,
            },
        )
        .unwrap();
        let view = premium_view(&store.premium[0]);
        assert_eq!(view.cost_per_reply, None);
        assert_eq!(view.cost_per_interview, Some(0.0));
    }

    #[test]
    fn crm_roundtrip_and_draft_use_public_facts_only() {
        let dir = std::env::temp_dir().join(format!(
            "lf-career-crm-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("career-tools.json");
        let mut store = Store::default();
        upsert_contact(
            &mut store,
            ContactInput {
                id: None,
                company: "Northwind".into(),
                role: "Recruiter".into(),
                name: "Ada".into(),
                last_contact: "2026-12-01".into(),
                notes: "Asked for a portfolio link.".into(),
                next_action: "Send two project links".into(),
            },
        )
        .unwrap();
        let id = store.contacts[0].id.clone();
        store.contacts.retain(|c| c.id != id);
        assert!(store.contacts.is_empty());
        let body = r#"[{"name":"demo","private":false,"fork":false,"html_url":"https://github.com/Sheng-wei-Tsai/demo","description":"Queue monitor","language":"Rust","pushed_at":"2026-12-01T00:00:00Z"},{"name":"secret","private":true,"fork":false,"html_url":"https://github.com/Sheng-wei-Tsai/secret","description":"nope","language":"Go","pushed_at":""},{"name":"forked","private":false,"fork":true,"html_url":"https://github.com/Sheng-wei-Tsai/forked","description":"fork","language":null,"pushed_at":""}]"#;
        let repos = parse_public_repos(body).unwrap();
        assert_eq!(repos.len(), 1);
        let draft = linkedin_draft(&repos[0]);
        assert!(draft.contains("demo"));
        assert!(draft.contains("Queue monitor"));
        assert!(draft.contains("https://github.com/Sheng-wei-Tsai/demo"));
        assert!(!draft.contains("secret"));
        save_store(&path, &store).unwrap();
        assert!(load_store(&path).unwrap().contacts.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }
}
