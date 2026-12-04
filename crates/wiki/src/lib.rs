use anyhow::{Context, Result};
use chrono::{Duration, Utc};
use learnforge_core::{RawItem, SynthesizedConcept};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct DailyEntry {
    pub slug: String,
    pub title: String,
    pub source_name: String,
    pub skill_domain: String,
}

#[derive(Debug, Clone)]
pub struct DueReviewEntry {
    pub slug: String,
    pub title: String,
    pub due_at: String,
}

/// Renders an Obsidian-compatible Markdown Wiki card (with Mermaid diagram,
/// highlight clip embed/link, project hooks, and foldable quiz callouts).
pub fn render_concept_markdown(
    item: &RawItem,
    concept: &SynthesizedConcept,
    clip_rel_path: Option<&str>,
    deep_link: Option<&str>,
) -> String {
    let today = Utc::now().format("%Y-%m-%d").to_string();
    let next_review = (Utc::now() + Duration::days(3))
        .format("%Y-%m-%d")
        .to_string();

    let tags_yaml = if concept.tags.is_empty() {
        format!("  - {}", concept.skill_domain)
    } else {
        concept
            .tags
            .iter()
            .map(|t| format!("  - {t}"))
            .collect::<Vec<_>>()
            .join("\n")
    };

    let mut md = String::new();
    md.push_str("---\n");
    md.push_str(&format!("id: {}\n", concept.slug));
    md.push_str(&format!("domain: {}\n", concept.skill_domain));
    md.push_str(&format!("category: {}\n", concept.category));
    md.push_str(&format!("difficulty: {}\n", concept.difficulty));
    md.push_str(&format!("signal_score: {}\n", concept.signal_score));
    md.push_str(&format!(
        "source: \"{}\"\n",
        item.source_name.replace('"', "'")
    ));
    md.push_str(&format!(
        "source_url: \"{}\"\n",
        item.url_or_path.replace('"', "'")
    ));
    md.push_str(&format!("learned_at: {today}\n"));
    md.push_str(&format!("next_review: {next_review}\n"));
    if let Some(clip) = clip_rel_path {
        md.push_str(&format!("clip: \"{clip}\"\n"));
    }
    md.push_str("tags:\n");
    md.push_str(&tags_yaml);
    md.push_str("\n---\n\n");

    md.push_str(&format!("# {}\n\n", concept.title));
    md.push_str(&format!("> **TL;DR**: {}\n\n", concept.tldr));

    md.push_str("## 核心心智模型\n\n");
    md.push_str(&format!("{}\n\n", concept.mental_model));

    if !concept.mermaid_diagram.trim().is_empty() {
        md.push_str("## 架構 / 流程圖解\n\n");
        md.push_str("```mermaid\n");
        md.push_str(concept.mermaid_diagram.trim());
        md.push_str("\n```\n\n");
    }

    if clip_rel_path.is_some() || deep_link.is_some() {
        md.push_str("## 精華片段（60–90 秒快刷）\n\n");
        if let Some(reason) = &concept.highlight_reason {
            md.push_str(&format!("- **重點提示**：{reason}\n"));
        }
        if let Some(clip) = clip_rel_path {
            md.push_str(&format!("\n![[{clip}]]\n\n"));
        }
        if let Some(link) = deep_link {
            md.push_str(&format!("- 原片精華時間軸：[{link}]({link})\n\n"));
        }
    }

    if !concept.key_takeaways.is_empty() {
        md.push_str("## 關鍵收穫\n\n");
        for point in &concept.key_takeaways {
            md.push_str(&format!("- {point}\n"));
        }
        md.push('\n');
    }

    if !concept.real_world_cases.is_empty() {
        md.push_str("## 真實業界案例（把抽象概念變具體！）\n\n");
        for case in &concept.real_world_cases {
            md.push_str(&format!("### 🏢 {}\n", case.company_or_system));
            md.push_str(&format!("- **遇到的真實瓶頸**：{}\n", case.problem));
            md.push_str(&format!(
                "- **這個概念怎麼解決**：{}\n",
                case.how_concept_solves_it
            ));
            md.push_str(&format!(
                "- **面試英語一句話（Interview Pitch）**：*\"{}\"* \n\n",
                case.interview_pitch
            ));
        }
    }

    if !concept.project_hooks.is_empty() {
        md.push_str("## 專案套用靈感\n\n");
        for hook in &concept.project_hooks {
            md.push_str(&format!("- **{}**：{}\n", hook.project, hook.idea));
        }
        md.push('\n');
    }

    if !concept.quizzes.is_empty() {
        md.push_str("## Boss 闖關測驗\n\n");
        for (idx, q) in concept.quizzes.iter().enumerate() {
            md.push_str(&format!(
                "### Q{}（+{} XP）\n{}\n\n",
                idx + 1,
                q.xp_reward,
                q.prompt
            ));
            for (opt_i, opt) in q.options.iter().enumerate() {
                let letter = (b'A' + (opt_i as u8)) as char;
                md.push_str(&format!("- **{letter}.** {opt}\n"));
            }
            let answer_letter = (b'A' + (q.correct_index as u8)) as char;
            md.push_str(&format!(
                "\n> [!tip]- 點擊展開答案與解析\n> **正解：{answer_letter}** — {}\n\n",
                q.explanation
            ));
        }
    }

    if !concept.related_topics.is_empty() {
        md.push_str("## 關聯概念\n\n");
        let links: Vec<String> = concept
            .related_topics
            .iter()
            .map(|r| format!("[[topics/{r}|{r}]]"))
            .collect();
        md.push_str(&links.join(" · "));
        md.push('\n');
    }

    md
}

