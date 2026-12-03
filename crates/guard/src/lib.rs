use chrono::Utc;
use learnforge_core::{GuardConfig, GuardDecision, MemoryPressure, SystemSnapshot, ThermalLevel};
use std::process::Command;
use sysinfo::{
    CpuRefreshKind, MemoryRefreshKind, ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System,
};

/// Captures a live macOS telemetry snapshot using the same kernel signals
/// surfaced by Stats.app (Mach memory stats, CPU load, kern.memorystatus_vm_pressure_level,
/// pmset battery/thermal state, and Ollama process RSS/CPU).
pub fn capture_snapshot() -> SystemSnapshot {
    let mut sys = System::new_with_specifics(
        RefreshKind::nothing()
            .with_cpu(CpuRefreshKind::everything())
            .with_memory(MemoryRefreshKind::everything()),
    );

    // Brief pause for an accurate differential CPU measurement.
    std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
    sys.refresh_cpu_usage();
    sys.refresh_memory();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_memory().with_cpu(),
    );

    let cpu_usage_percent = sys.global_cpu_usage() as f64;
    let total_bytes = sys.total_memory() as f64;
    let used_bytes = sys.used_memory() as f64;
    let swap_used_bytes = sys.used_swap() as f64;

    let bytes_per_gb = 1024.0 * 1024.0 * 1024.0;
    let ram_total_gb = total_bytes / bytes_per_gb;
    let ram_used_gb = used_bytes / bytes_per_gb;
    let ram_usage_percent = if total_bytes > 0.0 {
        (used_bytes / total_bytes) * 100.0
    } else {
        0.0
    };
    let swap_used_gb = swap_used_bytes / bytes_per_gb;

    let mut ollama_running = false;
    let mut ollama_rss_bytes: u64 = 0;
    let mut ollama_cpu_percent: f64 = 0.0;

    for process in sys.processes().values() {
        let name = process.name().to_string_lossy().to_ascii_lowercase();
        if name.contains("ollama") {
            ollama_running = true;
            ollama_rss_bytes = ollama_rss_bytes.saturating_add(process.memory());
            ollama_cpu_percent += process.cpu_usage() as f64;
        }
    }

    let ollama_rss_mb = (ollama_rss_bytes as f64) / (1024.0 * 1024.0);
    let memory_pressure = read_macos_memory_pressure();
    let thermal_level = read_macos_thermal_level();
    let (on_ac_power, battery_percent) = read_macos_power_state();

    SystemSnapshot {
        captured_at: Utc::now(),
        cpu_usage_percent,
        ram_used_gb,
        ram_total_gb,
        ram_usage_percent,
        swap_used_gb,
        memory_pressure,
        thermal_level,
        on_ac_power,
        battery_percent,
        ollama_running,
        ollama_rss_mb,
        ollama_cpu_percent,
    }
}

/// Evaluates whether it is safe to run a local LLM task right now.
/// Private tasks NEVER fall back to cloud APIs; they defer until the Mac is idle.
pub fn evaluate_local_guard(
    snapshot: &SystemSnapshot,
    config: &GuardConfig,
    is_private: bool,
) -> GuardDecision {
    let mut reasons: Vec<String> = Vec::new();

    if config.require_normal_memory_pressure
        && matches!(
            snapshot.memory_pressure,
            MemoryPressure::Warning | MemoryPressure::Critical
        )
    {
        reasons.push(format!("memory pressure is {}", snapshot.memory_pressure));
    }

    if snapshot.ram_usage_percent > config.max_ram_percent {
        reasons.push(format!(
            "RAM {:.1}% > {:.1}% limit",
            snapshot.ram_usage_percent, config.max_ram_percent
        ));
    }

    if snapshot.cpu_usage_percent > config.max_cpu_percent {
        reasons.push(format!(
            "CPU {:.1}% > {:.1}% limit",
            snapshot.cpu_usage_percent, config.max_cpu_percent
        ));
    }

    if snapshot.swap_used_gb > config.max_swap_used_gb {
        reasons.push(format!(
            "Swap {:.2} GB > {:.2} GB limit",
            snapshot.swap_used_gb, config.max_swap_used_gb
        ));
    }

    if matches!(
        snapshot.thermal_level,
        ThermalLevel::Serious | ThermalLevel::Critical
    ) {
        reasons.push(format!("thermal level is {}", snapshot.thermal_level));
    }

    if !snapshot.on_ac_power
        && let Some(pct) = snapshot.battery_percent
        && pct < config.min_battery_percent
    {
        reasons.push(format!(
            "on battery ({:.0}% < {:.0}% threshold)",
            pct, config.min_battery_percent
        ));
    }

    if reasons.is_empty() {
        return GuardDecision::AllowLocal;
    }

    let reason = reasons.join("; ");
    if !is_private && config.fallback_to_cloud_when_busy {
        GuardDecision::FallbackCloud { reason }
    } else {
        GuardDecision::Defer { reason }
    }
}

