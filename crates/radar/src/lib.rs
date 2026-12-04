use anyhow::{Context, Result};
use learnforge_core::AppConfig;
use learnforge_storage::{SearchHit, Store};
use notify::RecursiveMode;
use notify_debouncer_mini::new_debouncer;
use std::collections::HashSet;
use std::path::Path;
use std::process::Command;
use std::sync::mpsc::channel;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct HintMatch {
    pub project_name: String,
    pub relative_file: String,
    pub hit: SearchHit,
}

const IGNORED_SEGMENTS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    "dist",
    "build",
    ".next",
    ".venv",
    "data",
    "__pycache__",
];

const WATCHED_EXTENSIONS: &[&str] = &[
    "rs", "ts", "tsx", "js", "jsx", "py", "go", "sql", "md", "toml", "json", "lua",
];

const STOP_WORDS: &[&str] = &[
    "the",
    "and",
    "for",
    "with",
    "from",
    "import",
    "export",
    "const",
    "return",
    "function",
    "async",
    "await",
    "pub",
    "fn",
    "let",
    "mut",
    "impl",
    "struct",
    "enum",
    "match",
    "use",
    "true",
    "false",
    "null",
    "undefined",
    "class",
    "interface",
    "type",
    "src",
    "index",
    "main",
    "lib",
    "mod",
    "test",
    "tests",
    "string",
    "number",
    "bool",
    "void",
    "self",
    "this",
];

