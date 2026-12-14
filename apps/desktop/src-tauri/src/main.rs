#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod career_tools;
mod generate_application;
mod market_panel;

use generate_application::{generate_application, reveal_path};
use market_panel::{
    market_review, open_market_index, open_market_url, read_market_region, write_market_region,
};

use learnforge_core::{
    AgentOsJobCounts, AgentOsSnapshot, AppConfig, GuardDecision, SystemSnapshot, agentos_json_path,
    unix_seconds_now, write_agentos_file,
};
use learnforge_game::{FlameAction, ReviewRating, SkillLevel};
use learnforge_guard::{capture_snapshot, evaluate_local_guard};
use learnforge_media::generate_narrated_short;
use learnforge_portfolio::job_hunt::{self, CareerBrief};
use learnforge_portfolio::{
    CourseProgressView, CoursesFile, JobHuntSummary, PortfolioFile, ProjectReadinessReport,
    load_job_hunt_summary, scan_portfolio,
};
use learnforge_storage::{
    ConceptSummary, ProjectHintRecord, RepoApplyOutcome, ReviewItem, SearchHit, SlopBlockedRecord,
    StatusSummary, Store, StoredQuiz, TelemetrySummary,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::{
    Manager, include_image,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

#[derive(Debug, Serialize)]
struct DashboardPayload {
    status: StatusSummary,
    skill_tree: Vec<SkillLevel>,
    concepts: Vec<ConceptSummary>,
    quizzes: Vec<StoredQuiz>,
    reviews: Vec<ReviewItem>,
    hints: Vec<ProjectHintRecord>,
    slop_log: Vec<SlopBlockedRecord>,
    projects: Vec<ProjectReadinessReport>,
    courses: Vec<CourseProgressView>,
    job_hunt: JobHuntSummary,
    health: SystemSnapshot,
    guard_public: String,
    guard_private: String,
    telemetry: TelemetrySummary,
    /// Local shortlist buckets from au_score.py. Absent when scoring did not succeed.
    au_counts: Option<AuCounts>,
    /// Set when AU scoring did not succeed. Score fields are cleared in that case.
    au_score_error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
struct AuCounts {
    au_count: i64,
    uncertain_count: i64,
    excluded_count: i64,
}

#[derive(Debug, Deserialize)]
struct AuScoreFile {
    resume: Option<f64>,
    linkedin: Option<f64>,
    github: Option<f64>,
    au_count: i64,
    uncertain_count: i64,
    excluded_count: i64,
}

fn find_config_file(filename: &str) -> Option<PathBuf> {
    let candidates = [
        PathBuf::from(format!("../../config/{filename}")),
        PathBuf::from(format!("config/{filename}")),
        PathBuf::from(format!(
            "/Users/tsaishengwei/workspace/github.com/Sheng-wei-Tsai/projects/learnforge/config/{filename}"
        )),
    ];
    candidates.into_iter().find(|p| p.exists())
}

fn load_config() -> Result<AppConfig, String> {
    let path = find_config_file("learnforge.toml")
        .ok_or_else(|| "could not locate config/learnforge.toml".to_string())?;
    AppConfig::load(&path).map_err(|e| e.to_string())
}

fn career_dir() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME").ok_or_else(|| "home unavailable".to_string())?;
    Ok(job_hunt::default_career_dir(std::path::Path::new(&home)))
}

fn count_as_i64(value: usize) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

/// Best-effort companion export. Failures stay local and never block refresh.
fn publish_agentos_snapshot(
    health: &SystemSnapshot,
    overloaded_events: i64,
    cloud_runs: i64,
    local_runs: i64,
    radar_count: usize,
    guard_public: &GuardDecision,
    guard_private: &GuardDecision,
    job_hunt: &JobHuntSummary,
) {
    let Some(home) = std::env::var_os("HOME") else {
        return;
    };
    let path = agentos_json_path(std::path::Path::new(&home));
    let job = job_hunt.source_present.then_some(AgentOsJobCounts {
        applied_this_week: count_as_i64(job_hunt.applied_this_week),
        weekly_target: count_as_i64(job_hunt.weekly_target),
        interviews: count_as_i64(job_hunt.interviews),
        followups_due: count_as_i64(job_hunt.followups_due),
    });
    let snapshot = AgentOsSnapshot::build(
        health,
        overloaded_events,
        cloud_runs,
        local_runs,
        count_as_i64(radar_count),
        guard_public,
        guard_private,
        job,
        unix_seconds_now(),
    );
    let _ = write_agentos_file(&path, &snapshot);
}

fn round_score(value: Option<f64>) -> Result<Option<i64>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    if !value.is_finite() {
        return Err("au score is not a finite number".into());
    }
    let rounded = value.round();
    if !(0.0..=100.0).contains(&rounded) {
        return Err("au score is outside 0–100".into());
    }
    Ok(Some(rounded as i64))
}

fn clear_legacy_scores(job_hunt: &mut JobHuntSummary) {
    job_hunt.resume_score = None;
    job_hunt.linkedin_score = None;
    job_hunt.github_score = None;
    job_hunt.market_postings = 0;
}

/// Runs the sibling `au_score.py` (supplied at build) with isolated stdlib python.
fn run_au_score(dir: &Path) -> Result<AuScoreFile, String> {
    let script = include_str!("au_score.py");
    let output = std::process::Command::new("/opt/homebrew/bin/python3")
        .arg("-I")
        .arg("-c")
        .arg(script)
        .arg(dir)
        .arg("--json")
        .output()
        .map_err(|e| format!("au score failed to start: {e}"))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        let line = err
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("non-zero exit");
        let code = output.status.code().unwrap_or(-1);
        return Err(format!("au score exited {code}: {line}"));
    }
    let stdout = String::from_utf8(output.stdout)
        .map_err(|_| "au score stdout was not utf-8".to_string())?;
    let parsed: AuScoreFile = serde_json::from_str(stdout.trim())
        .map_err(|_| "au score stdout was not the expected json".to_string())?;
    if parsed.au_count < 0 || parsed.uncertain_count < 0 || parsed.excluded_count < 0 {
        return Err("au score counts must be non-negative".into());
    }
    Ok(parsed)
}