#[cfg(target_os = "macos")]
fn read_macos_memory_pressure() -> MemoryPressure {
    let output = Command::new("/usr/sbin/sysctl")
        .args(["-n", "kern.memorystatus_vm_pressure_level"])
        .output();

    match output {
        Ok(out) if out.status.success() => {
            let val = String::from_utf8_lossy(&out.stdout).trim().to_string();
            match val.as_str() {
                "1" => MemoryPressure::Normal,
                "2" => MemoryPressure::Warning,
                "4" => MemoryPressure::Critical,
                _ => MemoryPressure::Unknown,
            }
        }
        _ => MemoryPressure::Unknown,
    }
}

#[cfg(not(target_os = "macos"))]
fn read_macos_memory_pressure() -> MemoryPressure {
    MemoryPressure::Unknown
}

#[cfg(target_os = "macos")]
fn read_macos_thermal_level() -> ThermalLevel {
    let output = Command::new("/usr/bin/pmset")
        .args(["-g", "therm"])
        .output();
    let Ok(out) = output else {
        return ThermalLevel::Unknown;
    };
    if !out.status.success() {
        return ThermalLevel::Unknown;
    }

    let text = String::from_utf8_lossy(&out.stdout);
    parse_pmset_therm(&text)
}

#[cfg(not(target_os = "macos"))]
fn read_macos_thermal_level() -> ThermalLevel {
    ThermalLevel::Unknown
}

pub fn parse_pmset_therm(text: &str) -> ThermalLevel {
    for line in text.lines() {
        if let Some((_, rhs)) = line.split_once("CPU_Speed_Limit")
            && let Some(num) = rhs
                .split(|c: char| !c.is_ascii_digit())
                .find(|s| !s.is_empty())
                .and_then(|s| s.parse::<u32>().ok())
        {
            return match num {
                95..=100 => ThermalLevel::Nominal,
                75..=94 => ThermalLevel::Fair,
                50..=74 => ThermalLevel::Serious,
                _ => ThermalLevel::Critical,
            };
        }
    }
    if text.contains("No thermal warning level") {
        ThermalLevel::Nominal
    } else {
        ThermalLevel::Unknown
    }
}

#[cfg(target_os = "macos")]
fn read_macos_power_state() -> (bool, Option<f64>) {
    let output = Command::new("/usr/bin/pmset").args(["-g", "batt"]).output();
    let Ok(out) = output else {
        return (true, None);
    };
    if !out.status.success() {
        return (true, None);
    }

    let text = String::from_utf8_lossy(&out.stdout);
    parse_pmset_batt(&text)
}

#[cfg(not(target_os = "macos"))]
fn read_macos_power_state() -> (bool, Option<f64>) {
    (true, None)
}

pub fn parse_pmset_batt(text: &str) -> (bool, Option<f64>) {
    let on_ac = text.contains("AC Power");
    let battery_pct = text.split_whitespace().find_map(|tok| {
        tok.trim_end_matches(';')
            .strip_suffix('%')
            .and_then(|n| n.parse::<f64>().ok())
    });
    (on_ac, battery_pct)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn healthy_snapshot() -> SystemSnapshot {
        SystemSnapshot {
            captured_at: Utc::now(),
            cpu_usage_percent: 22.0,
            ram_used_gb: 16.0,
            ram_total_gb: 36.0,
            ram_usage_percent: 44.4,
            swap_used_gb: 0.2,
            memory_pressure: MemoryPressure::Normal,
            thermal_level: ThermalLevel::Nominal,
            on_ac_power: true,
            battery_percent: Some(92.0),
            ollama_running: true,
            ollama_rss_mb: 120.0,
            ollama_cpu_percent: 0.5,
        }
    }

    #[test]
    fn allows_local_when_system_healthy() {
        let snap = healthy_snapshot();
        let cfg = GuardConfig::default();
        assert_eq!(
            evaluate_local_guard(&snap, &cfg, false),
            GuardDecision::AllowLocal
        );
        assert_eq!(
            evaluate_local_guard(&snap, &cfg, true),
            GuardDecision::AllowLocal
        );
    }

    #[test]
    fn falls_back_to_cloud_for_public_task_when_ram_high() {
        let mut snap = healthy_snapshot();
        snap.ram_usage_percent = 84.0;
        let cfg = GuardConfig::default();

        match evaluate_local_guard(&snap, &cfg, false) {
            GuardDecision::FallbackCloud { reason } => assert!(reason.contains("RAM")),
            other => panic!("expected FallbackCloud, got {other:?}"),
        }
    }

    #[test]
    fn never_sends_private_task_to_cloud_when_overloaded() {
        let mut snap = healthy_snapshot();
        snap.memory_pressure = MemoryPressure::Warning;
        let cfg = GuardConfig::default();

        match evaluate_local_guard(&snap, &cfg, true) {
            GuardDecision::Defer { reason } => assert!(reason.contains("memory pressure")),
            other => panic!("expected Defer for private task, got {other:?}"),
        }
    }

    #[test]
    fn parses_pmset_outputs() {
        let batt = "Now drawing from 'Battery Power'\n -InternalBattery-0 (id=1) 24%; discharging;";
        assert_eq!(parse_pmset_batt(batt), (false, Some(24.0)));

        let therm = "Note: No thermal warning level has been recorded\nCPU_Speed_Limit = 100";
        assert_eq!(parse_pmset_therm(therm), ThermalLevel::Nominal);
    }
}
