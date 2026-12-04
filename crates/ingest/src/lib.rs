pub mod youtube_import;

use anyhow::{Context, Result};
use chrono::Utc;
use learnforge_core::{RawItem, SourceConfig, SourceKind, sha256_hex};
use quick_xml::Reader;
use quick_xml::events::Event;
use reqwest::Client;
use std::path::Path;
use std::process::Command;
use uuid::Uuid;
use walkdir::WalkDir;
pub use youtube_import::{ImportSummary, classify_tech_channel, import_takeout_subscriptions};

pub struct Ingestor {
    client: Client,
}

impl Default for Ingestor {
    fn default() -> Self {
        Self::new()
    }
}

impl Ingestor {
    pub fn new() -> Self {
        let client = Client::builder()
            .user_agent("learnforge/0.1 (native macOS learning agent)")
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .expect("failed to build HTTP client");
        Self { client }
    }

    pub async fn fetch_source(&self, source: &SourceConfig, limit: usize) -> Result<Vec<RawItem>> {
        if !source.enabled {
            return Ok(Vec::new());
        }

        match source.kind {
            SourceKind::YoutubeChannel => self.fetch_youtube(source, limit).await,
            SourceKind::GithubRepo => self.fetch_github_repo(source).await,
            SourceKind::LocalCourses => self.scan_local_dir(source, limit, true),
            SourceKind::BrainRaw => self.scan_local_dir(source, limit, true),
        }
    }

    async fn fetch_youtube(&self, source: &SourceConfig, limit: usize) -> Result<Vec<RawItem>> {
        // Direct YouTube Atom RSS URL support (zero quota, super fast).
        if source.target.contains("feeds/videos.xml") || source.target.ends_with(".xml") {
            let xml = self.client.get(&source.target).send().await?.text().await?;
            return parse_youtube_atom_feed(&xml, source, limit);
        }

        // Channel @handle or playlist URL via yt-dlp --flat-playlist.
        let output = Command::new("yt-dlp")
            .args([
                "--flat-playlist",
                "--playlist-end",
                &limit.to_string(),
                "--dump-json",
                &source.target,
            ])
            .output()
            .context("failed to execute yt-dlp (ensure yt-dlp is installed via Homebrew)")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow::anyhow!(
                "yt-dlp error for {}: {}",
                source.name,
                stderr
            ));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut items = Vec::new();
        for line in stdout.lines().take(limit) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(line) {
                let title = val["title"]
                    .as_str()
                    .unwrap_or("Untitled Video")
                    .to_string();
                let video_id = val["id"].as_str().unwrap_or_default();
                let url = if !video_id.is_empty() {
                    format!("https://www.youtube.com/watch?v={video_id}")
                } else {
                    val["url"].as_str().unwrap_or(&source.target).to_string()
                };
                let description = val["description"].as_str().unwrap_or("").to_string();
                let duration_secs = val["duration"]
                    .as_f64()
                    .filter(|d| *d > 0.0)
                    .map(|d| d.round() as u64);
                let transcript = fetch_youtube_transcript(&url).unwrap_or_default();
                let combined = if transcript.is_empty() {
                    format!("Video Title: {title}\n\n{description}")
                } else {
                    format!(
                        "Video Title: {title}\n\nDescription:\n{description}\n\nTranscript:\n{transcript}"
                    )
                };

                let hash = sha256_hex(&format!("yt:{url}"));
                items.push(RawItem {
                    id: Uuid::new_v4().to_string(),
                    source_id: source.id.clone(),
                    source_name: source.name.clone(),
                    kind: source.kind,
                    skill_domain: source.skill_domain,
                    title,
                    url_or_path: url,
                    content: combined,
                    content_hash: hash,
                    duration_secs,
                    is_private: false,
                    fetched_at: Utc::now(),
                });
            }
        }
        Ok(items)
    }

    async fn fetch_github_repo(&self, source: &SourceConfig) -> Result<Vec<RawItem>> {
        let repo = source.target.trim().trim_matches('/');
        let readme_url = format!("https://raw.githubusercontent.com/{repo}/HEAD/README.md");
        let resp = self.client.get(&readme_url).send().await?;
        if !resp.status().is_success() {
            return Err(anyhow::anyhow!(
                "failed to fetch README for {repo}: HTTP {}",
                resp.status()
            ));
        }
        let body = resp.text().await?;
        let hash = sha256_hex(&format!("gh:{repo}:{}", &body[..body.len().min(2000)]));

        Ok(vec![RawItem {
            id: Uuid::new_v4().to_string(),
            source_id: source.id.clone(),
            source_name: source.name.clone(),
            kind: source.kind,
            skill_domain: source.skill_domain,
            title: format!("{} ({})", source.name, repo),
            url_or_path: format!("https://github.com/{repo}"),
            content: body,
            content_hash: hash,
            duration_secs: None,
            is_private: false,
            fetched_at: Utc::now(),
        }])
    }

    /// Scans local courses/ or brain/raw/ for undigested Markdown or text learning notes.
    pub fn scan_local_dir(
        &self,
        source: &SourceConfig,
        limit: usize,
        is_private: bool,
    ) -> Result<Vec<RawItem>> {
        let root = Path::new(&source.target);
        if !root.exists() {
            return Ok(Vec::new());
        }

        let mut candidates = Vec::new();
        for entry in WalkDir::new(root)
            .max_depth(4)
            .into_iter()
            .filter_entry(|e| !is_ignored_dir(e.file_name().to_string_lossy().as_ref()))
            .flatten()
        {
            if !entry.file_type().is_file() {
                continue;
            }
            let path = entry.path();
            let ext = path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !matches!(ext.as_str(), "md" | "txt") {
                continue;
            }
            if let Ok(meta) = entry.metadata()
                && (meta.len() < 200 || meta.len() > 250_000)
            {
                continue;
            }
            if let Ok(content) = std::fs::read_to_string(path) {
                let rel = path
                    .strip_prefix(root)
                    .unwrap_or(path)
                    .to_string_lossy()
                    .to_string();
                let title =
                    extract_markdown_title(&content).unwrap_or_else(|| rel.replace('/', " — "));
                let hash = sha256_hex(&format!(
                    "local:{}:{}",
                    path.display(),
                    &content[..content.len().min(1000)]
                ));

                candidates.push(RawItem {
                    id: Uuid::new_v4().to_string(),
                    source_id: source.id.clone(),
                    source_name: source.name.clone(),
                    kind: source.kind,
                    skill_domain: source.skill_domain,
                    title,
                    url_or_path: path.display().to_string(),
                    content,
                    content_hash: hash,
                    duration_secs: None,
                    is_private,
                    fetched_at: Utc::now(),
                });

                if candidates.len() >= limit * 6 {
                    break;
                }
            }
        }

        Ok(candidates)
    }
}

