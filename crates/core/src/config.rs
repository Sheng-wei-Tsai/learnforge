use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub paths: PathsConfig,
    pub ai: AiConfig,
    pub guard: GuardConfig,
    pub media: MediaConfig,
    pub projects_focus: ProjectsFocusConfig,
    #[serde(default)]
    pub quality: QualityConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityConfig {
    pub min_signal_score: u8,
    pub block_hype_clickbait: bool,
}

impl Default for QualityConfig {
    fn default() -> Self {
        Self {
            min_signal_score: 65,
            block_hype_clickbait: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathsConfig {
    pub brain_dir: PathBuf,
    pub courses_dir: PathBuf,
    pub projects_dir: PathBuf,
    pub data_dir: PathBuf,
    #[serde(default = "default_job_search_dir")]
    pub job_search_dir: PathBuf,
}

fn default_job_search_dir() -> PathBuf {
    PathBuf::from("/Users/tsaishengwei/job-search")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiConfig {
    pub gemini_model: String,
    pub ollama_url: String,
    pub ollama_model: String,
    pub ollama_embed_model: String,
    pub ollama_keep_alive: String,
    pub daily_external_limit: usize,
    pub daily_local_course_limit: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuardConfig {
    pub max_ram_percent: f64,
    pub max_cpu_percent: f64,
    pub max_swap_used_gb: f64,
    pub min_battery_percent: f64,
    pub require_normal_memory_pressure: bool,
    pub fallback_to_cloud_when_busy: bool,
}

impl Default for GuardConfig {
    fn default() -> Self {
        Self {
            max_ram_percent: 75.0,
            max_cpu_percent: 70.0,
            max_swap_used_gb: 4.0,
            min_battery_percent: 30.0,
            require_normal_memory_pressure: true,
            fallback_to_cloud_when_busy: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaConfig {
    pub enable_clip_download: bool,
    pub clip_duration_secs: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectsFocusConfig {
    pub active: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourcesFile {
    pub sources: Vec<SourceConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceConfig {
    pub id: String,
    pub name: String,
    pub kind: SourceKind,
    pub target: String,
    pub skill_domain: SkillDomain,
    pub enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    YoutubeChannel,
    GithubRepo,
    LocalCourses,
    BrainRaw,
}

impl fmt::Display for SourceKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SourceKind::YoutubeChannel => write!(f, "youtube_channel"),
            SourceKind::GithubRepo => write!(f, "github_repo"),
            SourceKind::LocalCourses => write!(f, "local_courses"),
            SourceKind::BrainRaw => write!(f, "brain_raw"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillDomain {
    AiWorkflow,
    SystemDesign,
    DsaAlgorithms,
    ReverseEng,
    RustSystems,
    FrontendCraft,
}

impl fmt::Display for SkillDomain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SkillDomain::AiWorkflow => write!(f, "ai_workflow"),
            SkillDomain::SystemDesign => write!(f, "system_design"),
            SkillDomain::DsaAlgorithms => write!(f, "dsa_algorithms"),
            SkillDomain::ReverseEng => write!(f, "reverse_eng"),
            SkillDomain::RustSystems => write!(f, "rust_systems"),
            SkillDomain::FrontendCraft => write!(f, "frontend_craft"),
        }
    }
}

impl AppConfig {
    pub fn load(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read config at {}", path.display()))?;
        toml::from_str(&raw).with_context(|| format!("invalid TOML in {}", path.display()))
    }

    pub fn db_path(&self) -> PathBuf {
        self.paths.data_dir.join("learnforge.db")
    }
}

impl SourcesFile {
    pub fn load(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read sources at {}", path.display()))?;
        toml::from_str(&raw).with_context(|| format!("invalid TOML in {}", path.display()))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let serialized = toml::to_string_pretty(self)?;
        std::fs::write(path, serialized)
            .with_context(|| format!("failed to write sources at {}", path.display()))?;
        Ok(())
    }
}
