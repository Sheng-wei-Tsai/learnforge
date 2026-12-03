use learnforge_core::{QualityConfig, RawItem, SlopAssessment};

const HYPE_PATTERNS: &[(&str, i32)] = &[
    ("rip coders", 35),
    ("rip programmers", 35),
    ("software engineering is dead", 35),
    ("coding is dead", 35),
    ("game over", 25),
    ("this changes everything", 25),
    ("you won't believe", 25),
    ("shocking", 20),
    ("mind-blowing", 18),
    ("mind blowing", 18),
    ("insane", 15),
    ("100x", 18),
    ("1000x", 22),
    ("ai just killed", 30),
    ("replaced all", 25),
    ("secret nobody talks about", 25),
    ("stop learning", 20),
    ("don't learn coding", 30),
    ("make $10,000", 35),
    ("passive income with ai", 35),
    ("get rich", 35),
    ("click here", 20),
    ("overnight", 15),
];

const HIGH_SIGNAL_TERMS: &[&str] = &[
    "architecture",
    "trade-off",
    "tradeoff",
    "latency",
    "throughput",
    "consistency",
    "algorithm",
    "complexity",
    "o(n",
    "o(log",
    "btree",
    "b-tree",
    "hash",
    "graph",
    "queue",
    "cache",
    "idempot",
    "consensus",
    "raft",
    "transaction",
    "benchmark",
    "evaluation",
    "eval",
    "mcp",
    "workflow",
    "compiler",
    "memory",
    "concurrency",
    "distributed",
    "reverse engineering",
    "postgres",
    "sqlite",
    "rust",
    "typescript",
    "kubernetes",
    "protocol",
    "rfc",
];

/// Fast, zero-cost deterministic anti-slop filter run BEFORE invoking any LLM.
/// Blocks low-effort hype/clickbait while boosting concrete engineering depth.
pub fn assess_slop_prefilter(item: &RawItem, cfg: &QualityConfig) -> SlopAssessment {
    if !cfg.block_hype_clickbait {
        return SlopAssessment {
            signal_score: 80,
            is_slop: false,
            reasons: Vec::new(),
        };
    }

    let title_lower = item.title.to_ascii_lowercase();
    let content_lower = item.content.to_ascii_lowercase();
    let combined = format!("{title_lower} {content_lower}");

    let mut score: i32 = 72;
    let mut reasons = Vec::new();

    for (phrase, penalty) in HYPE_PATTERNS {
        if title_lower.contains(phrase) {
            score -= *penalty;
            reasons.push(format!("clickbait/hype title phrase: '{phrase}'"));
        } else if content_lower.contains(phrase) {
            score -= penalty / 2;
            reasons.push(format!("hype language in body: '{phrase}'"));
        }
    }

    // Excessive ALL-CAPS shouting in title
    let ascii_letters: Vec<char> = item
        .title
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .collect();
    if ascii_letters.len() >= 12 {
        let upper_count = ascii_letters
            .iter()
            .filter(|c| c.is_ascii_uppercase())
            .count();
        let ratio = (upper_count as f64) / (ascii_letters.len() as f64);
        if ratio > 0.65 {
            score -= 18;
            reasons.push("excessive ALL-CAPS title formatting".into());
        }
    }

    // Excessive exclamation / question marks in title
    let punct_spam = item
        .title
        .chars()
        .filter(|c| *c == '!' || *c == '?')
        .count();
    if punct_spam >= 3 {
        score -= 15;
        reasons.push("excessive punctuation spam in title".into());
    }

    // Technical substance boost
    let tech_hits = HIGH_SIGNAL_TERMS
        .iter()
        .filter(|term| combined.contains(**term))
        .count();

    if tech_hits >= 3 {
        score += 16;
    } else if tech_hits >= 1 {
        score += 8;
    } else if item.content.trim().len() < 160 {
        score -= 22;
        reasons.push("very short content with no concrete technical signals".into());
    }

    let final_score = score.clamp(0, 100) as u8;
    let is_slop = final_score < cfg.min_signal_score;

    SlopAssessment {
        signal_score: final_score,
        is_slop,
        reasons,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use learnforge_core::{SkillDomain, SourceKind};

    fn make_item(title: &str, content: &str) -> RawItem {
        RawItem {
            id: "1".into(),
            source_id: "yt".into(),
            source_name: "Test".into(),
            kind: SourceKind::YoutubeChannel,
            skill_domain: SkillDomain::AiWorkflow,
            title: title.into(),
            url_or_path: "https://youtube.com/watch?v=x".into(),
            content: content.into(),
            content_hash: "h".into(),
            is_private: false,
            fetched_at: Utc::now(),
        }
    }

    #[test]
    fn rejects_ai_slop_clickbait() {
        let cfg = QualityConfig::default();
        let slop = make_item(
            "RIP CODERS!!! THIS INSANE AI JUST KILLED SOFTWARE ENGINEERING FOREVER!!!",
            "You won't believe how this changes everything overnight. Make $10,000 passive income with AI!",
        );
        let res = assess_slop_prefilter(&slop, &cfg);
        assert!(res.is_slop);
        assert!(res.signal_score < cfg.min_signal_score);
        assert!(!res.reasons.is_empty());
    }

    #[test]
    fn passes_high_signal_system_design_and_dsa() {
        let cfg = QualityConfig::default();
        let good = make_item(
            "How Discord Stores Trillions of Messages with LSM-Trees and Consistent Hashing",
            "Deep dive into distributed architecture, latency trade-offs, B-Tree vs LSM-Tree write throughput, and partition key design.",
        );
        let res = assess_slop_prefilter(&good, &cfg);
        assert!(!res.is_slop);
        assert!(res.signal_score >= 80);
    }
}
