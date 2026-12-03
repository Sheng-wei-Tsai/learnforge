use anyhow::{Context, Result};
use learnforge_core::{SkillDomain, SourceConfig, SourceKind, SourcesFile, slugify};
use std::collections::HashSet;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct ImportSummary {
    pub total_rows: usize,
    pub imported: Vec<SourceConfig>,
    pub skipped_non_tech: usize,
    pub skipped_duplicate: usize,
}

/// Imports channels from Google Takeout `subscriptions.csv`
/// (`Channel Id,Channel Url,Channel Title`), keeps tech/AI/engineering channels,
/// assigns a skill domain, and builds zero-quota YouTube Atom RSS feeds.
pub fn import_takeout_subscriptions(
    csv_path: &Path,
    existing_sources_path: &Path,
    include_all: bool,
    write: bool,
) -> Result<ImportSummary> {
    let raw_csv = std::fs::read_to_string(csv_path)
        .with_context(|| format!("failed to read subscriptions CSV at {}", csv_path.display()))?;
    let mut sources_file = SourcesFile::load(existing_sources_path)?;

    let existing_targets: HashSet<String> = sources_file
        .sources
        .iter()
        .map(|s| s.target.to_ascii_lowercase())
        .collect();
    let existing_ids: HashSet<String> = sources_file
        .sources
        .iter()
        .map(|s| s.id.to_ascii_lowercase())
        .collect();

    let mut total_rows = 0usize;
    let mut imported = Vec::new();
    let mut skipped_non_tech = 0usize;
    let mut skipped_duplicate = 0usize;

    for (idx, line) in raw_csv.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let cols = parse_csv_line(trimmed);
        if cols.len() < 3 {
            continue;
        }
        // Skip header row
        if idx == 0 && cols[0].to_ascii_lowercase().contains("channel id") {
            continue;
        }
        total_rows += 1;

        let channel_id = cols[0].trim();
        let channel_title = cols[2].trim();
        if channel_id.is_empty() || channel_title.is_empty() {
            continue;
        }

        let domain = match classify_tech_channel(channel_title) {
            Some(d) => d,
            None if include_all => SkillDomain::AiWorkflow,
            None => {
                skipped_non_tech += 1;
                continue;
            }
        };

        let rss_url = format!("https://www.youtube.com/feeds/videos.xml?channel_id={channel_id}");
        let id = format!("yt-{}", slugify(channel_title));
        if existing_targets.contains(&rss_url.to_ascii_lowercase())
            || existing_ids.contains(&id.to_ascii_lowercase())
        {
            skipped_duplicate += 1;
            continue;
        }

        imported.push(SourceConfig {
            id,
            name: channel_title.to_string(),
            kind: SourceKind::YoutubeChannel,
            target: rss_url,
            skill_domain: domain,
            enabled: true,
        });
    }

    if write && !imported.is_empty() {
        sources_file.sources.extend(imported.clone());
        let serialized = toml::to_string_pretty(&sources_file)?;
        std::fs::write(existing_sources_path, serialized).with_context(|| {
            format!(
                "failed to update sources file at {}",
                existing_sources_path.display()
            )
        })?;
    }

    Ok(ImportSummary {
        total_rows,
        imported,
        skipped_non_tech,
        skipped_duplicate,
    })
}