fn apply_au_score(job_hunt: &mut JobHuntSummary, dir: &Path) -> Result<AuCounts, String> {
    let parsed = run_au_score(dir)?;
    job_hunt.resume_score = round_score(parsed.resume)?;
    job_hunt.linkedin_score = round_score(parsed.linkedin)?;
    job_hunt.github_score = round_score(parsed.github)?;
    job_hunt.market_postings = parsed.au_count;
    Ok(AuCounts {
        au_count: parsed.au_count,
        uncertain_count: parsed.uncertain_count,
        excluded_count: parsed.excluded_count,
    })
}

fn fmt_decision(decision: &GuardDecision) -> String {
    match decision {
        GuardDecision::AllowLocal => "OK — Safe for local Ollama".into(),
        GuardDecision::FallbackCloud { reason } => format!("Throttled -> Gemini ({reason})"),
        GuardDecision::Defer { reason } => format!("Deferred ({reason})"),
    }
}

#[tauri::command]
async fn career_tools(op: career_tools::CareerOp) -> Result<career_tools::CareerToolsView, String> {
    if let career_tools::CareerOp::RefreshRadar { applications } = op {
        let fetched = tauri::async_runtime::spawn_blocking(career_tools::fetch_public_repos)
            .await
            .map_err(|err| err.to_string())?;
        return tauri::async_runtime::spawn_blocking(move || {
            career_tools::apply_radar_fetch(fetched, applications)
        })
        .await
        .map_err(|err| err.to_string())?;
    }
    tauri::async_runtime::spawn_blocking(move || career_tools::handle(op))
        .await
        .map_err(|err| err.to_string())?
}

