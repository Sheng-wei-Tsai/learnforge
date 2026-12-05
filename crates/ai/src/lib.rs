pub mod slop;

use anyhow::{Context, Result, anyhow};
use chrono::Utc;
use learnforge_core::{
    AppConfig, GuardDecision, ProjectHook, QuizDraft, RawItem, RealWorldCase, SynthesizedConcept,
    TelemetryRecord, slugify,
};
use learnforge_guard::{capture_snapshot, evaluate_local_guard};
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;
pub use slop::assess_slop_prefilter;
use std::process::Command;
use std::time::Instant;
use uuid::Uuid;

pub struct SynthesisOutput {
    pub concept: SynthesizedConcept,
    pub telemetry: TelemetryRecord,
}

pub struct HybridRouter {
    client: Client,
    config: AppConfig,
}

#[derive(Debug, Deserialize)]
struct RawConceptJson {
    title: String,
    #[serde(default = "default_category")]
    category: String,
    #[serde(default = "default_difficulty")]
    difficulty: String,
    #[serde(default = "default_signal_score")]
    signal_score: u8,
    #[serde(default)]
    slop_flags: Vec<String>,
    tldr: String,
    mental_model: String,
    mermaid_diagram: String,
    #[serde(default)]
    key_takeaways: Vec<String>,
    #[serde(default)]
    real_world_cases: Vec<RealWorldCase>,
    #[serde(default)]
    project_hooks: Vec<ProjectHook>,
    highlight_start_secs: Option<u32>,
    highlight_reason: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    related_topics: Vec<String>,
    #[serde(default)]
    quizzes: Vec<QuizDraft>,
}

fn default_category() -> String {
    "engineering".into()
}
fn default_difficulty() -> String {
    "intermediate".into()
}
fn default_signal_score() -> u8 {
    75
}

