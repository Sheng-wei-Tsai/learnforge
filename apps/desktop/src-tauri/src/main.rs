#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use learnforge_core::{AppConfig, GuardDecision, SystemSnapshot};
use learnforge_game::{FlameAction, ReviewRating, SkillLevel};
use learnforge_guard::{capture_snapshot, evaluate_local_guard};
use learnforge_media::generate_narrated_short;
use learnforge_portfolio::{
    scan_portfolio, CourseProgressView, CoursesFile, JobHuntSummary, PortfolioFile,
    ProjectReadinessReport, load_job_hunt_summary,
};
use learnforge_storage::{
    ConceptSummary, ProjectHintRecord, RepoApplyOutcome, ReviewItem, SearchHit, SlopBlockedRecord,
    StatusSummary, Store, StoredQuiz, TelemetrySummary,
};
use serde::Serialize;
use std::path::PathBuf;
use tauri::{
    include_image,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager,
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

fn fmt_decision(decision: &GuardDecision) -> String {
    match decision {
        GuardDecision::AllowLocal => "OK — Safe for local Ollama".into(),
        GuardDecision::FallbackCloud { reason } => format!("Throttled -> Gemini ({reason})"),
        GuardDecision::Defer { reason } => format!("Deferred ({reason})"),
    }
}

#[tauri::command]
fn get_dashboard_state() -> Result<DashboardPayload, String> {
    let cfg = load_config()?;
    let store = Store::open(&cfg.db_path()).map_err(|e| e.to_string())?;
    let health = capture_snapshot();
    let guard_public = fmt_decision(&evaluate_local_guard(&health, &cfg.guard, false));
    let guard_private = fmt_decision(&evaluate_local_guard(&health, &cfg.guard, true));

    let projects = find_config_file("portfolio.toml")
        .and_then(|p| PortfolioFile::load(&p).ok())
        .map(|p| scan_portfolio(&p))
        .unwrap_or_default();
    let courses = find_config_file("courses.toml")
        .and_then(|p| CoursesFile::load(&p).ok())
        .map(|c| c.views())
        .unwrap_or_default();
    let job_hunt = load_job_hunt_summary(&cfg.paths.job_search_dir, 10);

    Ok(DashboardPayload {
        status: store.status_summary().map_err(|e| e.to_string())?,
        skill_tree: store.skill_tree().map_err(|e| e.to_string())?,
        concepts: store.list_concepts(40).map_err(|e| e.to_string())?,
        quizzes: store.list_recent_quizzes(24).map_err(|e| e.to_string())?,
        reviews: store.upcoming_reviews(7).map_err(|e| e.to_string())?,
        hints: store.recent_project_hints(10).map_err(|e| e.to_string())?,
        slop_log: store.recent_slop_blocks(20).map_err(|e| e.to_string())?,
        projects,
        courses,
        job_hunt,
        health,
        guard_public,
        guard_private,
        telemetry: store.telemetry_summary(7).map_err(|e| e.to_string())?,
    })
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
