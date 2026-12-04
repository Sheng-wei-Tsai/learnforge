use crate::config::{SkillDomain, SourceKind};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawItem {
    pub id: String,
    pub source_id: String,
    pub source_name: String,
    pub kind: SourceKind,
    pub skill_domain: SkillDomain,
    pub title: String,
    pub url_or_path: String,
    pub content: String,
    pub content_hash: String,
    #[serde(default)]
    pub duration_secs: Option<u64>,
    pub is_private: bool,
    pub fetched_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectHook {
    pub project: String,
    pub idea: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealWorldCase {
    pub company_or_system: String,
    pub problem: String,
    pub how_concept_solves_it: String,
    pub interview_pitch: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlopAssessment {
    pub signal_score: u8,
    pub is_slop: bool,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuizDraft {
    pub question_type: String,
    pub prompt: String,
    pub options: Vec<String>,
    pub correct_index: usize,
    pub explanation: String,
    pub xp_reward: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SynthesizedConcept {
    pub slug: String,
    pub title: String,
    pub skill_domain: SkillDomain,
    pub category: String,
    pub difficulty: String,
    pub signal_score: u8,
    pub slop_flags: Vec<String>,
    pub tldr: String,
    pub mental_model: String,
    pub mermaid_diagram: String,
    pub key_takeaways: Vec<String>,
    pub real_world_cases: Vec<RealWorldCase>,
    pub project_hooks: Vec<ProjectHook>,
    pub highlight_start_secs: Option<u32>,
    pub highlight_reason: Option<String>,
    pub tags: Vec<String>,
    pub related_topics: Vec<String>,
    pub quizzes: Vec<QuizDraft>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryPressure {
    Normal,
    Warning,
    Critical,
    Unknown,
}

impl std::fmt::Display for MemoryPressure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MemoryPressure::Normal => write!(f, "Normal"),
            MemoryPressure::Warning => write!(f, "Warning"),
            MemoryPressure::Critical => write!(f, "Critical"),
            MemoryPressure::Unknown => write!(f, "Unknown"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThermalLevel {
    Nominal,
    Fair,
    Serious,
    Critical,
    Unknown,
}

impl std::fmt::Display for ThermalLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ThermalLevel::Nominal => write!(f, "Nominal"),
            ThermalLevel::Fair => write!(f, "Fair"),
            ThermalLevel::Serious => write!(f, "Serious"),
            ThermalLevel::Critical => write!(f, "Critical"),
            ThermalLevel::Unknown => write!(f, "Unknown"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemSnapshot {
    pub captured_at: DateTime<Utc>,
    pub cpu_usage_percent: f64,
    pub ram_used_gb: f64,
    pub ram_total_gb: f64,
    pub ram_usage_percent: f64,
    pub swap_used_gb: f64,
    pub memory_pressure: MemoryPressure,
    pub thermal_level: ThermalLevel,
    pub on_ac_power: bool,
    pub battery_percent: Option<f64>,
    pub ollama_running: bool,
    pub ollama_rss_mb: f64,
    pub ollama_cpu_percent: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GuardDecision {
    AllowLocal,
    FallbackCloud { reason: String },
    Defer { reason: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryRecord {
    pub id: String,
    pub recorded_at: DateTime<Utc>,
    pub provider: String,
    pub model: String,
    pub task_kind: String,
    pub decision: String,
    pub latency_ms: u64,
    pub ram_before_pct: f64,
    pub ram_after_pct: f64,
    pub ollama_rss_mb: f64,
    pub cpu_before_pct: f64,
    pub memory_pressure: String,
    pub overloaded: bool,
}
