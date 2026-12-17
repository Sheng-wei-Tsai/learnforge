//! Local resume + cover letter generation. Reads the market file, then runs tailor.py.
//! No network, no upload, and no writes to agentos-jobs.json.

use serde::Deserialize;
use serde::Serialize;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const PYTHON: &str = "/opt/homebrew/bin/python3";
const MAX_JOBS_BYTES: usize = 16_000_000;
const TAILOR_TIMEOUT: Duration = Duration::from_secs(60);
const EXPECTED_FILES: [&str; 8] = [
    "resume.md",
    "resume.docx",
    "resume.pdf",
    "cover-letter.md",
    "cover-letter.docx",
    "cover-letter.pdf",
    "draft.md",
    "evidence.json",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GenerateResult {
    pub out_dir: String,
    pub files: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct GenerateInputs {
    pub jobs: PathBuf,
    pub resume: PathBuf,
    pub tailor: PathBuf,
    pub agentos: PathBuf,
}

pub fn inputs_from_home(home: &Path) -> GenerateInputs {
    GenerateInputs {
        jobs: home.join("workspace/github.com/Vets-Who-Code/market-review/agentos-jobs.json"),
        resume: home.join("workspace/private/job-search/Brisbane-20261212/Latest/Henry-Tsai.md"),
        tailor: home.join("workspace/github.com/Vets-Who-Code/junior-search/tailor.py"),
        agentos: home.join("workspace/private/job-search/AgentOS"),
    }
}

pub fn slug(company: &str, role: &str) -> String {
    let company = slug_part(company);
    let role = slug_part(role);
    let joined = match (company.is_empty(), role.is_empty()) {
        (true, true) => "role".to_string(),
        (true, false) => role,
        (false, true) => company,
        (false, false) => format!("{company}-{role}"),
    };
    joined.chars().take(80).collect()
}

fn slug_part(value: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in value.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

pub fn folder_label(company: &str, role: &str) -> String {
    let company = label_part(company, 40);
    let role = label_part(role, 55);
    match (company.is_empty(), role.is_empty()) {
        (true, true) => "Role".to_string(),
        (true, false) => role,
        (false, true) => company,
        (false, false) => format!("{company} - {role}"),
    }
}

fn label_part(value: &str, max_chars: usize) -> String {
    let mut out = String::new();
    let mut prev_space = false;
    for c in value.chars() {
        let safe = c.is_alphanumeric()
            || matches!(c, ' ' | '-' | ',' | '&' | '+' | '#' | '.' | '(' | ')');
        if safe && !c.is_control() {
            if c == ' ' {
                if !prev_space && !out.is_empty() {
                    out.push(' ');
                    prev_space = true;
                }
            } else {
                out.push(c);
                prev_space = false;
            }
        } else if !prev_space && !out.is_empty() {
            out.push(' ');
            prev_space = true;
        }
    }
    let collapsed = out.replace("..", " ");
    let mut clean = String::new();
    let mut space = false;
    for c in collapsed.chars() {
        if c == ' ' {
            if !space && !clean.is_empty() {
                clean.push(' ');
                space = true;
            }
        } else {
            clean.push(c);
            space = false;
        }
    }
    clean
        .trim_matches(|c: char| c.is_whitespace() || c == '.' || c == '-')
        .chars()
        .take(max_chars)
        .collect::<String>()
        .trim_matches(|c: char| c.is_whitespace() || c == '.' || c == '-')
        .to_string()
}

pub fn leaf_dir(agentos: &Path, stamp: &str, company: &str, role: &str) -> Result<PathBuf, String> {
    if stamp.len() != 15
        || !stamp.as_bytes().iter().enumerate().all(|(i, b)| {
            if i == 8 {
                *b == b'-'
            } else {
                b.is_ascii_digit()
            }
        })
    {
        return Err("could not build an output folder".into());
    }
    Ok(agentos.join(format!("{} ({stamp})", folder_label(company, role))))
}

fn path_is_bad(path: &Path) -> bool {
    !path.is_absolute()
        || path.components().any(|component| {
            matches!(
                component,
                std::path::Component::ParentDir | std::path::Component::CurDir
            )
        })
}

fn real_dir(path: &Path) -> Result<(), String> {
    if path_is_bad(path) {
        return Err("could not prepare the AgentOS folder".into());
    }
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() || !meta.is_dir() => {
            Err("AgentOS folder is not available".into())
        }
        Ok(_) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err("could not prepare the AgentOS folder".into()),
    }
}

pub fn agentos_guard(home: &Path, path: &Path) -> Result<PathBuf, String> {
    let root = inputs_from_home(home).agentos;
    if path_is_bad(&root) || path_is_bad(path) {
        return Err("that path is outside the AgentOS folder".into());
    }
    let root_meta = std::fs::symlink_metadata(&root)
        .map_err(|_| "AgentOS folder is not available".to_string())?;
    if root_meta.file_type().is_symlink() || !root_meta.is_dir() {
        return Err("AgentOS folder is not available".into());
    }
    let target_meta =
        std::fs::symlink_metadata(path).map_err(|_| "that file is not available".to_string())?;
    if target_meta.file_type().is_symlink() {
        return Err("that path is outside the AgentOS folder".into());
    }
    let root =
        std::fs::canonicalize(&root).map_err(|_| "AgentOS folder is not available".to_string())?;
    let target =
        std::fs::canonicalize(path).map_err(|_| "that file is not available".to_string())?;
    if target != root && !target.starts_with(&root) {
        return Err("that path is outside the AgentOS folder".into());
    }
    Ok(target)
}

#[derive(Debug, Deserialize)]
struct JobsFile {
    jobs: Vec<JobRow>,
}

#[derive(Debug, Deserialize)]
struct JobRow {
    company: String,
    #[serde(alias = "role")]
    title: String,
    url: String,
}

fn find_job(jobs_path: &Path, job_url: &str) -> Result<(String, String), String> {
    let url = job_url.trim();
    if url.is_empty()
        || url.chars().any(|c| c.is_whitespace() || c.is_control())
        || url.starts_with('-')
    {
        return Err("that job url is not in the local market file".into());
    }
    let mut file = File::open(jobs_path).map_err(|_| "market file is missing".to_string())?;
    let mut raw = String::new();
    file.read_to_string(&mut raw)
        .map_err(|_| "market file could not be read".to_string())?;
    if raw.len() > MAX_JOBS_BYTES {
        return Err("market file is too large".into());
    }
    let parsed: JobsFile =
        serde_json::from_str(&raw).map_err(|_| "market file could not be read".to_string())?;
    parsed
        .jobs
        .into_iter()
        .find(|job| job.url.trim() == url)
        .map(|job| (job.company, job.title))
        .ok_or_else(|| "that job url is not in the local market file".to_string())
}

fn sanitize_line(text: &str) -> String {
    let line = text
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("tailor failed");
    let mut clean: String = line.chars().filter(|c| !c.is_control()).take(160).collect();
    if let Some(home) = std::env::var_os("HOME") {
        if let Some(home) = home.to_str() {
            if !home.is_empty() {
                clean = clean.replace(home, "~");
            }
        }
    }
    if clean.trim().is_empty() {
        "tailor failed".into()
    } else {
        clean
    }
}

fn run_tailor(
    python: &Path,
    inputs: &GenerateInputs,
    job_url: &str,
    leaf: &Path,
    timeout: Duration,
) -> Result<std::process::Output, String> {
    let mut child = Command::new(python)
        .arg("-E")
        .arg("-s")
        .arg("-B")
        .arg(&inputs.tailor)
        .arg("--jobs")
        .arg(&inputs.jobs)
        .arg("--resume")
        .arg(&inputs.resume)
        .arg("--job")
        .arg(job_url)
        .arg("--out")
        .arg(leaf)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| "could not start the local tailor".to_string())?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() >= timeout => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("tailor took too long".into());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(_) => return Err("could not wait for tailor".into()),
        }
    }
    child
        .wait_with_output()
        .map_err(|_| "could not read tailor output".to_string())
}