impl HybridRouter {
    pub fn new(config: AppConfig) -> Self {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(90))
            .build()
            .expect("failed to build reqwest client");
        Self { client, config }
    }

    pub async fn synthesize(
        &self,
        item: &RawItem,
        dry_run: bool,
        force_local: bool,
    ) -> Result<SynthesisOutput> {
        // Stage 1: Zero-cost deterministic Anti-Slop pre-filter
        let slop_check = assess_slop_prefilter(item, &self.config.quality);
        if slop_check.is_slop {
            return Err(anyhow!(
                "filtered as low-signal hype/slop (score {}/100 < {}): {}",
                slop_check.signal_score,
                self.config.quality.min_signal_score,
                slop_check.reasons.join("; ")
            ));
        }

        if dry_run {
            return Ok(self.synthesize_dry_run(item, slop_check.signal_score));
        }

        let gemini_key = resolve_gemini_api_key();

        let output = if !item.is_private && !force_local {
            if let Some(api_key) = gemini_key.as_deref() {
                self.call_gemini(item, api_key, "primary_cloud").await?
            } else {
                self.run_guarded_local(item, gemini_key.as_deref()).await?
            }
        } else {
            self.run_guarded_local(item, gemini_key.as_deref()).await?
        };

        // Stage 2: LLM Signal Judge gate
        if self.config.quality.block_hype_clickbait
            && output.concept.signal_score < self.config.quality.min_signal_score
        {
            return Err(anyhow!(
                "rejected by LLM signal judge (score {}/100): {:?}",
                output.concept.signal_score,
                output.concept.slop_flags
            ));
        }

        Ok(output)
    }

    async fn run_guarded_local(
        &self,
        item: &RawItem,
        gemini_key: Option<&str>,
    ) -> Result<SynthesisOutput> {
        let before = capture_snapshot();
        match evaluate_local_guard(&before, &self.config.guard, item.is_private) {
            GuardDecision::AllowLocal => self.call_ollama(item, before).await,
            GuardDecision::FallbackCloud { reason } => {
                if let Some(api_key) = gemini_key {
                    let mut out = self
                        .call_gemini(item, api_key, &format!("fallback_cloud: {reason}"))
                        .await?;
                    out.telemetry.overloaded = true;
                    Ok(out)
                } else {
                    Err(anyhow!(
                        "local model throttled ({reason}) and no GEMINI_API_KEY configured for fallback"
                    ))
                }
            }
            GuardDecision::Defer { reason } => Err(anyhow!(
                "deferred local inference to protect macOS performance: {reason}"
            )),
        }
    }

    async fn call_gemini(
        &self,
        item: &RawItem,
        api_key: &str,
        decision: &str,
    ) -> Result<SynthesisOutput> {
        let before = capture_snapshot();
        let started = Instant::now();
        let prompt = build_synthesis_prompt(item, &self.config.projects_focus.active);

        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            self.config.ai.gemini_model, api_key
        );

        let body = json!({
            "contents": [{ "parts": [{ "text": prompt }] }],
            "generationConfig": {
                "responseMimeType": "application/json",
                "temperature": 0.25
            }
        });

        let resp = self
            .client
            .post(&url)
            .json(&body)
            .send()
            .await
            .context("Gemini API request failed")?;

        if !resp.status().is_success() {
            let status = resp.status();
            let err_body = resp.text().await.unwrap_or_default();
            return Err(anyhow!("Gemini API HTTP {status}: {err_body}"));
        }

        let payload: serde_json::Value = resp.json().await?;
        let text = payload["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .ok_or_else(|| anyhow!("missing text in Gemini response"))?;

        let concept = parse_concept_json(text, item)?;
        let elapsed_ms = started.elapsed().as_millis() as u64;
        let after = capture_snapshot();

        let telemetry = TelemetryRecord {
            id: Uuid::new_v4().to_string(),
            recorded_at: Utc::now(),
            provider: "gemini".into(),
            model: self.config.ai.gemini_model.clone(),
            task_kind: "wiki_synthesis".into(),
            decision: decision.into(),
            latency_ms: elapsed_ms,
            ram_before_pct: before.ram_usage_percent,
            ram_after_pct: after.ram_usage_percent,
            ollama_rss_mb: after.ollama_rss_mb,
            cpu_before_pct: before.cpu_usage_percent,
            memory_pressure: before.memory_pressure.to_string(),
            overloaded: false,
        };

        Ok(SynthesisOutput { concept, telemetry })
    }

    async fn call_ollama(
        &self,
        item: &RawItem,
        before: learnforge_core::SystemSnapshot,
    ) -> Result<SynthesisOutput> {
        let started = Instant::now();
        let prompt = build_synthesis_prompt(item, &self.config.projects_focus.active);
        let url = format!(
            "{}/api/generate",
            self.config.ai.ollama_url.trim_end_matches('/')
        );

        let body = json!({
            "model": self.config.ai.ollama_model,
            "prompt": prompt,
            "stream": false,
            "format": "json",
            "keep_alive": self.config.ai.ollama_keep_alive
        });

        let resp = self
            .client
            .post(&url)
            .json(&body)
            .send()
            .await
            .context("Ollama request failed (is `ollama serve` running?)")?;

        if !resp.status().is_success() {
            let status = resp.status();
            let err_body = resp.text().await.unwrap_or_default();
            return Err(anyhow!("Ollama HTTP {status}: {err_body}"));
        }

        let payload: serde_json::Value = resp.json().await?;
        let text = payload["response"]
            .as_str()
            .ok_or_else(|| anyhow!("missing `response` field from Ollama"))?;

        let concept = parse_concept_json(text, item)?;
        let elapsed_ms = started.elapsed().as_millis() as u64;
        let after = capture_snapshot();
        let overloaded = after.ram_usage_percent > self.config.guard.max_ram_percent
            || matches!(
                after.memory_pressure,
                learnforge_core::MemoryPressure::Warning
                    | learnforge_core::MemoryPressure::Critical
            );

        let telemetry = TelemetryRecord {
            id: Uuid::new_v4().to_string(),
            recorded_at: Utc::now(),
            provider: "ollama".into(),
            model: self.config.ai.ollama_model.clone(),
            task_kind: "wiki_synthesis".into(),
            decision: "allow_local".into(),
            latency_ms: elapsed_ms,
            ram_before_pct: before.ram_usage_percent,
            ram_after_pct: after.ram_usage_percent,
            ollama_rss_mb: after.ollama_rss_mb.max(before.ollama_rss_mb),
            cpu_before_pct: before.cpu_usage_percent,
            memory_pressure: after.memory_pressure.to_string(),
            overloaded,
        };

        Ok(SynthesisOutput { concept, telemetry })
    }

    fn synthesize_dry_run(&self, item: &RawItem, signal_score: u8) -> SynthesisOutput {
        let snap = capture_snapshot();
        let slug = slugify(&item.title);
        let preview: String = item.content.chars().take(180).collect();
        let target_project = self
            .config
            .projects_focus
            .active
            .first()
            .cloned()
            .unwrap_or_else(|| "gradland".into());

        let concept = SynthesizedConcept {
            slug,
            title: item.title.clone(),
            skill_domain: item.skill_domain,
            category: item.skill_domain.to_string(),
            difficulty: "intermediate".into(),
            signal_score,
            slop_flags: vec![],
            tldr: format!(
                "[Dry-Run Preview] 來自 {}：{}",
                item.source_name,
                preview.trim()
            ),
            mental_model: "先拆解抽象概念的核心權衡，再對照真實業界系統案例與自己專案的套用點。".into(),
            mermaid_diagram: format!(
                "flowchart LR\n  Source[\"{}\"] --> Core[\"核心概念\"]\n  Core --> Prod[\"業界真實系統\"]\n  Core --> Project[\"{}\"]",
                item.source_name.replace('"', "'"),
                target_project
            ),
            key_takeaways: vec![
                "先釐清系統瓶頸與時間/空間權衡".into(),
                "透過真實生產環境案例把抽象概念具象化".into(),
            ],
            real_world_cases: vec![RealWorldCase {
                company_or_system: "Production Engineering Example".into(),
                problem: "單純直覺解法在資料量放大或高併發下容易成為效能瓶頸。".into(),
                how_concept_solves_it: "透過合適的資料結構或系統邊界設計，把複雜度與失敗半徑壓低。".into(),
                interview_pitch: "In production, I use this pattern when scaling bottlenecks appear and explain the trade-off between simplicity and throughput.".into(),
            }],
            project_hooks: vec![ProjectHook {
                project: target_project,
                idea: "在實作相關模組前，先檢視這張知識卡的架構權衡與業界案例。".into(),
            }],
            highlight_start_secs: Some(60),
            highlight_reason: Some("核心概念圖解段落".into()),
            tags: vec![item.skill_domain.to_string(), "dry-run".into()],
            related_topics: vec![],
            quizzes: vec![QuizDraft {
                question_type: "scenario".into(),
                prompt: format!("關於「{}」，下一步最應該驗證的核心風險是什麼？", item.title),
                options: vec![
                    "先釐清架構邊界、失敗模式與權衡".into(),
                    "直接重寫整個現有系統".into(),
                ],
                correct_index: 0,
                explanation: "先用最小實驗驗證核心假設，避免過度設計。".into(),
                xp_reward: 50,
            }],
        };

        let telemetry = TelemetryRecord {
            id: Uuid::new_v4().to_string(),
            recorded_at: Utc::now(),
            provider: "dry_run".into(),
            model: "deterministic".into(),
            task_kind: "wiki_synthesis".into(),
            decision: "dry_run".into(),
            latency_ms: 1,
            ram_before_pct: snap.ram_usage_percent,
            ram_after_pct: snap.ram_usage_percent,
            ollama_rss_mb: snap.ollama_rss_mb,
            cpu_before_pct: snap.cpu_usage_percent,
            memory_pressure: snap.memory_pressure.to_string(),
            overloaded: false,
        };

        SynthesisOutput { concept, telemetry }
    }
}

