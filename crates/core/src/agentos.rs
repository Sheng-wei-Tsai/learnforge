//! Flat numeric snapshot for the local AIQuotaHub companion.
//! Values are numbers except `ollama_running`. No paths and no free text.

use crate::{GuardDecision, MemoryPressure, SystemSnapshot};
use anyhow::Result;
use serde::Serialize;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy)]
pub struct AgentOsJobCounts {
    pub applied_this_week: i64,
    pub weekly_target: i64,
    pub interviews: i64,
    pub followups_due: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentOsSnapshot {
    pub schema: u8,
    pub updated_at: i64,
    pub cpu_percent: f64,
    pub ram_percent: f64,
    pub ram_used_gb: f64,
    pub ram_total_gb: f64,
    pub ollama_mb: f64,
    pub ollama_running: bool,
    pub overloaded_events: i64,
    pub cloud_runs: i64,
    pub local_runs: i64,
    pub radar_count: i64,
    /// 0 normal, 1 warning, 2 critical, 3 unknown.
    pub memory_pressure: u8,
    /// 0 allow local, 1 fallback cloud, 2 defer.
    pub guard_public: u8,
    /// 0 allow local, 1 fallback cloud, 2 defer.
    pub guard_private: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applied_this_week: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weekly_target: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interviews: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub followups_due: Option<i64>,
}

impl AgentOsSnapshot {
    #[allow(clippy::too_many_arguments)]
    pub fn build(
        health: &SystemSnapshot,
        overloaded_events: i64,
        cloud_runs: i64,
        local_runs: i64,
        radar_count: i64,
        guard_public: &GuardDecision,
        guard_private: &GuardDecision,
        job: Option<AgentOsJobCounts>,
        updated_at: i64,
    ) -> Self {
        Self {
            schema: 1,
            updated_at,
            cpu_percent: health.cpu_usage_percent,
            ram_percent: health.ram_usage_percent,
            ram_used_gb: health.ram_used_gb,
            ram_total_gb: health.ram_total_gb,
            ollama_mb: health.ollama_rss_mb,
            ollama_running: health.ollama_running,
            overloaded_events,
            cloud_runs,
            local_runs,
            radar_count,
            memory_pressure: memory_pressure_code(health.memory_pressure),
            guard_public: guard_decision_code(guard_public),
            guard_private: guard_decision_code(guard_private),
            applied_this_week: job.map(|j| j.applied_this_week),
            weekly_target: job.map(|j| j.weekly_target),
            interviews: job.map(|j| j.interviews),
            followups_due: job.map(|j| j.followups_due),
        }
    }
}

pub fn memory_pressure_code(pressure: MemoryPressure) -> u8 {
    match pressure {
        MemoryPressure::Normal => 0,
        MemoryPressure::Warning => 1,
        MemoryPressure::Critical => 2,
        MemoryPressure::Unknown => 3,
    }
}

pub fn guard_decision_code(decision: &GuardDecision) -> u8 {
    match decision {
        GuardDecision::AllowLocal => 0,
        GuardDecision::FallbackCloud { .. } => 1,
        GuardDecision::Defer { .. } => 2,
    }
}

pub fn unix_seconds_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

pub fn agentos_json_path(home: &Path) -> PathBuf {
    home.join("Library/Application Support/LearnForge/agentos.json")
}

/// Atomically replace `path`. A newly created parent directory is mode 0700.
/// An existing directory is left unchanged. The file is mode 0600.
pub fn write_agentos_file(path: &Path, snapshot: &AgentOsSnapshot) -> Result<()> {
    let parent = path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .ok_or_else(|| anyhow::anyhow!("agentos snapshot needs a parent directory"))?;
    ensure_private_dir(parent)?;

    let tmp = parent.join(temp_snapshot_name());
    let write_result = (|| -> Result<()> {
        let mut file = open_private(&tmp)?;
        serde_json::to_writer(&mut file, snapshot)?;
        file.flush()?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
        }
        if let Ok(dir) = fs::File::open(parent) {
            let _ = dir.sync_all();
        }
        Ok(())
    })();
    if write_result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    write_result
}

fn temp_snapshot_name() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!(".agentos.{}.{nanos}.tmp", std::process::id())
}