pub fn generate_with(
    inputs: &GenerateInputs,
    job_url: &str,
    stamp: &str,
    python: &Path,
    timeout: Duration,
) -> Result<GenerateResult, String> {
    let (company, role) = find_job(&inputs.jobs, job_url)?;
    if !inputs.tailor.is_file() {
        return Err("local tailor script is missing".into());
    }
    if !inputs.resume.is_file() {
        return Err("local resume is missing".into());
    }
    let leaf = leaf_dir(&inputs.agentos, stamp, &company, &role)?;
    real_dir(&inputs.agentos)?;
    std::fs::create_dir_all(&inputs.agentos)
        .map_err(|_| "could not prepare the AgentOS folder".to_string())?;
    real_dir(&inputs.agentos)?;
    match std::fs::symlink_metadata(&leaf) {
        Ok(_) => return Err("that output folder already exists".into()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return Err("that output folder already exists".into()),
    }
    let output = run_tailor(python, inputs, job_url.trim(), &leaf, timeout)?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(format!("tailor failed: {}", sanitize_line(&err)));
    }
    let stdout =
        String::from_utf8(output.stdout).map_err(|_| "tailor output was not text".to_string())?;
    let parsed: TailorReport = serde_json::from_str(stdout.trim())
        .map_err(|_| "tailor output was not the expected json".to_string())?;
    accept_report(&leaf, parsed)
}