pub fn resolve_gemini_api_key() -> Option<String> {
    if let Ok(key) = std::env::var("GEMINI_API_KEY") {
        let trimmed = key.trim().to_string();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(out) = Command::new("/usr/bin/security")
            .args([
                "find-generic-password",
                "-s",
                "learnforge-gemini-api-key",
                "-w",
            ])
            .output()
            && out.status.success()
        {
            let key = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !key.is_empty() {
                return Some(key);
            }
        }
    }
    None
}

fn build_synthesis_prompt(item: &RawItem, active_projects: &[String]) -> String {
    let excerpt: String = item.content.chars().take(12_000).collect();
    let projects_list = active_projects.join(", ");
    format!(
        r#"You are LearnForge, a ruthless anti-slop technical editor AND master software engineering tutor helping a developer prepare for Software Engineer / Full-Stack / AI Engineer roles in Brisbane, Australia.

Your TWO strict duties:
1. ANTI-SLOP FILTER: Critically rate `signal_score` from 0 to 100.
   - Score < 60 if the content is generic AI hype, clickbait, surface-level tool promo, or fluff with no actionable architecture/code/trade-offs. Record why in `slop_flags`.
   - Score 75–100 if it teaches concrete engineering patterns, real system trade-offs, algorithms/data structures, or reproducible workflows.
2. CONCRETE REAL-WORLD CASES FOR ABSTRACT CONCEPTS:
   - Especially for System Design, Data Structures, Algorithms, Distributed Systems, or abstract software patterns: you MUST provide 1–2 concrete `real_world_cases` explaining WHICH real production system/product uses it (e.g., PostgreSQL, Discord, Stripe, Git, React Fiber, Uber, Redis, Cloudflare), WHAT broke without it, HOW the concept solves it, and a concise `interview_pitch` the user can say in an English technical interview.

Write explanations in Traditional Chinese (繁體中文) keeping English technical terms natural.

Source: {} ({})
Skill Domain: {}
Title: {}
URL/Path: {}
User's Active Projects: {}

Content:
{}

Return ONLY valid JSON matching this exact schema:
{{
  "title": "concise concept title",
  "category": "one of: ai_workflow | system_design | dsa_algorithms | fullstack | backend | rust_systems | reverse_eng | career_interview",
  "difficulty": "one of: foundational | intermediate | deep_dive",
  "signal_score": 85,
  "slop_flags": [],
  "tldr": "2-3 sentence summary in Traditional Chinese",
  "mental_model": "1-paragraph core mental model and trade-offs",
  "mermaid_diagram": "editorial Mermaid flowchart TD/LR or sequenceDiagram following diagram-design rules: 4-8 nodes max, short <=5 word labels (quote labels with special chars), no HTML tags, no code fences, highlight ONE focal node with: style NODE_ID fill:#115e59,color:#f0fdfa,stroke:#2dd4bf,stroke-width:1px",
  "key_takeaways": ["takeaway 1", "takeaway 2", "takeaway 3"],
  "real_world_cases": [
    {{
      "company_or_system": "e.g. Stripe / PostgreSQL / Discord / Git",
      "problem": "concrete real-world bottleneck in Traditional Chinese",
      "how_concept_solves_it": "exact mechanism solving it in Traditional Chinese",
      "interview_pitch": "1-2 crisp English sentences ready to use in a Brisbane engineering interview"
    }}
  ],
  "project_hooks": [{{"project": "one of the user's active projects", "idea": "concrete way to apply this concept"}}],
  "highlight_start_secs": 90,
  "highlight_reason": "why this moment is the key takeaway (or null if non-video)",
  "tags": ["searchable-tag-1", "searchable-tag-2", "searchable-tag-3"],
  "related_topics": ["related-slug-1"],
  "quizzes": [
    {{
      "question_type": "scenario",
      "prompt": "practical decision question in Traditional Chinese",
      "options": ["option A", "option B", "option C"],
      "correct_index": 0,
      "explanation": "clear explanation",
      "xp_reward": 50
    }}
  ]
}}"#,
        item.source_name,
        item.kind,
        item.skill_domain,
        item.title,
        item.url_or_path,
        projects_list,
        excerpt
    )
}