#[tauri::command]
fn get_dashboard_state() -> Result<DashboardPayload, String> {
    let cfg = load_config()?;
    let store = Store::open(&cfg.db_path()).map_err(|e| e.to_string())?;
    let health = capture_snapshot();
    let guard_public = evaluate_local_guard(&health, &cfg.guard, false);
    let guard_private = evaluate_local_guard(&health, &cfg.guard, true);

    let projects = find_config_file("portfolio.toml")
        .and_then(|p| PortfolioFile::load(&p).ok())
        .map(|p| scan_portfolio(&p))
        .unwrap_or_default();
    let courses = find_config_file("courses.toml")
        .and_then(|p| CoursesFile::load(&p).ok())
        .map(|c| c.views())
        .unwrap_or_default();
    let mut job_hunt = load_job_hunt_summary(&cfg.paths.job_search_dir, 10);
    let (au_counts, au_score_error) = match career_dir() {
        Ok(dir) => {
            job_hunt::merge_career_pack(&mut job_hunt, &dir);
            match apply_au_score(&mut job_hunt, &dir) {
                Ok(counts) => (Some(counts), None),
                Err(err) => {
                    clear_legacy_scores(&mut job_hunt);
                    (None, Some(err))
                }
            }
        }
        Err(err) => {
            clear_legacy_scores(&mut job_hunt);
            (None, Some(err))
        }
    };
    let acks = career_tools::default_store_path()
        .and_then(|path| career_tools::read_acks(&path))
        .unwrap_or_default();
    let today = career_tools::brisbane_today(career_tools::unix_now());
    career_tools::align_job_followups(&mut job_hunt, &acks, today);
    let status = store.status_summary().map_err(|e| e.to_string())?;
    let skill_tree = store.skill_tree().map_err(|e| e.to_string())?;
    let concepts = store.list_concepts(40).map_err(|e| e.to_string())?;
    let quizzes = store.list_recent_quizzes(24).map_err(|e| e.to_string())?;
    let reviews = store.upcoming_reviews(7).map_err(|e| e.to_string())?;
    let hints = store.recent_project_hints(10).map_err(|e| e.to_string())?;
    let slop_log = store.recent_slop_blocks(20).map_err(|e| e.to_string())?;
    let telemetry = store.telemetry_summary(7).map_err(|e| e.to_string())?;
    // Active radar hints are the ones still waiting for feedback.
    let radar_count = hints.iter().filter(|h| h.user_feedback.is_none()).count();
    publish_agentos_snapshot(
        &health,
        telemetry.overloaded_events,
        telemetry.cloud_runs,
        telemetry.local_runs,
        radar_count,
        &guard_public,
        &guard_private,
        &job_hunt,
    );

    Ok(DashboardPayload {
        status,
        skill_tree,
        concepts,
        quizzes,
        reviews,
        hints,
        slop_log,
        projects,
        courses,
        job_hunt,
        health,
        guard_public: fmt_decision(&guard_public),
        guard_private: fmt_decision(&guard_private),
        telemetry,
        au_counts,
        au_score_error,
    })
}

#[tauri::command]
fn open_au_rubric() -> Result<(), String> {
    let path = career_dir()?.join("RUBRIC.md");
    if !path.is_file() {
        return Err("RUBRIC.md is not in the career folder".into());
    }
    let status = std::process::Command::new("/usr/bin/open")
        .arg(&path)
        .status()
        .map_err(|e| format!("could not open rubric: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "open rubric exited {}",
            status.code().unwrap_or(-1)
        ))
    }
}

#[tauri::command]
fn save_job_application(file_name: String, status: String, next: String) -> Result<(), String> {
    let cfg = load_config()?;
    let next = {
        let trimmed = next.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    };
    job_hunt::save_application_status(
        &cfg.paths.job_search_dir,
        &file_name,
        status.trim(),
        next.as_deref(),
    )
}