#[derive(Debug, Deserialize)]
struct TailorReport {
    ok: bool,
    out: String,
    files: Vec<String>,
}

fn accept_report(leaf: &Path, report: TailorReport) -> Result<GenerateResult, String> {
    if !report.ok || report.files != EXPECTED_FILES {
        return Err("tailor output was not the expected json".into());
    }
    let leaf_real = std::fs::canonicalize(leaf)
        .map_err(|_| "tailor output folder did not match".to_string())?;
    let out_real = std::fs::canonicalize(Path::new(&report.out))
        .map_err(|_| "tailor output folder did not match".to_string())?;
    if leaf_real != out_real || path_is_bad(&leaf_real) {
        return Err("tailor output folder did not match".into());
    }
    for name in EXPECTED_FILES {
        let file = leaf_real.join(name);
        let meta = std::fs::symlink_metadata(&file)
            .map_err(|_| "tailor output was not the expected json".to_string())?;
        if meta.file_type().is_symlink() || !meta.is_file() {
            return Err("tailor output was not the expected json".into());
        }
    }
    Ok(GenerateResult {
        out_dir: leaf_real.to_string_lossy().into_owned(),
        files: EXPECTED_FILES
            .iter()
            .map(|name| (*name).to_string())
            .collect(),
    })
}

fn home_dir() -> Result<PathBuf, String> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or_else(|| "home unavailable".to_string())
}

fn local_stamp() -> Result<String, String> {
    let output = Command::new("/bin/date")
        .arg("+%Y%m%d-%H%M%S")
        .output()
        .map_err(|_| "could not read the local time".to_string())?;
    if !output.status.success() {
        return Err("could not read the local time".into());
    }
    let stamp = String::from_utf8(output.stdout)
        .map_err(|_| "could not read the local time".to_string())?
        .trim()
        .to_string();
    if stamp.len() != 15 {
        return Err("could not read the local time".into());
    }
    Ok(stamp)
}

#[tauri::command]
pub async fn generate_application(job_url: String) -> Result<GenerateResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let inputs = inputs_from_home(&home_dir()?);
        generate_with(
            &inputs,
            &job_url,
            &local_stamp()?,
            Path::new(PYTHON),
            TAILOR_TIMEOUT,
        )
    })
    .await
    .map_err(|_| "could not start the local tailor".to_string())?
}

