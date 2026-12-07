pub mod courses;
pub mod job_hunt;

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
pub use courses::{
    CourseProgressView, CourseTrack, CoursesFile, infer_course_id_from_url, log_course_lesson,
};
pub use job_hunt::{
    FocusCard, INTERVIEW_FOCUS_NOTE, InterviewSkill, JobHuntSummary, VaultApplication, VaultStage,
    interview_skills, load_job_hunt_summary, load_vault_applications, render_interview_focus,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioFile {
    pub projects: Vec<TrackedProjectConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackedProjectConfig {
    pub id: String,
    pub name: String,
    pub role_focus: String,
    pub core_pain_solved: String,
    pub local_path: PathBuf,
    pub repo_url: Option<String>,
    pub live_url: Option<String>,
    #[serde(default)]
    pub demo_url: Option<String>,
    #[serde(default)]
    pub case_study_url: Option<String>,
    #[serde(default)]
    pub showcase: bool,
    pub target_stack: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadinessCheck {
    pub key: String,
    pub label: String,
    pub passed: bool,
    pub weight: u8,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectReadinessReport {
    pub id: String,
    pub name: String,
    pub role_focus: String,
    pub core_pain_solved: String,
    pub target_stack: Vec<String>,
    pub repo_url: Option<String>,
    pub live_url: Option<String>,
    pub demo_url: Option<String>,
    pub case_study_url: Option<String>,
    pub showcase: bool,
    pub completeness_pct: u8,
    pub ship_verdict: String,
    pub ready_to_deploy: bool,
    pub git_branch: Option<String>,
    pub uncommitted_files: usize,
    pub days_since_last_commit: Option<i64>,
    pub checks: Vec<ReadinessCheck>,
    pub concrete_next_step: String,
    pub improvements: Vec<String>,
}

impl PortfolioFile {
    pub fn load(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read portfolio config at {}", path.display()))?;
        toml::from_str(&raw).with_context(|| format!("invalid TOML in {}", path.display()))
    }
}

pub fn scan_portfolio(config: &PortfolioFile) -> Vec<ProjectReadinessReport> {
    config.projects.iter().map(scan_single_project).collect()
}

/// Evaluates objective ship-readiness directly from local repository evidence
/// (README, clean Git hygiene, tests, CI, architecture docs, deployability)
/// to guide shipping without over-engineering.
pub fn scan_single_project(cfg: &TrackedProjectConfig) -> ProjectReadinessReport {
    let root = &cfg.local_path;
    let exists = root.exists();

    let (git_branch, uncommitted_files, days_since_last_commit) = if exists {
        inspect_git(root)
    } else {
        (None, 0, None)
    };

    // 1. README clarity (15%)
    let readme_bytes = std::fs::metadata(root.join("README.md"))
        .map(|m| m.len())
        .unwrap_or(0);
    let has_readme = readme_bytes >= 300;

    // 2. Clean git hygiene (15%)
    let clean_git = git_branch.is_some() && uncommitted_files == 0;

    // 3. Automated tests present (20%)
    let test_file_count = if exists { count_test_files(root) } else { 0 };
    let has_tests = test_file_count > 0;

    // 4. CI workflow configured (15%)
    let has_ci = exists && has_ci_workflow(root);

    // 5. Architecture / PRD / ADR docs (15%)
    let has_docs = exists
        && (root.join("PRD.md").exists()
            || root.join("AGENTS.md").exists()
            || root.join("docs/adr").exists());

    // 6. Deployability & live demo URL (20%)
    let has_deploy_config = exists
        && (root.join("vercel.json").exists()
            || root.join("apps/desktop/vercel.json").exists()
            || root.join("Dockerfile").exists()
            || root.join("fly.toml").exists()
            || root.join("next.config.ts").exists()
            || root.join("next.config.mjs").exists()
            || root.join("next.config.js").exists());
    let has_live_url = cfg
        .live_url
        .as_deref()
        .is_some_and(|u| !u.trim().is_empty());
    let deploy_score_pass = has_live_url;
    let deploy_detail = if has_live_url {
        "Live URL configured and ready to share".to_string()
    } else if has_deploy_config {
        "Deploy config detected — ready to publish a live URL".to_string()
    } else {
        "No live URL or deploy config yet".to_string()
    };

    let checks = vec![
        ReadinessCheck {
            key: "readme".into(),
            label: "Clear README & Setup".into(),
            passed: has_readme,
            weight: 15,
            detail: if has_readme {
                format!("README.md ({readme_bytes} bytes)")
            } else {
                "Add a concise README: problem solved, what works, how to run".into()
            },
        },
        ReadinessCheck {
            key: "git".into(),
            label: "Clean Git Working Tree".into(),
            passed: clean_git,
            weight: 15,
            detail: match (&git_branch, uncommitted_files) {
                (Some(b), 0) => format!("Branch '{b}' clean"),
                (Some(b), n) => format!("Branch '{b}' has {n} uncommitted path(s)"),
                (None, _) => "Not a git repository yet".into(),
            },
        },
        ReadinessCheck {
            key: "tests".into(),
            label: "Automated Tests".into(),
            passed: has_tests,
            weight: 20,
            detail: if has_tests {
                format!("{test_file_count} test file(s)/module(s) detected")
            } else {
                "Add focused tests covering the 1 core user flow & failure path".into()
            },
        },
        ReadinessCheck {
            key: "ci".into(),
            label: "GitHub Actions CI".into(),
            passed: has_ci,
            weight: 15,
            detail: if has_ci {
                ".github/workflows CI detected".into()
            } else {
                "Add minimal build + test workflow so GitHub shows green checks".into()
            },
        },
        ReadinessCheck {
            key: "docs".into(),
            label: "PRD / ADR Decisions".into(),
            passed: has_docs,
            weight: 15,
            detail: if has_docs {
                "Architecture/PRD docs present".into()
            } else {
                "Add 1 short ADR explaining the hardest tradeoff (no fluff)".into()
            },
        },
        ReadinessCheck {
            key: "deploy".into(),
            label: "Live Demo Published".into(),
            passed: deploy_score_pass,
            weight: 20,
            detail: deploy_detail,
        },
    ];

    let mut completeness_pct: u8 = checks.iter().filter(|c| c.passed).map(|c| c.weight).sum();
    // Give partial credit (+10%) if deploy config is ready even before live_url is set
    if !has_live_url && has_deploy_config {
        completeness_pct = completeness_pct.saturating_add(10);
    }

    let mut improvements = Vec::new();
    if uncommitted_files > 0 {
        improvements.push(format!(
            "整理並提交目前的 {uncommitted_files} 個未提交變更，避免本機進度卡住無法部署。"
        ));
    }
    if !has_tests {
        improvements
            .push("針對『核心單一使用者流程』補上 3–5 個關鍵測試（不必追求 100% 覆蓋率）。".into());
    }
    if !has_ci {
        improvements
            .push("加上極簡 GitHub Actions CI（build + test），面試官看 repo 最吃這套。".into());
    }
    if !has_readme {
        improvements
            .push("補上簡潔英文 README：解決什麼痛點、Demo 連結、本機啟動指令與已知限制。".into());
    }
    if !has_live_url {
        improvements.push(
            "核心功能已夠完整時不要再加新功能，直接推上 Vercel / 公開網址並填入 live_url。".into(),
        );
    }

    let ready_to_deploy = has_readme && has_tests && (has_deploy_config || has_live_url);

    let (ship_verdict, concrete_next_step) = if has_live_url && completeness_pct >= 85 {
        (
            "SHIPPED & SHOWCASE-READY".into(),
            "已達求職展示標準！不要再過度堆功能，直接放進履歷並準備 2 分鐘架構口述。".into(),
        )
    } else if ready_to_deploy && !has_live_url {
        if uncommitted_files > 0 {
            (
                "READY TO COMMIT & DEPLOY".into(),
                format!(
                    "核心條件已達標（{completeness_pct}%）：先把 {uncommitted_files} 個變更 commit/push，立刻部署到線上取得 Demo 連結。"
                ),
            )
        } else {
            (
                "READY TO DEPLOY NOW".into(),
                "測試與設定都齊了！不要再加功能，現在就部署上線並把 live_url 填進 portfolio.toml。"
                    .into(),
            )
        }
    } else if completeness_pct >= 55 {
        let next = improvements
            .first()
            .cloned()
            .unwrap_or_else(|| "驗證一條完整端到端流程後即可部署。".into());
        ("ALMOST READY (1-2 FIXES)".into(), next)
    } else {
        let next = improvements
            .first()
            .cloned()
            .unwrap_or_else(|| "先鎖定唯一核心痛點，砍掉多餘功能，把最小可用流程跑通。".into());
        ("IN PROGRESS — KEEP SCOPE TIGHT".into(), next)
    };

    ProjectReadinessReport {
        id: cfg.id.clone(),
        name: cfg.name.clone(),
        role_focus: cfg.role_focus.clone(),
        core_pain_solved: cfg.core_pain_solved.clone(),
        target_stack: cfg.target_stack.clone(),
        repo_url: cfg.repo_url.clone(),
        live_url: cfg.live_url.clone(),
        demo_url: cfg.demo_url.clone(),
        case_study_url: cfg.case_study_url.clone(),
        showcase: cfg.showcase,
        completeness_pct,
        ship_verdict,
        ready_to_deploy,
        git_branch,
        uncommitted_files,
        days_since_last_commit,
        checks,
        concrete_next_step,
        improvements,
    }
}

fn inspect_git(root: &Path) -> (Option<String>, usize, Option<i64>) {
    let branch_out = Command::new("git")
        .args([
            "-C",
            root.to_str().unwrap_or("."),
            "rev-parse",
            "--abbrev-ref",
            "HEAD",
        ])
        .output();

    let branch = match branch_out {
        Ok(o) if o.status.success() => {
            let b = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if b.is_empty() { None } else { Some(b) }
        }
        _ => return (None, 0, None),
    };

    let status_out = Command::new("git")
        .args(["-C", root.to_str().unwrap_or("."), "status", "--porcelain"])
        .output();
    let uncommitted = match status_out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout)
            .lines()
            .filter(|l| !l.trim().is_empty())
            .count(),
        _ => 0,
    };

    let log_out = Command::new("git")
        .args([
            "-C",
            root.to_str().unwrap_or("."),
            "log",
            "-1",
            "--format=%ct",
        ])
        .output();
    let days_ago = match log_out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout)
            .trim()
            .parse::<i64>()
            .ok()
            .and_then(|ts| DateTime::<Utc>::from_timestamp(ts, 0))
            .map(|dt| (Utc::now() - dt).num_days().max(0)),
        _ => None,
    };

    (branch, uncommitted, days_ago)
}