#[tauri::command]
fn open_career_doc(alias: String) -> Result<(), String> {
    job_hunt::open_career_doc(&career_dir()?, alias.trim())
}

#[tauri::command]
fn career_brief(index: usize, track: String) -> Result<CareerBrief, String> {
    job_hunt::shortlist_brief(&career_dir()?, index, track.trim())
}

#[tauri::command]
fn search_wiki(query: String) -> Result<Vec<SearchHit>, String> {
    let cfg = load_config()?;
    let store = Store::open(&cfg.db_path()).map_err(|e| e.to_string())?;
    store.search_concepts(&query, 12).map_err(|e| e.to_string())
}

#[tauri::command]
fn complete_quiz(skill_domain: String, xp: i64, increment_stage: bool) -> Result<i64, String> {
    let cfg = load_config()?;
    let store = Store::open(&cfg.db_path()).map_err(|e| e.to_string())?;
    let quest = store
        .award_xp(xp, Some(&skill_domain), increment_stage)
        .map_err(|e| e.to_string())?;
    store
        .light_flame(FlameAction::FrontierQuiz)
        .map_err(|e| e.to_string())?;
    Ok(quest.xp_earned)
}

#[tauri::command]
fn apply_to_repo(slug: String, project: Option<String>) -> Result<RepoApplyOutcome, String> {
    let cfg = load_config()?;
    let store = Store::open(&cfg.db_path()).map_err(|e| e.to_string())?;
    store
        .apply_concept_to_repo(&slug, project.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn submit_review(slug: String, rating: String) -> Result<String, String> {
    let cfg = load_config()?;
    let mut store = Store::open(&cfg.db_path()).map_err(|e| e.to_string())?;
    let parsed = match rating.as_str() {
        "again" => ReviewRating::Again,
        "hard" => ReviewRating::Hard,
        "good" => ReviewRating::Good,
        "easy" => ReviewRating::Easy,
        _ => return Err("invalid rating".into()),
    };
    let next = store
        .submit_review(&slug, parsed)
        .map_err(|e| e.to_string())?;
    Ok(next.due_at.format("%Y-%m-%d").to_string())
}

#[tauri::command]
fn rate_hint(hint_id: String, feedback: String) -> Result<(), String> {
    let cfg = load_config()?;
    let store = Store::open(&cfg.db_path()).map_err(|e| e.to_string())?;
    store
        .rate_project_hint(&hint_id, &feedback)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn generate_short(slug: String) -> Result<String, String> {
    let cfg = load_config()?;
    let store = Store::open(&cfg.db_path()).map_err(|e| e.to_string())?;
    let concept = store
        .get_concept_by_slug(&slug)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("concept '{slug}' not found"))?;
    let path = generate_narrated_short(
        &concept.slug,
        &concept.title,
        &concept.skill_domain,
        &concept.tldr,
        &concept.mental_model,
        &cfg.paths.brain_dir,
    )
    .map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let show = MenuItem::with_id(app, "show", "Open LearnForge", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit LearnForge", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &quit])?;

            let _tray = TrayIconBuilder::new()
                .icon_templated(include_image!("icons/tray-icon.png"))
                .tooltip("LearnForge")
                .menu(&menu)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        if let Some(win) = tray.app_handle().get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                })
                .build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_dashboard_state,
            career_tools,
            market_review,
            generate_application,
            reveal_path,
            open_market_url,
            open_market_index,
            read_market_region,
            write_market_region,
            save_job_application,
            open_au_rubric,
            open_career_doc,
            career_brief,
            search_wiki,
            complete_quiz,
            apply_to_repo,
            submit_review,
            rate_hint,
            generate_short
        ])
        .run(tauri::generate_context!())
        .expect("error while running LearnForge desktop app");
}