#[tauri::command]
pub fn reveal_path(path: String) -> Result<(), String> {
    let target = agentos_guard(&home_dir()?, Path::new(&path))?;
    let status = Command::new("/usr/bin/open")
        .arg("-R")
        .arg(&target)
        .status()
        .map_err(|_| "could not reveal that file".to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err("could not reveal that file".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn scratch() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "learnforge-generate-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_jobs(dir: &Path, url: &str) {
        let body =
            format!(r#"{{"jobs":[{{"company":"Acme Corp","title":"Junior Go","url":"{url}"}}]}}"#);
        fs::write(dir.join("jobs.json"), body).unwrap();
    }

    #[test]
    fn slug_and_leaf_use_stamp_company_and_role() {
        let root = Path::new("/tmp/AgentOS");
        assert_eq!(slug("Acme Corp", "Junior Go"), "acme-corp-junior-go");
        assert_eq!(slug("  ", "C++ Role!"), "c-role");
        assert_eq!(folder_label("Acme Corp", "Junior Go"), "Acme Corp - Junior Go");
        assert_eq!(folder_label("../Evil/Co", "C#: A*B?C"), "Evil Co - C# A B C");
        let leaf = leaf_dir(root, "20261214-142200", "Acme Corp", "Junior Go").unwrap();
        assert_eq!(
            leaf,
            PathBuf::from("/tmp/AgentOS/Acme Corp - Junior Go (20261214-142200)")
        );
        assert!(leaf_dir(root, "bad", "A", "B").is_err());
    }

    #[test]
    fn path_guard_rejects_paths_outside_agentos() {
        let dir = scratch();
        let home = dir.join("home");
        let agentos = inputs_from_home(&home).agentos;
        fs::create_dir_all(agentos.join("ok")).unwrap();
        let outside = dir.join("outside.txt");
        fs::write(&outside, "no").unwrap();
        fs::write(agentos.join("ok").join("note.txt"), "yes").unwrap();
        let allowed = agentos_guard(&home, &agentos.join("ok").join("note.txt")).unwrap();
        assert!(allowed.ends_with("note.txt"));
        let err = agentos_guard(&home, &outside).unwrap_err();
        assert_eq!(err, "that path is outside the AgentOS folder");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn unknown_url_does_not_spawn_tailor() {
        let dir = scratch();
        let jobs = dir.join("jobs.json");
        fs::write(
            &jobs,
            r#"{"jobs":[{"company":"Acme","title":"Go","url":"https://jobs.example/1"}]}"#,
        )
        .unwrap();
        let marker = dir.join("ran");
        let tailor = dir.join("tailor.py");
        fs::write(&tailor, format!("open({:?}, 'w').write('ran')\n", marker)).unwrap();
        let resume = dir.join("resume.md");
        fs::write(&resume, "synthetic\n").unwrap();
        let inputs = GenerateInputs {
            jobs,
            resume,
            tailor,
            agentos: dir.join("AgentOS"),
        };
        let err = generate_with(
            &inputs,
            "https://jobs.example/missing",
            "20261214-142200",
            Path::new("/usr/bin/python3"),
            Duration::from_secs(5),
        )
        .unwrap_err();
        assert_eq!(err, "that job url is not in the local market file");
        assert!(!marker.exists());
        assert!(!dir.join("AgentOS").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn stub_tailor_returns_files_and_creates_only_the_parent() {
        let dir = scratch();
        write_jobs(&dir, "https://jobs.example/1");
        let tailor = dir.join("tailor.py");
        fs::write(
            dir.join("local_helper.py"),
            "def body(name):\n    return 'synthetic ' + name + '\\n'\n",
        )
        .unwrap();
        fs::write(
            &tailor,
            r#"
import json, os, sys
import local_helper
if "--url" in sys.argv or "--job" not in sys.argv:
    raise SystemExit(2)
job = sys.argv[sys.argv.index("--job") + 1]
out = os.path.abspath(sys.argv[sys.argv.index("--out") + 1])
os.makedirs(out, exist_ok=False)
files = [
    "resume.md",
    "resume.docx",
    "resume.pdf",
    "cover-letter.md",
    "cover-letter.docx",
    "cover-letter.pdf",
    "draft.md",
    "evidence.json",
]
for name in files:
    with open(os.path.join(out, name), "w") as handle:
        handle.write(local_helper.body(name))
print(json.dumps({"ok": True, "out": out, "files": files}))
"#,
        )
        .unwrap();
        let resume = dir.join("resume.md");
        fs::write(&resume, "synthetic\n").unwrap();
        let agentos = dir.join("AgentOS");
        let inputs = GenerateInputs {
            jobs: dir.join("jobs.json"),
            resume,
            tailor,
            agentos: agentos.clone(),
        };
        let result = generate_with(
            &inputs,
            "https://jobs.example/1",
            "20261214-142200",
            Path::new("/usr/bin/python3"),
            Duration::from_secs(10),
        )
        .unwrap();
        assert!(
            result
                .out_dir
                .ends_with("Acme Corp - Junior Go (20261214-142200)")
        );
        assert_eq!(
            result.files,
            vec![
                "resume.md",
                "resume.docx",
                "resume.pdf",
                "cover-letter.md",
                "cover-letter.docx",
                "cover-letter.pdf",
                "draft.md",
                "evidence.json",
            ]
        );
        let leaf = agentos.join("Acme Corp - Junior Go (20261214-142200)");
        for name in &result.files {
            let meta = fs::symlink_metadata(leaf.join(name)).unwrap();
            assert!(meta.is_file());
            assert!(!meta.file_type().is_symlink());
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn symlink_agentos_parent_is_rejected_before_spawn() {
        let dir = scratch();
        write_jobs(&dir, "https://jobs.example/1");
        let marker = dir.join("ran");
        let tailor = dir.join("tailor.py");
        fs::write(&tailor, format!("open({:?}, 'w').write('ran')\n", marker)).unwrap();
        let resume = dir.join("resume.md");
        fs::write(&resume, "synthetic\n").unwrap();
        let real = dir.join("elsewhere");
        fs::create_dir_all(&real).unwrap();
        let agentos = dir.join("AgentOS");
        std::os::unix::fs::symlink(&real, &agentos).unwrap();
        let inputs = GenerateInputs {
            jobs: dir.join("jobs.json"),
            resume,
            tailor,
            agentos,
        };
        let err = generate_with(
            &inputs,
            "https://jobs.example/1",
            "20261214-142200",
            Path::new("/usr/bin/python3"),
            Duration::from_secs(5),
        )
        .unwrap_err();
        assert_eq!(err, "AgentOS folder is not available");
        assert!(!marker.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn bad_agentos_path_is_rejected_before_spawn() {
        let dir = scratch();
        write_jobs(&dir, "https://jobs.example/1");
        let marker = dir.join("ran");
        let tailor = dir.join("tailor.py");
        fs::write(&tailor, format!("open({:?}, 'w').write('ran')\n", marker)).unwrap();
        let resume = dir.join("resume.md");
        fs::write(&resume, "synthetic\n").unwrap();
        let inputs = GenerateInputs {
            jobs: dir.join("jobs.json"),
            resume,
            tailor,
            agentos: dir.join("nested/../AgentOS"),
        };
        let err = generate_with(
            &inputs,
            "https://jobs.example/1",
            "20261214-142200",
            Path::new("/usr/bin/python3"),
            Duration::from_secs(5),
        )
        .unwrap_err();
        assert_eq!(err, "could not prepare the AgentOS folder");
        assert!(!marker.exists());
        assert!(!dir.join("AgentOS").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn home_inputs_stay_under_the_given_home() {
        let home = Path::new("/Users/example");
        let inputs = inputs_from_home(home);
        assert!(inputs.jobs.ends_with("market-review/agentos-jobs.json"));
        assert!(
            inputs
                .resume
                .ends_with("Brisbane-20261212/Latest/Henry-Tsai.md")
        );
        assert!(inputs.tailor.ends_with("junior-search/tailor.py"));
        assert!(inputs.agentos.ends_with("job-search/AgentOS"));
        assert!(inputs.jobs.starts_with(home));
    }
}