pub fn write_concept_file(
    brain_dir: &Path,
    item: &RawItem,
    concept: &SynthesizedConcept,
    clip_rel_path: Option<&str>,
    deep_link: Option<&str>,
) -> Result<(PathBuf, String)> {
    let topics_dir = brain_dir.join("topics");
    std::fs::create_dir_all(&topics_dir)
        .with_context(|| format!("failed to create topics dir {}", topics_dir.display()))?;

    let rel_path = format!("topics/{}.md", concept.slug);
    let full_path = brain_dir.join(&rel_path);
    let content = render_concept_markdown(item, concept, clip_rel_path, deep_link);
    std::fs::write(&full_path, content)
        .with_context(|| format!("failed to write wiki note {}", full_path.display()))?;

    Ok((full_path, rel_path))
}

pub fn write_daily_quest_note(
    brain_dir: &Path,
    date_str: &str,
    entries: &[DailyEntry],
    reviews: &[DueReviewEntry],
) -> Result<PathBuf> {
    let daily_dir = brain_dir.join("daily");
    std::fs::create_dir_all(&daily_dir)
        .with_context(|| format!("failed to create daily dir {}", daily_dir.display()))?;

    let full_path = daily_dir.join(format!("{date_str}.md"));
    let mut md = String::new();
    md.push_str(&format!("# LearnForge Daily Quest — {date_str}\n\n"));

    md.push_str("## 今日三階段闖關（10 分鐘多巴胺迴圈）\n\n");
    md.push_str("- [ ] **Stage 1 · Scout（+20 XP）**：快速瀏覽今日圖解卡與 60 秒精華片段\n");
    md.push_str("- [ ] **Stage 2 · Boss Quiz（+50 XP）**：完成至少 2 題實戰情境測驗\n");
    md.push_str("- [ ] **Stage 3 · Recall / Apply（+100 XP）**：完成 3/7 天複習卡，或在專案中套用 1 個靈感\n\n");

    md.push_str("## 今日新知 Wiki\n\n");
    if entries.is_empty() {
        md.push_str("_今日尚無新增項目。_\n\n");
    } else {
        for e in entries {
            md.push_str(&format!(
                "- [[topics/{}|{}]] — *{}* (`{}`)\n",
                e.slug, e.title, e.source_name, e.skill_domain
            ));
        }
        md.push('\n');
    }

    md.push_str("## 3 天 / 7 天複習與預習清單\n\n");
    if reviews.is_empty() {
        md.push_str("_目前沒有到期複習項目，3 天後會自動排入今日新學卡片！_\n");
    } else {
        for r in reviews {
            md.push_str(&format!(
                "- [ ] [[topics/{}|{}]]（排程：{}）\n",
                r.slug,
                r.title,
                &r.due_at[..r.due_at.len().min(10)]
            ));
        }
    }

    std::fs::write(&full_path, md)
        .with_context(|| format!("failed to write daily note {}", full_path.display()))?;
    Ok(full_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use learnforge_core::{ProjectHook, QuizDraft, SkillDomain, SourceKind};

    #[test]
    fn renders_obsidian_markdown_with_mermaid_and_foldable_quiz() {
        let item = RawItem {
            id: "1".into(),
            source_id: "yt-ibm".into(),
            source_name: "IBM Technology".into(),
            kind: SourceKind::YoutubeChannel,
            skill_domain: SkillDomain::SystemDesign,
            title: "Event Sourcing".into(),
            url_or_path: "https://www.youtube.com/watch?v=demo".into(),
            content: "events".into(),
            content_hash: "h".into(),
            duration_secs: None,
            is_private: false,
            fetched_at: Utc::now(),
        };
        let concept = SynthesizedConcept {
            slug: "event-sourcing".into(),
            title: "Event Sourcing".into(),
            skill_domain: SkillDomain::SystemDesign,
            category: "system_design".into(),
            difficulty: "deep_dive".into(),
            signal_score: 90,
            slop_flags: vec![],
            tldr: "Store immutable events instead of mutating state.".into(),
            mental_model: "State is a left fold over events.".into(),
            mermaid_diagram: "flowchart LR\n  Cmd --> EventStore --> Projection".into(),
            key_takeaways: vec!["Full audit trail".into()],
            real_world_cases: vec![learnforge_core::RealWorldCase {
                company_or_system: "Git / Banking Ledgers".into(),
                problem: "Overwriting state destroys audit history.".into(),
                how_concept_solves_it: "Append-only event log enables time-travel debugging."
                    .into(),
                interview_pitch:
                    "Event Sourcing fits financial ledgers where auditability is mandatory.".into(),
            }],
            project_hooks: vec![ProjectHook {
                project: "gradland".into(),
                idea: "Audit state transitions".into(),
            }],
            highlight_start_secs: Some(45),
            highlight_reason: Some("Event log vs CRUD diagram".into()),
            tags: vec!["system-design".into()],
            related_topics: vec!["cqrs".into()],
            quizzes: vec![QuizDraft {
                question_type: "scenario".into(),
                prompt: "When is Event Sourcing overkill?".into(),
                options: vec![
                    "Simple CRUD with no audit needs".into(),
                    "Financial ledger".into(),
                ],
                correct_index: 0,
                explanation: "Added projection complexity is unnecessary for simple CRUD.".into(),
                xp_reward: 50,
            }],
        };

        let md = render_concept_markdown(
            &item,
            &concept,
            None,
            Some("https://www.youtube.com/watch?v=demo&t=45s"),
        );
        assert!(md.contains("```mermaid"));
        assert!(md.contains("[[topics/cqrs|cqrs]]"));
        assert!(md.contains("> [!tip]-"));
    }
}
