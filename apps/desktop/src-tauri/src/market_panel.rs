//! Local market-review reader. Reads one generated JSON file and opens a fixed local page.
//! It does not touch personal applications.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const MAX_JOBS: usize = 8000;
const MAX_BYTES: usize = 16_000_000;
const MAX_SKILLS: usize = 24;
const LIST_CAP: usize = 40;

const ALLOWED_HOSTS: &[&str] = &[
    "greenhouse.io",
    "lever.co",
    "ashbyhq.com",
    "jobs.lever.co",
    "seek.com.au",
    "linkedin.com",
];

const US_TIMEZONES: &[&str] = &[
    "America/New_York",
    "America/Detroit",
    "America/Indiana/Indianapolis",
    "America/Indiana/Knox",
    "America/Indiana/Marengo",
    "America/Indiana/Petersburg",
    "America/Indiana/Tell_City",
    "America/Indiana/Vevay",
    "America/Indiana/Vincennes",
    "America/Indiana/Winamac",
    "America/Kentucky/Louisville",
    "America/Kentucky/Monticello",
    "America/Chicago",
    "America/Menominee",
    "America/North_Dakota/Beulah",
    "America/North_Dakota/Center",
    "America/North_Dakota/New_Salem",
    "America/Denver",
    "America/Boise",
    "America/Phoenix",
    "America/Los_Angeles",
    "America/Anchorage",
    "America/Juneau",
    "America/Metlakatla",
    "America/Nome",
    "America/Sitka",
    "America/Yakutat",
    "America/Adak",
    "Pacific/Honolulu",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum MarketRegion {
    Au,
    Tw,
    Us,
    Global,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WorkMode {
    Remote,
    Hybrid,
    Onsite,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JobLevel {
    Junior,
    Intern,
    Other,
}

#[derive(Debug, Deserialize)]
struct MarketFile {
    as_of: String,
    jobs: Vec<MarketJob>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MarketJob {
    pub region: MarketRegion,
    pub mode: WorkMode,
    pub level: JobLevel,
    pub company: String,
    pub title: String,
    pub location: String,
    pub url: String,
    pub skills: Vec<String>,
    pub updated: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MarketJobView {
    pub region: MarketRegion,
    pub mode: WorkMode,
    pub level: JobLevel,
    pub company: String,
    pub title: String,
    pub location: String,
    pub url: String,
    pub skills: Vec<String>,
    pub updated: String,
    pub can_open: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SkillCount {
    pub skill: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct MarketBoard {
    pub as_of: String,
    pub source_present: bool,
    pub message: Option<String>,
    pub confirmed_count: usize,
    pub unconfirmed_count: usize,
    pub confirmed: Vec<MarketJobView>,
    pub unconfirmed: Vec<MarketJobView>,
    pub skills: Vec<SkillCount>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Au,
    Tw,
    Us,
}

pub fn jobs_json_path(home: &Path) -> PathBuf {
    home.join("workspace/github.com/Vets-Who-Code/market-review/agentos-jobs.json")
}

pub fn index_html_path(home: &Path) -> PathBuf {
    home.join("workspace/github.com/Vets-Who-Code/index.html")
}

pub fn market_region_path(home: &Path) -> PathBuf {
    home.join("Library/Application Support/LearnForge/market-region.txt")
}

/// Shared Hub preference. `auto` means the UI may use the timezone proxy.
pub fn normalize_market_pref(value: &str) -> Result<&'static str, String> {
    match value.trim() {
        "auto" => Ok("auto"),
        "AU" => Ok("AU"),
        "TW" => Ok("TW"),
        "US" => Ok("US"),
        _ => Err("market preference must be auto, AU, TW, or US".into()),
    }
}

pub fn read_market_pref(path: &Path) -> String {
    let Ok(raw) = std::fs::read_to_string(path) else {
        return "auto".to_string();
    };
    normalize_market_pref(&raw).unwrap_or("auto").to_string()
}

pub fn write_market_pref(path: &Path, value: &str) -> Result<(), String> {
    let value = normalize_market_pref(value)?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("could not create market preference dir: {e}"))?;
    }
    let tmp = path.with_file_name(".market-region.txt.tmp");
    std::fs::write(&tmp, format!("{value}\n"))
        .map_err(|e| format!("could not write market preference: {e}"))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("could not save market preference: {e}"))?;
    Ok(())
}

pub fn index_file_url(path: &Path, focus: Focus) -> String {
    let hash = match focus {
        Focus::Au => "AU",
        Focus::Tw => "TW",
        Focus::Us => "US",
    };
    format!("file://{}#{hash}", path.display())
}

/// Timezone is only a market proxy. Australia/*, Asia/Taipei, and a fixed US list map.
/// Anything else returns None so the UI must ask.
pub fn region_from_timezone(tz: &str) -> Option<Focus> {
    let tz = tz.trim();
    if tz.starts_with("Australia/") && tz.len() > "Australia/".len() {
        return Some(Focus::Au);
    }
    if tz == "Asia/Taipei" {
        return Some(Focus::Tw);
    }
    if US_TIMEZONES.contains(&tz) {
        return Some(Focus::Us);
    }
    None
}

pub fn parse_focus(value: &str) -> Result<Focus, String> {
    match value.trim() {
        "AU" => Ok(Focus::Au),
        "TW" => Ok(Focus::Tw),
        "US" => Ok(Focus::Us),
        _ => Err("choose AU, TW, or US".into()),
    }
}

fn is_ymd(value: &str) -> bool {
    let b = value.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
        && value[5..7]
            .parse::<u8>()
            .is_ok_and(|m| (1..=12).contains(&m))
        && value[8..10]
            .parse::<u8>()
            .is_ok_and(|d| (1..=31).contains(&d))
}

fn clean_text(value: &str, max: usize) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(max)
        .collect()
}

fn validate_job(job: &MarketJob) -> Result<(), String> {
    if clean_text(&job.company, 80).is_empty() || clean_text(&job.title, 120).is_empty() {
        return Err("job needs company and title".into());
    }
    if !is_ymd(&job.updated) {
        return Err("job.updated must be YYYY-MM-DD".into());
    }
    if job.skills.len() > MAX_SKILLS {
        return Err("too many skills on one job".into());
    }
    if job.url.len() > 500 || job.url.chars().any(|c| c.is_whitespace()) {
        return Err("job url is not a single https url".into());
    }
    Ok(())
}

pub fn https_host_allowed(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    if rest.is_empty() || rest.contains('@') || rest.contains('\\') {
        return false;
    }
    let hostport = rest.split(['/', '?', '#']).next().unwrap_or("");
    if hostport.is_empty() || hostport.contains(':') {
        return false;
    }
    let host = hostport.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() || host.parse::<std::net::Ipv4Addr>().is_ok() {
        return false;
    }
    ALLOWED_HOSTS
        .iter()
        .any(|allowed| host == *allowed || host.ends_with(&format!(".{allowed}")))
}

fn view_job(job: &MarketJob) -> MarketJobView {
    MarketJobView {
        region: job.region,
        mode: job.mode,
        level: job.level,
        company: clean_text(&job.company, 80),
        title: clean_text(&job.title, 120),
        location: clean_text(&job.location, 80),
        url: job.url.clone(),
        skills: job
            .skills
            .iter()
            .map(|s| clean_text(s, 40))
            .filter(|s| !s.is_empty())
            .take(MAX_SKILLS)
            .collect(),
        updated: job.updated.clone(),
        can_open: https_host_allowed(&job.url),
    }
}

fn mode_ok(job: &MarketJob, mode: &str) -> bool {
    match mode {
        "all" => true,
        "remote" => job.mode == WorkMode::Remote,
        "hybrid" => job.mode == WorkMode::Hybrid,
        "onsite" => job.mode == WorkMode::Onsite,
        "unknown" => job.mode == WorkMode::Unknown,
        _ => false,
    }
}

fn level_ok(job: &MarketJob, level: &str) -> bool {
    match level {
        "all" => true,
        "junior" => job.level == JobLevel::Junior,
        "intern" => job.level == JobLevel::Intern,
        _ => false,
    }
}

fn search_ok(job: &MarketJob, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let hay = format!(
        "{} {} {} {}",
        job.company,
        job.title,
        job.location,
        job.skills.join(" ")
    )
    .to_lowercase();
    hay.contains(query)
}

fn focus_region(focus: Focus) -> MarketRegion {
    match focus {
        Focus::Au => MarketRegion::Au,
        Focus::Tw => MarketRegion::Tw,
        Focus::Us => MarketRegion::Us,
    }
}

/// Confirmed rows match the chosen market, or GLOBAL remote only.
/// A remote role locked to another country stays out.
/// UNKNOWN is returned separately and is not treated as eligible.
fn filter_board(
    file: &MarketFile,
    focus: Focus,
    mode: &str,
    level: &str,
    query: &str,
) -> MarketBoard {
    let query = query.trim().to_lowercase();
    let home = focus_region(focus);
    let mut confirmed = Vec::new();
    let mut unconfirmed = Vec::new();
    for job in &file.jobs {
        if !mode_ok(job, mode) || !level_ok(job, level) || !search_ok(job, &query) {
            continue;
        }
        match job.region {
            MarketRegion::Unknown => unconfirmed.push(view_job(job)),
            MarketRegion::Global => {
                if job.mode == WorkMode::Remote {
                    confirmed.push(view_job(job));
                }
            }
            region if region == home => confirmed.push(view_job(job)),
            _ => {}
        }
    }
    let skills = skill_counts(&confirmed);
    let confirmed_count = confirmed.len();
    let unconfirmed_count = unconfirmed.len();
    confirmed.truncate(LIST_CAP);
    unconfirmed.truncate(LIST_CAP);
    MarketBoard {
        as_of: file.as_of.clone(),
        source_present: true,
        message: None,
        confirmed_count,
        unconfirmed_count,
        confirmed,
        unconfirmed,
        skills,
    }
}

fn skill_counts(jobs: &[MarketJobView]) -> Vec<SkillCount> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for job in jobs {
        let mut seen = Vec::new();
        for skill in &job.skills {
            let key = skill.to_lowercase();
            if seen.contains(&key) {
                continue;
            }
            seen.push(key.clone());
            if let Some(slot) = counts.iter_mut().find(|(name, _)| name == &key) {
                slot.1 += 1;
            } else {
                counts.push((key, 1));
            }
        }
    }
    counts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    counts.truncate(8);
    counts
        .into_iter()
        .map(|(skill, count)| SkillCount { skill, count })
        .collect()
}

fn load_market_file(path: &Path) -> Result<MarketFile, String> {
    let raw = std::fs::read_to_string(path).map_err(|_| "market file is missing".to_string())?;
    if raw.len() > MAX_BYTES {
        return Err("market file is too large".into());
    }
    let file: MarketFile = serde_json::from_str(&raw)
        .map_err(|_| "market file json does not match the schema".to_string())?;
    if !is_ymd(&file.as_of) {
        return Err("as_of must be YYYY-MM-DD".into());
    }
    if file.jobs.len() > MAX_JOBS {
        return Err("too many jobs in market file".into());
    }
    for job in &file.jobs {
        validate_job(job)?;
    }
    Ok(file)
}

fn board_from_path(path: &Path, focus: Focus, mode: &str, level: &str, query: &str) -> MarketBoard {
    match load_market_file(path) {
        Ok(file) => filter_board(&file, focus, mode, level, query),
        Err(err) => MarketBoard {
            as_of: String::new(),
            source_present: false,
            message: Some(err),
            confirmed_count: 0,
            unconfirmed_count: 0,
            confirmed: Vec::new(),
            unconfirmed: Vec::new(),
            skills: Vec::new(),
        },
    }
}

fn home_dir() -> Result<PathBuf, String> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| "home unavailable".to_string())
}