fn ensure_private_dir(dir: &Path) -> Result<()> {
    if dir.is_dir() {
        return Ok(());
    }
    if let Some(parent) = dir.parent()
        && !parent.as_os_str().is_empty()
        && !parent.exists()
    {
        fs::create_dir_all(parent)?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        fs::DirBuilder::new().mode(0o700).create(dir)?;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    }
    #[cfg(not(unix))]
    {
        fs::create_dir(dir)?;
    }
    Ok(())
}

fn open_private(path: &Path) -> std::io::Result<fs::File> {
    let mut opts = OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let file = opts.open(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GuardDecision, MemoryPressure, ThermalLevel};
    use serde_json::Value;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct Cleanup(PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn temp_root(label: &str) -> (Cleanup, PathBuf) {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root =
            std::env::temp_dir().join(format!("lf-agentos-{label}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        (Cleanup(root.clone()), root)
    }

    fn health(pressure: MemoryPressure, ollama_running: bool) -> SystemSnapshot {
        SystemSnapshot {
            captured_at: chrono::DateTime::from_timestamp(1_765_000_000, 0).unwrap(),
            cpu_usage_percent: 12.5,
            ram_used_gb: 8.0,
            ram_total_gb: 16.0,
            ram_usage_percent: 50.0,
            swap_used_gb: 1.5,
            memory_pressure: pressure,
            thermal_level: ThermalLevel::Critical,
            on_ac_power: true,
            battery_percent: Some(88.0),
            ollama_running,
            ollama_rss_mb: 512.0,
            ollama_cpu_percent: 9.0,
        }
    }

    fn snapshot(job: Option<AgentOsJobCounts>, pressure: MemoryPressure) -> AgentOsSnapshot {
        AgentOsSnapshot::build(
            &health(pressure, true),
            4,
            7,
            2,
            3,
            &GuardDecision::FallbackCloud {
                reason: "do-not-leak /Users/secret/resume.txt".into(),
            },
            &GuardDecision::Defer {
                reason: "thermal text must stay out".into(),
            },
            job,
            1_765_000_000,
        )
    }

    fn parse_file(path: &Path) -> Value {
        let text = fs::read_to_string(path).unwrap();
        assert!(!text.contains("secret"), "{text}");
        assert!(!text.contains("resume"), "{text}");
        assert!(!text.contains("/Users"), "{text}");
        assert!(!text.contains("thermal"), "{text}");
        assert!(!text.contains("Critical"), "{text}");
        assert!(!text.contains("null"), "{text}");
        serde_json::from_str(&text).unwrap()
    }

    fn assert_flat_numbers(value: &Value) {
        let obj = value.as_object().unwrap();
        for (key, item) in obj {
            match item {
                Value::Number(_) => {}
                Value::Bool(_) => assert_eq!(key, "ollama_running"),
                other => panic!("{key} must be a number, got {other}"),
            }
        }
    }

    #[cfg(unix)]
    fn unix_mode(path: &Path) -> u32 {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    #[test]
    fn pressure_and_guard_codes_match_enums() {
        assert_eq!(memory_pressure_code(MemoryPressure::Normal), 0);
        assert_eq!(memory_pressure_code(MemoryPressure::Warning), 1);
        assert_eq!(memory_pressure_code(MemoryPressure::Critical), 2);
        assert_eq!(memory_pressure_code(MemoryPressure::Unknown), 3);
        assert_eq!(guard_decision_code(&GuardDecision::AllowLocal), 0);
        assert_eq!(
            guard_decision_code(&GuardDecision::FallbackCloud {
                reason: "kept out".into()
            }),
            1
        );
        assert_eq!(
            guard_decision_code(&GuardDecision::Defer {
                reason: "kept out".into()
            }),
            2
        );
    }

    #[test]
    fn zero_job_counts_stay_present_and_missing_job_is_omitted() {
        let (_cleanup, root) = temp_root("counts");
        let path = root.join("agentos.json");
        let zeros = AgentOsJobCounts {
            applied_this_week: 0,
            weekly_target: 0,
            interviews: 0,
            followups_due: 0,
        };
        write_agentos_file(&path, &snapshot(Some(zeros), MemoryPressure::Critical)).unwrap();
        let present = parse_file(&path);
        assert_flat_numbers(&present);
        assert_eq!(present["schema"].as_u64(), Some(1));
        assert_eq!(present["updated_at"].as_i64(), Some(1_765_000_000));
        assert_eq!(present["cpu_percent"].as_f64(), Some(12.5));
        assert_eq!(present["ram_percent"].as_f64(), Some(50.0));
        assert_eq!(present["ram_used_gb"].as_f64(), Some(8.0));
        assert_eq!(present["ram_total_gb"].as_f64(), Some(16.0));
        assert_eq!(present["ollama_mb"].as_f64(), Some(512.0));
        assert_eq!(present["ollama_running"].as_bool(), Some(true));
        assert_eq!(present["overloaded_events"].as_i64(), Some(4));
        assert_eq!(present["cloud_runs"].as_i64(), Some(7));
        assert_eq!(present["local_runs"].as_i64(), Some(2));
        assert_eq!(present["radar_count"].as_i64(), Some(3));
        assert_eq!(present["memory_pressure"].as_u64(), Some(2));
        assert_eq!(present["guard_public"].as_u64(), Some(1));
        assert_eq!(present["guard_private"].as_u64(), Some(2));
        assert_eq!(present["applied_this_week"].as_i64(), Some(0));
        assert_eq!(present["weekly_target"].as_i64(), Some(0));
        assert_eq!(present["interviews"].as_i64(), Some(0));
        assert_eq!(present["followups_due"].as_i64(), Some(0));

        write_agentos_file(&path, &snapshot(None, MemoryPressure::Normal)).unwrap();
        let missing = parse_file(&path);
        assert_flat_numbers(&missing);
        assert_eq!(missing["memory_pressure"].as_u64(), Some(0));
        assert_eq!(missing["guard_public"].as_u64(), Some(1));
        let obj = missing.as_object().unwrap();
        assert!(!obj.contains_key("applied_this_week"));
        assert!(!obj.contains_key("weekly_target"));
        assert!(!obj.contains_key("interviews"));
        assert!(!obj.contains_key("followups_due"));
        let names: Vec<_> = fs::read_dir(&root)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["agentos.json".to_string()]);
    }

    #[test]
    fn new_dir_is_0700_and_existing_dir_mode_stays() {
        let (_cleanup, root) = temp_root("modes");
        let existing = root.join("existing");
        fs::create_dir(&existing).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&existing, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let existing_file = existing.join("agentos.json");
        write_agentos_file(&existing_file, &snapshot(None, MemoryPressure::Warning)).unwrap();
        #[cfg(unix)]
        {
            assert_eq!(unix_mode(&existing), 0o755);
            assert_eq!(unix_mode(&existing_file), 0o600);
        }

        let ancestor = root.join("ancestor");
        fs::create_dir(&ancestor).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&ancestor, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let created = ancestor.join("LearnForge");
        let created_file = created.join("agentos.json");
        write_agentos_file(&created_file, &snapshot(None, MemoryPressure::Unknown)).unwrap();
        #[cfg(unix)]
        {
            assert_eq!(unix_mode(&ancestor), 0o755);
            assert_eq!(unix_mode(&created), 0o700);
            assert_eq!(unix_mode(&created_file), 0o600);
        }
        assert_eq!(
            parse_file(&created_file)["memory_pressure"].as_u64(),
            Some(3)
        );
    }

    #[test]
    fn failed_write_leaves_no_snapshot() {
        let (_cleanup, root) = temp_root("fail");
        let blocker = root.join("not-a-dir");
        fs::write(&blocker, b"x").unwrap();
        let err = write_agentos_file(
            &blocker.join("agentos.json"),
            &snapshot(None, MemoryPressure::Unknown),
        );
        assert!(err.is_err());
        assert!(!root.join("agentos.json").exists());
        let names: Vec<_> = fs::read_dir(&root)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["not-a-dir".to_string()]);
    }

    #[test]
    fn default_path_stays_under_application_support() {
        let home = Path::new("/tmp/lf-home-example");
        assert_eq!(
            agentos_json_path(home),
            home.join("Library/Application Support/LearnForge/agentos.json")
        );
    }
}
