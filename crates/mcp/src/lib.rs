use anyhow::Result;
use chrono::Utc;
use learnforge_core::{AppConfig, slugify};
use learnforge_storage::Store;
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};

/// Runs a standard JSON-RPC 2.0 MCP server over stdio so Claude Code, Cursor,
/// Codex, and Antigravity can query LearnForge's personal learning memory.
pub fn run_stdio_server(cfg: &AppConfig) -> Result<()> {
    let mut store = Store::open(&cfg.db_path())?;
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(err) => {
                let err_resp = json!({
                    "jsonrpc": "2.0",
                    "id": null,
                    "error": { "code": -32700, "message": format!("parse error: {err}") }
                });
                writeln!(stdout, "{err_resp}")?;
                stdout.flush()?;
                continue;
            }
        };

        if let Some(resp) = handle_request(&mut store, cfg, &req) {
            writeln!(stdout, "{resp}")?;
            stdout.flush()?;
        }
    }

    Ok(())
}

pub fn handle_request(store: &mut Store, cfg: &AppConfig, req: &Value) -> Option<Value> {
    let id = req.get("id").cloned();
    let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");

    // Notifications (no id) require no response.
    if id.is_none() && method.starts_with("notifications/") {
        return None;
    }

    let id_val = id.unwrap_or(Value::Null);

    match method {
        "initialize" => Some(json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "result": {
                "protocolVersion": "2024-11-05",
                "capabilities": { "tools": {} },
                "serverInfo": {
                    "name": "learnforge-mcp",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }
        })),
        "tools/list" => Some(json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "result": { "tools": tool_definitions() }
        })),
        "tools/call" => {
            let params = req.get("params").cloned().unwrap_or(Value::Null);
            let name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(json!({}));

            match dispatch_tool(store, cfg, name, &args) {
                Ok(text) => Some(json!({
                    "jsonrpc": "2.0",
                    "id": id_val,
                    "result": {
                        "content": [{ "type": "text", "text": text }]
                    }
                })),
                Err(err) => Some(json!({
                    "jsonrpc": "2.0",
                    "id": id_val,
                    "result": {
                        "isError": true,
                        "content": [{ "type": "text", "text": format!("error: {err}") }]
                    }
                })),
            }
        }
        _ => Some(json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "error": { "code": -32601, "message": format!("method not found: {method}") }
        })),
    }
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "recall_learned_concepts",
            "description": "Search the user's personal LearnForge Wiki & local course memory for concepts relevant to the current coding task or files.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Architecture topic, problem, or keywords" },
                    "current_files": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Optional list of active file paths being edited"
                    },
                    "limit": { "type": "integer", "default": 5 }
                },
                "required": ["query"]
            }
        },
        {
            "name": "get_today_learning_brief",
            "description": "Returns the user's current XP, streak, recent concepts, and upcoming Day 3/7 spaced-repetition reviews.",
            "inputSchema": {
                "type": "object",
                "properties": {}
            }
        },
        {
            "name": "mark_concept_applied",
            "description": "Record that the user applied a previously learned concept in an active project (+50 XP bonus and skill-tree progress).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "concept_slug": { "type": "string" },
                    "project_name": { "type": "string" },
                    "note": { "type": "string" }
                },
                "required": ["concept_slug", "project_name"]
            }
        },
        {
            "name": "drop_learning_seed",
            "description": "Save a URL, repo, or note into ~/workspace/brain/raw/ so LearnForge digests it in the next daily cycle.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "title": { "type": "string" },
                    "content": { "type": "string", "description": "URL, paper summary, or raw note" }
                },
                "required": ["title", "content"]
            }
        }
    ])
}