fn is_ignored_dir(name: &str) -> bool {
    matches!(
        name,
        ".git" | "node_modules" | "target" | "dist" | "build" | ".next" | ".venv" | "__pycache__"
    )
}

fn extract_markdown_title(content: &str) -> Option<String> {
    for line in content.lines().take(20) {
        if let Some(title) = line.trim().strip_prefix("# ") {
            let clean = title.trim();
            if !clean.is_empty() {
                return Some(clean.to_string());
            }
        }
    }
    None
}

fn fetch_youtube_transcript(url: &str) -> Option<String> {
    let tmp_dir = std::env::temp_dir().join(format!("learnforge-sub-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&tmp_dir).ok()?;
    let template = tmp_dir.join("sub.%(ext)s");

    let status = Command::new("yt-dlp")
        .args([
            "--skip-download",
            "--write-auto-sub",
            "--write-sub",
            "--sub-langs",
            "en,zh-Hant,zh-TW",
            "--sub-format",
            "vtt",
            "-o",
            template.to_str()?,
            url,
        ])
        .output()
        .ok()?;

    let mut result = None;
    if status.status.success()
        && let Ok(entries) = std::fs::read_dir(&tmp_dir)
    {
        for entry in entries.flatten() {
            if entry.path().extension().and_then(|e| e.to_str()) == Some("vtt")
                && let Ok(vtt) = std::fs::read_to_string(entry.path())
            {
                result = Some(clean_vtt(&vtt));
                break;
            }
        }
    }
    let _ = std::fs::remove_dir_all(&tmp_dir);
    result
}

pub fn clean_vtt(vtt: &str) -> String {
    let mut lines = Vec::new();
    let mut last = String::new();
    for raw in vtt.lines() {
        let line = raw.trim();
        if line.is_empty()
            || line.starts_with("WEBVTT")
            || line.starts_with("Kind:")
            || line.starts_with("Language:")
            || line.contains("-->")
        {
            continue;
        }
        // Strip basic inline VTT tags like <00:01:02.000><c>
        let mut plain = String::with_capacity(line.len());
        let mut inside_tag = false;
        for ch in line.chars() {
            match ch {
                '<' => inside_tag = true,
                '>' => inside_tag = false,
                _ if !inside_tag => plain.push(ch),
                _ => {}
            }
        }
        let cleaned = plain.trim();
        if !cleaned.is_empty() && cleaned != last {
            lines.push(cleaned.to_string());
            last = cleaned.to_string();
        }
    }
    lines.join(" ")
}

pub fn parse_youtube_atom_feed(
    xml: &str,
    source: &SourceConfig,
    limit: usize,
) -> Result<Vec<RawItem>> {
    let mut reader = Reader::from_str(xml);
    let mut buf = Vec::new();
    let mut items = Vec::new();

    let mut in_entry = false;
    let mut current_tag = String::new();
    let mut title = String::new();
    let mut video_id = String::new();
    let mut desc = String::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if name == "entry" {
                    in_entry = true;
                    title.clear();
                    video_id.clear();
                    desc.clear();
                } else if in_entry {
                    current_tag = name;
                }
            }
            Ok(Event::Text(e)) if in_entry => {
                let text = e.unescape().unwrap_or_default().to_string();
                match current_tag.as_str() {
                    "title" => title.push_str(&text),
                    "yt:videoId" => video_id.push_str(&text),
                    "media:description" => desc.push_str(&text),
                    _ => {}
                }
            }
            Ok(Event::End(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if name == "entry" && in_entry {
                    in_entry = false;
                    if !title.is_empty() && !video_id.is_empty() {
                        let url = format!("https://www.youtube.com/watch?v={}", video_id.trim());
                        let hash = sha256_hex(&format!("yt:{url}"));
                        items.push(RawItem {
                            id: Uuid::new_v4().to_string(),
                            source_id: source.id.clone(),
                            source_name: source.name.clone(),
                            kind: source.kind,
                            skill_domain: source.skill_domain,
                            title: title.trim().to_string(),
                            url_or_path: url,
                            content: format!("Video: {}\n\n{}", title.trim(), desc.trim()),
                            content_hash: hash,
                            duration_secs: None,
                            is_private: false,
                            fetched_at: Utc::now(),
                        });
                        if items.len() >= limit {
                            break;
                        }
                    }
                }
                current_tag.clear();
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(anyhow::anyhow!("XML parse error: {e}")),
            _ => {}
        }
        buf.clear();
    }

    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use learnforge_core::SkillDomain;

    #[test]
    fn parses_youtube_atom_xml() {
        let xml = r#"<feed xmlns:yt="http://www.youtube.com/xml/schemas/2015" xmlns:media="http://search.yahoo.com/mrss/">
          <entry>
            <yt:videoId>xyz123</yt:videoId>
            <title>Agentic Workflows Explained</title>
            <media:group>
              <media:description>Deep dive into agent loops.</media:description>
            </media:group>
          </entry>
        </feed>"#;

        let src = SourceConfig {
            id: "yt-test".into(),
            name: "IBM Technology".into(),
            kind: SourceKind::YoutubeChannel,
            target: "https://example.com/feed.xml".into(),
            skill_domain: SkillDomain::AiWorkflow,
            enabled: true,
        };

        let items = parse_youtube_atom_feed(xml, &src, 5).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Agentic Workflows Explained");
        assert_eq!(
            items[0].url_or_path,
            "https://www.youtube.com/watch?v=xyz123"
        );
    }

    #[test]
    fn cleans_vtt_timestamps_and_deduplicates_lines() {
        let vtt = "WEBVTT\n\n00:00:01.000 --> 00:00:03.000\nHello <c>world</c>\n00:00:03.000 --> 00:00:05.000\nHello world\nNext line";
        assert_eq!(clean_vtt(vtt), "Hello world Next line");
    }
}