fn has_ci_workflow(root: &Path) -> bool {
    let wf_dir = root.join(".github/workflows");
    if !wf_dir.is_dir() {
        return false;
    }
    std::fs::read_dir(wf_dir)
        .map(|entries| {
            entries.flatten().any(|e| {
                matches!(
                    e.path().extension().and_then(|s| s.to_str()),
                    Some("yml" | "yaml")
                )
            })
        })
        .unwrap_or(false)
}

fn count_test_files(root: &Path) -> usize {
    let mut count = 0usize;
    for entry in WalkDir::new(root)
        .max_depth(4)
        .into_iter()
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy();
            !matches!(
                name.as_ref(),
                ".git" | "node_modules" | "target" | "dist" | "build" | ".next" | ".venv"
            )
        })
        .flatten()
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if name.contains(".test.")
            || name.contains(".spec.")
            || name.ends_with("_test.go")
            || name.ends_with("_test.rs")
            || name.starts_with("test_")
        {
            count += 1;
            continue;
        }
        // Detect Rust inline #[cfg(test)] modules cleanly
        if name.ends_with(".rs")
            && let Ok(text) = std::fs::read_to_string(entry.path())
            && text.contains("#[cfg(test)]")
        {
            count += 1;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scores_minimal_shippable_project_objectively() {
        let tmp = std::env::temp_dir().join("learnforge-portfolio-test");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join(".github/workflows")).unwrap();
        std::fs::write(tmp.join("README.md"), "A".repeat(400)).unwrap();
        std::fs::write(tmp.join("PRD.md"), "# PRD").unwrap();
        std::fs::write(tmp.join("vercel.json"), "{}").unwrap();
        std::fs::write(tmp.join(".github/workflows/ci.yml"), "name: CI").unwrap();
        std::fs::write(tmp.join("app.test.ts"), "test('ok', () => {})").unwrap();

        let cfg = TrackedProjectConfig {
            id: "demo".into(),
            name: "Demo App".into(),
            role_focus: "Full-Stack".into(),
            core_pain_solved: "Solves one focused user problem.".into(),
            local_path: tmp.clone(),
            repo_url: None,
            live_url: None,
            demo_url: None,
            case_study_url: None,
            showcase: true,
            target_stack: vec!["TypeScript".into()],
        };

        let report = scan_single_project(&cfg);
        assert!(report.ready_to_deploy);
        assert!(report.completeness_pct >= 75);
        assert!(report.ship_verdict.contains("READY TO DEPLOY"));

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