#[tauri::command]
pub fn market_review(
    focus: String,
    mode: String,
    level: String,
    query: String,
) -> Result<MarketBoard, String> {
    let focus = parse_focus(&focus)?;
    let mode = match mode.as_str() {
        "all" | "remote" | "hybrid" | "onsite" | "unknown" => mode,
        _ => return Err("unknown work mode filter".into()),
    };
    let level = match level.as_str() {
        "all" | "junior" | "intern" => level,
        _ => return Err("unknown level filter".into()),
    };
    if query.chars().count() > 80 {
        return Err("search is too long".into());
    }
    let path = jobs_json_path(&home_dir()?);
    Ok(board_from_path(&path, focus, &mode, &level, &query))
}

#[tauri::command]
pub fn open_market_url(url: String) -> Result<(), String> {
    if !https_host_allowed(&url) {
        return Err("link host is not in the allow list".into());
    }
    let status = std::process::Command::new("/usr/bin/open")
        .arg(&url)
        .status()
        .map_err(|e| format!("could not open link: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("open link exited {}", status.code().unwrap_or(-1)))
    }
}

#[tauri::command]
pub fn read_market_region() -> Result<String, String> {
    Ok(read_market_pref(&market_region_path(&home_dir()?)))
}

#[tauri::command]
pub fn write_market_region(value: String) -> Result<(), String> {
    write_market_pref(&market_region_path(&home_dir()?), &value)
}

#[tauri::command]
pub fn open_market_index(focus: String) -> Result<(), String> {
    let focus = parse_focus(&focus)?;
    let path = index_html_path(&home_dir()?);
    if !path.is_file() {
        return Err("Vets-Who-Code/index.html is not on this Mac".into());
    }
    let url = index_file_url(&path, focus);
    let status = std::process::Command::new("/usr/bin/open")
        .arg(&url)
        .status()
        .map_err(|e| format!("could not open index: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("open index exited {}", status.code().unwrap_or(-1)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> &'static str {
        r#"{
          "as_of": "2026-12-13",
          "jobs": [
            {
              "region": "AU",
              "mode": "remote",
              "level": "junior",
              "company": "Reef",
              "title": "Junior Go",
              "location": "Brisbane",
              "url": "https://job-boards.greenhouse.io/reef/jobs/1",
              "skills": ["Go", "SQL"],
              "updated": "2026-12-01"
            },
            {
              "region": "TW",
              "mode": "remote",
              "level": "junior",
              "company": "Restricted",
              "title": "TW only",
              "location": "Taipei",
              "url": "https://jobs.lever.co/restricted/1",
              "skills": ["Go"],
              "updated": "2026-12-02"
            },
            {
              "region": "GLOBAL",
              "mode": "remote",
              "level": "junior",
              "company": "Wide",
              "title": "Remote junior",
              "location": "Anywhere",
              "url": "https://jobs.ashbyhq.com/wide/1",
              "skills": ["Rust", "Go"],
              "updated": "2026-12-03"
            },
            {
              "region": "UNKNOWN",
              "mode": "remote",
              "level": "junior",
              "company": "Maybe",
              "title": "Unconfirmed",
              "location": "",
              "url": "https://evil.example/job",
              "skills": ["Go"],
              "updated": "2026-12-04"
            },
            {
              "region": "US",
              "mode": "onsite",
              "level": "intern",
              "company": "Desk",
              "title": "Intern",
              "location": "Austin",
              "url": "https://www.linkedin.com/jobs/view/1",
              "skills": ["Python"],
              "updated": "2026-12-05"
            },
            {
              "region": "AU",
              "mode": "hybrid",
              "level": "other",
              "company": "Hybrid Co",
              "title": "Senior",
              "location": "Sydney",
              "url": "http://seek.com.au/not-https",
              "skills": ["Java"],
              "updated": "2026-12-06"
            }
          ]
        }"#
    }

    #[test]
    fn timezone_proxy_is_narrow() {
        assert_eq!(region_from_timezone("Australia/Brisbane"), Some(Focus::Au));
        assert_eq!(region_from_timezone("Australia/Lord_Howe"), Some(Focus::Au));
        assert_eq!(region_from_timezone("Asia/Taipei"), Some(Focus::Tw));
        assert_eq!(region_from_timezone("America/Los_Angeles"), Some(Focus::Us));
        assert_eq!(region_from_timezone("Pacific/Honolulu"), Some(Focus::Us));
        assert_eq!(region_from_timezone("Asia/Shanghai"), None);
        assert_eq!(region_from_timezone("Europe/London"), None);
        assert_eq!(region_from_timezone("America/Puerto_Rico"), None);
        assert_eq!(region_from_timezone("Australia/"), None);
    }

    #[test]
    fn remote_filter_keeps_home_and_global_and_splits_unknown() {
        let file: MarketFile = serde_json::from_str(sample()).unwrap();
        let board = filter_board(&file, Focus::Au, "remote", "junior", "");
        assert_eq!(board.confirmed_count, 2);
        assert_eq!(board.unconfirmed_count, 1);
        assert!(
            board
                .confirmed
                .iter()
                .any(|j| j.company == "Reef" && j.can_open)
        );
        assert!(board.confirmed.iter().any(|j| j.company == "Wide"));
        assert!(board.confirmed.iter().all(|j| j.company != "Restricted"));
        assert_eq!(board.unconfirmed[0].company, "Maybe");
        assert!(!board.unconfirmed[0].can_open);
        assert!(board.skills.iter().any(|s| s.skill == "go" && s.count == 2));
    }

    #[test]
    fn search_and_foreign_onsite_stay_out() {
        let file: MarketFile = serde_json::from_str(sample()).unwrap();
        let board = filter_board(&file, Focus::Au, "all", "all", "hybrid");
        assert_eq!(board.confirmed_count, 1);
        assert_eq!(board.confirmed[0].company, "Hybrid Co");
        assert!(!board.confirmed[0].can_open);
        let us = filter_board(&file, Focus::Us, "onsite", "intern", "");
        assert_eq!(us.confirmed_count, 1);
        assert!(us.confirmed[0].can_open);
        assert_eq!(
            filter_board(&file, Focus::Au, "onsite", "intern", "").confirmed_count,
            0
        );
    }

    #[test]
    fn allow_list_rejects_userinfo_and_http() {
        assert!(https_host_allowed("https://greenhouse.io/x"));
        assert!(https_host_allowed("https://jobs.lever.co/acme/1"));
        assert!(https_host_allowed("https://www.seek.com.au/job/1"));
        assert!(https_host_allowed("https://linkedin.com/jobs/view/1"));
        assert!(!https_host_allowed("http://greenhouse.io/x"));
        assert!(!https_host_allowed("https://user:pw@greenhouse.io/x"));
        assert!(!https_host_allowed("https://greenhouse.io.evil.com/x"));
        assert!(!https_host_allowed("https://evil.com/greenhouse.io"));
        assert!(!https_host_allowed("https://1.2.3.4/x"));
    }

    #[test]
    fn synthetic_file_roundtrip() {
        let dir = std::env::temp_dir().join(format!("market-panel-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("agentos-jobs.json");
        std::fs::write(&path, sample()).unwrap();
        let board = board_from_path(&path, Focus::Tw, "remote", "junior", "tw only");
        assert!(board.source_present);
        assert_eq!(board.as_of, "2026-12-13");
        assert_eq!(board.confirmed_count, 1);
        assert_eq!(board.confirmed[0].region, MarketRegion::Tw);
        let bad = dir.join("bad.json");
        std::fs::write(&bad, r#"{"as_of":"yesterday","jobs":[]}"#).unwrap();
        let missing = board_from_path(&bad, Focus::Au, "all", "all", "");
        assert!(!missing.source_present);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn shared_pref_roundtrip_allows_auto() {
        let dir = std::env::temp_dir().join(format!("market-pref-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("Library/Application Support/LearnForge/market-region.txt");
        assert_eq!(read_market_pref(&path), "auto");
        write_market_pref(&path, "AU").unwrap();
        assert_eq!(read_market_pref(&path), "AU");
        write_market_pref(&path, "auto").unwrap();
        assert_eq!(read_market_pref(&path), "auto");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "auto\n");
        assert!(write_market_pref(&path, "EU").is_err());
        std::fs::write(&path, "nope\n").unwrap();
        assert_eq!(read_market_pref(&path), "auto");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn index_url_uses_resolved_focus_hash() {
        let path = index_html_path(Path::new("/Users/me"));
        assert_eq!(
            index_file_url(&path, Focus::Au),
            "file:///Users/me/workspace/github.com/Vets-Who-Code/index.html#AU"
        );
        assert!(index_file_url(&path, Focus::Tw).ends_with("#TW"));
        assert!(index_file_url(&path, Focus::Us).ends_with("#US"));
    }

    #[test]
    fn file_allows_8000_jobs_and_ui_list_stays_capped() {
        let one = r#"{"region":"AU","mode":"remote","level":"junior","company":"C","title":"T","location":"","url":"https://greenhouse.io/j","skills":["Go"],"updated":"2026-12-01"}"#;
        let body = std::iter::repeat(one)
            .take(8000)
            .collect::<Vec<_>>()
            .join(",");
        let raw = format!(r#"{{"as_of":"2026-12-13","jobs":[{body}]}}"#);
        let file: MarketFile = serde_json::from_str(&raw).unwrap();
        assert_eq!(file.jobs.len(), MAX_JOBS);
        let board = filter_board(&file, Focus::Au, "all", "all", "");
        assert_eq!(board.confirmed_count, 8000);
        assert_eq!(board.confirmed.len(), LIST_CAP);
        let over = format!(
            r#"{{"as_of":"2026-12-13","jobs":[{}]}}"#,
            std::iter::repeat(one)
                .take(8001)
                .collect::<Vec<_>>()
                .join(",")
        );
        let dir = std::env::temp_dir().join(format!("market-cap-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("too-many.json");
        std::fs::write(&path, over).unwrap();
        let rejected = board_from_path(&path, Focus::Au, "all", "all", "");
        assert!(!rejected.source_present);
        assert_eq!(
            rejected.message.as_deref(),
            Some("too many jobs in market file")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