pub fn classify_tech_channel(title: &str) -> Option<SkillDomain> {
    let lower = title.to_ascii_lowercase();

    let dsa_hits = [
        "neetcode",
        "algorithm",
        "leetcode",
        "abdul bari",
        "striver",
        "3blue1brown",
        "williamfiset",
        "back to back swe",
        "data structure",
    ];
    if dsa_hits.iter().any(|k| lower.contains(k)) {
        return Some(SkillDomain::DsaAlgorithms);
    }

    let sys_hits = [
        "ibm technology",
        "bytebytego",
        "system design",
        "hussein nasser",
        "gaurav sen",
        "jordan has no life",
        "architecture",
        "distributed",
        "devops",
        "kubernetes",
        "cloud",
        "aws",
        "database",
        "postgres",
        "networking",
        "techworld with nana",
    ];
    if sys_hits.iter().any(|k| lower.contains(k)) {
        return Some(SkillDomain::SystemDesign);
    }

    let rust_hits = [
        "rust",
        "no boilerplate",
        "jon gjengset",
        "lets get rusty",
        "let's get rusty",
        "dreams of code",
        "primeagen",
        "theprimetime",
    ];
    if rust_hits.iter().any(|k| lower.contains(k)) {
        return Some(SkillDomain::RustSystems);
    }

    let rev_hits = [
        "reverse engineer",
        "low level",
        "liveoverflow",
        "computerphile",
        "ben eater",
        "dave's garage",
        "security",
        "compiler",
        "kernel",
        "osdev",
        "hardware",
    ];
    if rev_hits.iter().any(|k| lower.contains(k)) {
        return Some(SkillDomain::ReverseEng);
    }

    let fe_hits = [
        "frontend",
        "react",
        "typescript",
        "matt pocock",
        "kevin powell",
        "web dev",
        "jack herrington",
        "theo",
        "t3.gg",
        "josh tried coding",
        "fireship",
        "traversy",
        "net ninja",
        "js mastery",
        "javascript",
        "ui/ux",
        "css",
        "next.js",
        "nextjs",
    ];
    if fe_hits.iter().any(|k| lower.contains(k)) {
        return Some(SkillDomain::FrontendCraft);
    }

    let ai_hits = [
        "ai engineer",
        "karpathy",
        "anthropic",
        "openai",
        "deepmind",
        "huggingface",
        "hugging face",
        "langchain",
        "llamaindex",
        "machine learning",
        "deep learning",
        "llm",
        "agent",
        "two minute papers",
        "yannic",
        "ai ",
        " ai",
        "tech",
        "code",
        "coding",
        "developer",
        "dev",
        "software",
        "programming",
        "engineer",
        "computer science",
        "mit opencourseware",
        "stanford",
        "freecodecamp",
        "boot.dev",
        "arjancodes",
        "寶哥",
        "程式",
        "工程師",
    ];
    if ai_hits.iter().any(|k| lower.contains(k)) {
        return Some(SkillDomain::AiWorkflow);
    }

    None
}

fn parse_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                if in_quotes && chars.peek() == Some(&'"') {
                    cur.push('"');
                    chars.next();
                } else {
                    in_quotes = !in_quotes;
                }
            }
            ',' if !in_quotes => {
                fields.push(std::mem::take(&mut cur));
            }
            _ => cur.push(ch),
        }
    }
    fields.push(cur);
    fields
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_tech_channels_and_filters_non_tech() {
        assert_eq!(
            classify_tech_channel("ByteByteGo"),
            Some(SkillDomain::SystemDesign)
        );
        assert_eq!(
            classify_tech_channel("NeetCodeIO"),
            Some(SkillDomain::DsaAlgorithms)
        );
        assert_eq!(
            classify_tech_channel("Jon Gjengset"),
            Some(SkillDomain::RustSystems)
        );
        assert_eq!(
            classify_tech_channel("Low Level Learning"),
            Some(SkillDomain::ReverseEng)
        );
        assert_eq!(
            classify_tech_channel("Andrej Karpathy"),
            Some(SkillDomain::AiWorkflow)
        );
        assert_eq!(classify_tech_channel("Tasty Cooking Recipes"), None);
    }

    #[test]
    fn parses_takeout_csv_with_quotes() {
        let cols = parse_csv_line(
            "UC123,http://www.youtube.com/channel/UC123,\"IBM Technology, Cloud & AI\"",
        );
        assert_eq!(cols.len(), 3);
        assert_eq!(cols[0], "UC123");
        assert_eq!(cols[2], "IBM Technology, Cloud & AI");
    }
}