pub fn parse_concept_json(raw_text: &str, item: &RawItem) -> Result<SynthesizedConcept> {
    let trimmed = raw_text.trim();
    let stripped = trimmed
        .strip_prefix("```json")
        .or_else(|| trimmed.strip_prefix("```"))
        .unwrap_or(trimmed)
        .trim()
        .strip_suffix("```")
        .unwrap_or(trimmed)
        .trim();

    let parsed: RawConceptJson = serde_json::from_str(stripped)
        .with_context(|| format!("failed to parse AI JSON output: {stripped}"))?;

    Ok(SynthesizedConcept {
        slug: slugify(&parsed.title),
        title: parsed.title,
        skill_domain: item.skill_domain,
        category: parsed.category,
        difficulty: parsed.difficulty,
        signal_score: parsed.signal_score.min(100),
        slop_flags: parsed.slop_flags,
        tldr: parsed.tldr,
        mental_model: parsed.mental_model,
        mermaid_diagram: parsed.mermaid_diagram,
        key_takeaways: parsed.key_takeaways,
        real_world_cases: parsed.real_world_cases,
        project_hooks: parsed.project_hooks,
        highlight_start_secs: parsed.highlight_start_secs,
        highlight_reason: parsed.highlight_reason,
        tags: parsed.tags,
        related_topics: parsed.related_topics,
        quizzes: parsed.quizzes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use learnforge_core::{SkillDomain, SourceKind};

    #[test]
    fn parses_fenced_json_with_real_world_cases_and_signal_score() {
        let item = RawItem {
            id: "1".into(),
            source_id: "src".into(),
            source_name: "Test".into(),
            kind: SourceKind::GithubRepo,
            skill_domain: SkillDomain::DsaAlgorithms,
            title: "Trie Prefix Tree".into(),
            url_or_path: "https://github.com/example/repo".into(),
            content: "Prefix tree autocomplete".into(),
            content_hash: "abc".into(),
            duration_secs: None,
            is_private: false,
            fetched_at: Utc::now(),
        };

        let raw = r#"```json
        {
          "title": "Trie Prefix Tree",
          "category": "dsa_algorithms",
          "difficulty": "intermediate",
          "signal_score": 92,
          "slop_flags": [],
          "tldr": "O(L) prefix lookup for autocomplete and routing.",
          "mental_model": "Share common prefixes across tree edges.",
          "mermaid_diagram": "flowchart TD\n  Root --> A --> P --> P2[\"P (app)\"]",
          "key_takeaways": ["Lookup independent of dictionary size"],
          "real_world_cases": [{
            "company_or_system": "Cloudflare / HTTP Routers",
            "problem": "Linear route matching slows down with thousands of paths.",
            "how_concept_solves_it": "Radix Trie matches URL segments in O(path length).",
            "interview_pitch": "I'd use a compressed Radix Trie for URL routing or autocomplete because lookup scales with key length, not dataset size."
          }],
          "project_hooks": [{"project": "devfolio-advisor", "idea": "Fast tag autocomplete"}],
          "highlight_start_secs": null,
          "highlight_reason": null,
          "tags": ["dsa", "trie", "autocomplete"],
          "related_topics": ["radix-tree"],
          "quizzes": []
        }
        ```"#;

        let parsed = parse_concept_json(raw, &item).unwrap();
        assert_eq!(parsed.slug, "trie-prefix-tree");
        assert_eq!(parsed.signal_score, 92);
        assert_eq!(parsed.real_world_cases.len(), 1);
        assert_eq!(
            parsed.real_world_cases[0].company_or_system,
            "Cloudflare / HTTP Routers"
        );
    }
}