pub fn should_inspect_path(projects_dir: &Path, path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    let Ok(rel) = path.strip_prefix(projects_dir) else {
        return false;
    };
    for comp in rel.components() {
        let name = comp.as_os_str().to_string_lossy();
        if IGNORED_SEGMENTS.contains(&name.as_ref()) || name.starts_with('.') {
            return false;
        }
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    WATCHED_EXTENSIONS.contains(&ext.as_str())
}

/// Extracts project name, relative file path, and domain keywords from a local file
/// without sending any source code outside the Mac.
pub fn extract_context_keywords(
    projects_dir: &Path,
    path: &Path,
) -> Option<(String, String, String)> {
    let rel = path.strip_prefix(projects_dir).ok()?;
    let mut comps = rel.components();
    let project_name = comps.next()?.as_os_str().to_string_lossy().to_string();
    let rel_file = rel.to_string_lossy().to_string();

    let content = std::fs::read_to_string(path).unwrap_or_default();
    let snippet: String = content.chars().take(4096).collect();
    let combined = format!("{rel_file} {snippet}");

    let stop: HashSet<&str> = STOP_WORDS.iter().copied().collect();
    let mut seen = HashSet::new();
    let mut keywords = Vec::new();

    for raw_token in combined.split(|c: char| !c.is_ascii_alphanumeric()) {
        for part in split_camel_case(raw_token) {
            let lower = part.to_ascii_lowercase();
            if lower.len() < 4 || lower.len() > 32 || stop.contains(lower.as_str()) {
                continue;
            }
            if lower.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            if seen.insert(lower.clone()) {
                keywords.push(lower);
                if keywords.len() >= 12 {
                    break;
                }
            }
        }
        if keywords.len() >= 12 {
            break;
        }
    }

    if keywords.is_empty() {
        return None;
    }

    Some((project_name, rel_file, keywords.join(" ")))
}

fn split_camel_case(token: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut cur = String::new();
    for ch in token.chars() {
        if ch.is_ascii_uppercase()
            && !cur.is_empty()
            && cur.chars().last().is_some_and(|p| p.is_ascii_lowercase())
        {
            parts.push(std::mem::take(&mut cur));
        }
        cur.push(ch);
    }
    if !cur.is_empty() {
        parts.push(cur);
    }
    parts
}

/// Matches a changed project file against locally learned concepts (FTS5),
/// respecting anti-spam cooldowns (max 3 hints/day, 14-day per-concept cooldown).
pub fn evaluate_file_change(
    store: &Store,
    projects_dir: &Path,
    path: &Path,
    send_notification: bool,
) -> Result<Option<HintMatch>> {
    if !should_inspect_path(projects_dir, path) {
        return Ok(None);
    }

    let Some((project_name, relative_file, query)) = extract_context_keywords(projects_dir, path)
    else {
        return Ok(None);
    };

    // Never self-trigger on learnforge's own internal files.
    if project_name == "learnforge" {
        return Ok(None);
    }

    let hits = store.search_concepts(&query, 3)?;
    for hit in hits {
        if !store.can_emit_project_hint(&hit.slug, 3)? {
            continue;
        }

        store.record_project_hint(&project_name, &relative_file, &hit.slug, 0.80)?;
        if send_notification {
            let _ = send_macos_notification(
                &format!("LearnForge 專案靈感 · {project_name}"),
                &hit.title,
                &format!("在 {relative_file} 可能可以套用：{}", hit.tldr),
            );
        }

        return Ok(Some(HintMatch {
            project_name,
            relative_file,
            hit,
        }));
    }

    Ok(None)
}

/// Runs a low-overhead macOS FSEvents watcher over `projects_dir`.
pub fn run_watch_loop(cfg: &AppConfig, debounce_secs: u64, notify_os: bool) -> Result<()> {
    let projects_dir = &cfg.paths.projects_dir;
    if !projects_dir.exists() {
        anyhow::bail!("projects_dir does not exist: {}", projects_dir.display());
    }

    let (tx, rx) = channel();
    let mut debouncer = new_debouncer(Duration::from_secs(debounce_secs.max(3)), tx)
        .context("failed to initialize macOS FSEvents debouncer")?;

    debouncer
        .watcher()
        .watch(projects_dir, RecursiveMode::Recursive)
        .with_context(|| format!("failed to watch {}", projects_dir.display()))?;

    println!(
        "LearnForge Project Radar watching {} (debounce: {}s, max 3 hints/day)...",
        projects_dir.display(),
        debounce_secs.max(3)
    );

    let store = Store::open(&cfg.db_path())?;
    for event_res in rx {
        match event_res {
            Ok(events) => {
                let mut inspected = HashSet::new();
                for ev in events {
                    if inspected.insert(ev.path.clone()) {
                        match evaluate_file_change(&store, projects_dir, &ev.path, notify_os) {
                            Ok(Some(m)) => {
                                println!(
                                    "[hint] {} ({}) -> {} [{}]",
                                    m.project_name, m.relative_file, m.hit.title, m.hit.wiki_path
                                );
                            }
                            Ok(None) => {}
                            Err(err) => eprintln!("[radar warn] {err}"),
                        }
                    }
                }
            }
            Err(err) => eprintln!("[radar watch error] {err:?}"),
        }
    }

    Ok(())
}

pub fn send_macos_notification(title: &str, subtitle: &str, body: &str) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
        let script = format!(
            "display notification \"{}\" with title \"{}\" subtitle \"{}\"",
            esc(body),
            esc(title),
            esc(subtitle)
        );
        let _ = Command::new("/usr/bin/osascript")
            .args(["-e", &script])
            .status();
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (title, subtitle, body);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use learnforge_core::{ProjectHook, RawItem, SkillDomain, SourceKind, SynthesizedConcept};

    #[test]
    fn matches_project_file_to_learned_concept_with_cooldown() {
        let mut store = Store::open_in_memory().unwrap();
        let item = RawItem {
            id: "i1".into(),
            source_id: "yt".into(),
            source_name: "IBM Technology".into(),
            kind: SourceKind::YoutubeChannel,
            skill_domain: SkillDomain::SystemDesign,
            title: "Outbox Pattern".into(),
            url_or_path: "https://youtube.com/watch?v=1".into(),
            content: "outbox pattern".into(),
            content_hash: "h1".into(),
            duration_secs: None,
            is_private: false,
            fetched_at: Utc::now(),
        };
        let concept = SynthesizedConcept {
            slug: "outbox-pattern".into(),
            title: "Transactional Outbox Pattern".into(),
            skill_domain: SkillDomain::SystemDesign,
            category: "system_design".into(),
            difficulty: "intermediate".into(),
            signal_score: 90,
            slop_flags: vec![],
            tldr: "Prevent dual writes with an outbox table.".into(),
            mental_model: "Atomic write to outbox queue.".into(),
            mermaid_diagram: "flowchart LR\n  A --> B".into(),
            key_takeaways: vec![],
            real_world_cases: vec![],
            project_hooks: vec![ProjectHook {
                project: "gradland".into(),
                idea: "queue".into(),
            }],
            highlight_start_secs: None,
            highlight_reason: None,
            tags: vec!["outbox".into(), "webhook".into()],
            related_topics: vec![],
            quizzes: vec![],
        };
        store
            .save_concept(&item, &concept, "topics/outbox-pattern.md", None)
            .unwrap();

        let tmp = std::env::temp_dir().join("learnforge-radar-test");
        let proj_file = tmp.join("gradland/src/webhook_outbox.ts");
        std::fs::create_dir_all(proj_file.parent().unwrap()).unwrap();
        std::fs::write(
            &proj_file,
            "export async function publishOutboxWebhook() {}",
        )
        .unwrap();

        let first = evaluate_file_change(&store, &tmp, &proj_file, false).unwrap();
        assert!(first.is_some());
        assert_eq!(first.unwrap().hit.slug, "outbox-pattern");

        // Second immediate trigger is suppressed by 14-day per-concept cooldown
        let second = evaluate_file_change(&store, &tmp, &proj_file, false).unwrap();
        assert!(second.is_none());

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