fn dispatch_tool(store: &mut Store, cfg: &AppConfig, name: &str, args: &Value) -> Result<String> {
    match name {
        "recall_learned_concepts" => {
            let query = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
            let files_str = args
                .get("current_files")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str())
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .unwrap_or_default();
            let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(5) as usize;
            let combined = format!("{query} {files_str}");
            let hits = store.search_concepts(&combined, limit)?;
            Ok(serde_json::to_string_pretty(&hits)?)
        }
        "get_today_learning_brief" => {
            let status = store.status_summary()?;
            let reviews = store.upcoming_reviews(7)?;
            let recent = store.list_concepts(5)?;
            Ok(serde_json::to_string_pretty(&json!({
                "status": status,
                "upcoming_reviews": reviews,
                "recent_concepts": recent
            }))?)
        }
        "mark_concept_applied" => {
            let slug = args
                .get("concept_slug")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("missing concept_slug"))?;
            let project = args
                .get("project_name")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("missing project_name"))?;
            let note = args
                .get("note")
                .and_then(|v| v.as_str())
                .unwrap_or("Applied in code");

            let concept = store
                .get_concept_by_slug(slug)?
                .ok_or_else(|| anyhow::anyhow!("concept '{slug}' not found"))?;
            let hint_id = store.record_project_hint(project, note, slug, 1.0)?;
            store.rate_project_hint(&hint_id, "helpful")?;
            let quest = store.award_xp(20, Some(&concept.skill_domain), true)?;
            Ok(serde_json::to_string_pretty(&json!({
                "applied": true,
                "concept": concept.title,
                "project": project,
                "xp_awarded": 50,
                "daily_quest": quest
            }))?)
        }
        "drop_learning_seed" => {
            let title = args
                .get("title")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("missing title"))?;
            let content = args
                .get("content")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("missing content"))?;

            let raw_dir = cfg.paths.brain_dir.join("raw");
            std::fs::create_dir_all(&raw_dir)?;
            let filename = format!("{}-{}.md", Utc::now().format("%Y%m%d"), slugify(title));
            let path = raw_dir.join(&filename);
            std::fs::write(&path, format!("# {title}\n\n{content}\n"))?;
            Ok(format!("Saved learning seed to {}", path.display()))
        }
        _ => anyhow::bail!("unknown tool: {name}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use learnforge_core::{
        AiConfig, GuardConfig, MediaConfig, PathsConfig, ProjectsFocusConfig, RawItem, SkillDomain,
        SourceKind, SynthesizedConcept,
    };
    use std::path::PathBuf;

    fn test_config() -> AppConfig {
        AppConfig {
            paths: PathsConfig {
                brain_dir: std::env::temp_dir().join("learnforge-mcp-test-brain"),
                courses_dir: PathBuf::from("/tmp"),
                projects_dir: PathBuf::from("/tmp"),
                data_dir: PathBuf::from("/tmp"),
                job_search_dir: PathBuf::from("/tmp"),
            },
            ai: AiConfig {
                gemini_model: "gemini-2.5-flash".into(),
                ollama_url: "http://127.0.0.1:11434".into(),
                ollama_model: "qwen2.5:7b".into(),
                ollama_embed_model: "bge-m3".into(),
                ollama_keep_alive: "0".into(),
                daily_external_limit: 3,
                daily_local_course_limit: 1,
            },
            guard: GuardConfig::default(),
            media: MediaConfig {
                enable_clip_download: false,
                clip_duration_secs: 75,
            },
            projects_focus: ProjectsFocusConfig {
                active: vec!["gradland".into()],
            },
            quality: learnforge_core::QualityConfig::default(),
        }
    }

    #[test]
    fn handles_mcp_initialize_list_and_recall() {
        let mut store = Store::open_in_memory().unwrap();
        let cfg = test_config();

        let item = RawItem {
            id: "1".into(),
            source_id: "s".into(),
            source_name: "AI Engineer".into(),
            kind: SourceKind::YoutubeChannel,
            skill_domain: SkillDomain::AiWorkflow,
            title: "Software Factory Pattern".into(),
            url_or_path: "https://example.com".into(),
            content: "Spec driven software factory".into(),
            content_hash: "h1".into(),
            duration_secs: None,
            is_private: false,
            fetched_at: Utc::now(),
        };
        let concept = SynthesizedConcept {
            slug: "software-factory".into(),
            title: "Software Factory Pattern".into(),
            skill_domain: SkillDomain::AiWorkflow,
            category: "ai_workflow".into(),
            difficulty: "intermediate".into(),
            signal_score: 88,
            slop_flags: vec![],
            tldr: "Separate specification, synthesis, and automated verification.".into(),
            mental_model: "Spec -> Agent -> Verifier loop.".into(),
            mermaid_diagram: "flowchart LR\n  Spec --> Agent --> Verify".into(),
            key_takeaways: vec![],
            real_world_cases: vec![],
            project_hooks: vec![],
            highlight_start_secs: None,
            highlight_reason: None,
            tags: vec!["software-factory".into()],
            related_topics: vec![],
            quizzes: vec![],
        };
        store
            .save_concept(&item, &concept, "topics/software-factory.md", None)
            .unwrap();

        let init = handle_request(
            &mut store,
            &cfg,
            &json!({"jsonrpc": "2.0", "id": 1, "method": "initialize"}),
        )
        .unwrap();
        assert_eq!(init["result"]["serverInfo"]["name"], "learnforge-mcp");

        let list = handle_request(
            &mut store,
            &cfg,
            &json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
        )
        .unwrap();
        assert_eq!(list["result"]["tools"].as_array().unwrap().len(), 4);

        let recall = handle_request(
            &mut store,
            &cfg,
            &json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": {
                    "name": "recall_learned_concepts",
                    "arguments": { "query": "software factory" }
                }
            }),
        )
        .unwrap();
        let text = recall["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("software-factory"));

        let applied = handle_request(
            &mut store,
            &cfg,
            &json!({
                "jsonrpc": "2.0",
                "id": 4,
                "method": "tools/call",
                "params": {
                    "name": "mark_concept_applied",
                    "arguments": { "concept_slug": "software-factory", "project_name": "gradland" }
                }
            }),
        )
        .unwrap();
        assert!(
            applied["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("\"xp_awarded\": 50")
        );
    }
}
