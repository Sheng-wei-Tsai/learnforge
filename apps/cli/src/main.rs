use anyhow::Result;
use chrono::{Datelike, Utc};
use clap::{Parser, Subcommand};
use learnforge_ai::{HybridRouter, assess_slop_prefilter, resolve_gemini_api_key};
use learnforge_core::{
    AppConfig, GuardDecision, SkillDomain, SourceConfig, SourceKind, SourcesFile, slugify,
};
use learnforge_game::{MAX_STREAK_FREEZES, ReviewRating};
use learnforge_guard::{capture_snapshot, evaluate_local_guard};
use learnforge_ingest::{Ingestor, import_takeout_subscriptions};
use learnforge_mcp::run_stdio_server;
use learnforge_media::{generate_narrated_short, prepare_highlight_clip};
use learnforge_portfolio::{
    CoursesFile, PortfolioFile, infer_course_id_from_url, load_job_hunt_summary, log_course_lesson,
    scan_portfolio,
};
use learnforge_radar::run_watch_loop;
use learnforge_storage::Store;
use learnforge_wiki::{DailyEntry, DueReviewEntry, write_concept_file, write_daily_quest_note};
use std::path::{Path, PathBuf};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[derive(Parser)]
#[command(
    name = "learnforge",
    version,
    about = "Native macOS Rust learning agent — daily Wiki, Mermaid diagrams, FSRS reviews, Project Radar, MCP Server & Resource Guard"
)]
struct Cli {
    /// Path to learnforge.toml
    #[arg(long, default_value = "config/learnforge.toml")]
    config: PathBuf,

    /// Path to sources.toml
    #[arg(long, default_value = "config/sources.toml")]
    sources: PathBuf,

    /// Path to portfolio.toml
    #[arg(long, default_value = "config/portfolio.toml")]
    portfolio: PathBuf,

    /// Path to courses.toml
    #[arg(long, default_value = "config/courses.toml")]
    courses: PathBuf,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Inspect live macOS CPU/RAM/Memory Pressure/Thermal/Ollama metrics (aligned with Stats.app)
    Health,

    /// List configured YouTube, GitHub, and local course sources
    Sources,

    /// Interview prep from the Obsidian job-search vault: skills on applications in
    /// HR 電話 / 技術面試 / 最終面試, matched to learned concept cards
    Career {
        /// Write the result to "Interview Focus 面試重點.md" in the job-search vault
        #[arg(long)]
        write: bool,
        /// Max concept cards per skill
        #[arg(long, default_value_t = 3)]
        per_skill: usize,
    },

    /// Add a YouTube channel (e.g. https://www.youtube.com/@AndrejKarpathy/videos) to config/sources.toml
    AddChannel {
        /// Channel handle URL or Atom feed URL
        url: String,
        /// Display name (e.g. "Andrej Karpathy")
        #[arg(long)]
        name: String,
        /// Track: ai_workflow | system_design | dsa_algorithms | reverse_eng | rust_systems | frontend_craft
        #[arg(long, default_value = "ai_workflow")]
        domain: String,
    },

    /// Run daily knowledge ingestion -> synthesis -> Obsidian Wiki + FSRS scheduling
    Digest {
        /// Preview synthesis without writing to ~/workspace/brain or SQLite
        #[arg(long)]
        dry_run: bool,

        /// Force local Ollama (protected by macOS Resource Guard)
        #[arg(long)]
        local_only: bool,

        /// Scan only local courses/ and brain/raw/ (no network required)
        #[arg(long)]
        offline_local_only: bool,

        /// Override max total items synthesized in this run
        #[arg(long)]
        limit: Option<usize>,

        /// Download 60-90s YouTube highlight clips with yt-dlp + ffmpeg
        #[arg(long)]
        clip: bool,
    },

    /// Full-text search across learned concepts (SQLite FTS5) with optional tag/category filter
    Search {
        query: String,
        /// Optional tag or skill domain filter (e.g. system_design, dsa, outbox)
        #[arg(long)]
        tag: Option<String>,
        #[arg(long, default_value_t = 10)]
        limit: usize,
    },

    /// Import your YouTube subscriptions from Google Takeout subscriptions.csv (auto-filters non-tech channels)
    ImportYoutube {
        /// Path to Google Takeout subscriptions.csv
        csv_path: PathBuf,
        /// Include non-tech channels as well (default: tech/AI/CS channels only)
        #[arg(long)]
        include_all: bool,
        /// Preview imported channels without writing config/sources.toml
        #[arg(long)]
        dry_run: bool,
    },

    /// Show total concepts, streak, skill tree, and upcoming 3/7-day reviews
    Status,

    /// Check off a learned concept as applied in one of your repos (+40 Builder XP, lights today's flame)
    Apply {
        /// Concept slug (see `learnforge search`)
        slug: String,
        /// Repo / project the concept was applied in (e.g. gradland)
        #[arg(long)]
        project: Option<String>,
    },

    /// Grade a concept review with FSRS (again | hard | good | easy)
    Review {
        slug: String,
        /// Rating: again, hard, good, easy
        #[arg(default_value = "good")]
        rating: String,
    },

    /// Watch ~/workspace/.../projects/ via macOS FSEvents and emit contextual concept hints
    Watch {
        /// Debounce window in seconds before matching a changed file
        #[arg(long, default_value_t = 15)]
        debounce: u64,

        /// Disable macOS Notification Center alerts (log to stdout only)
        #[arg(long)]
        no_notify: bool,
    },

    /// Run local JSON-RPC 2.0 MCP Server over stdio (for Claude Code / Cursor / Antigravity)
    Mcp,

    /// Generate an offline 45-60s narrated visual short (.mp4) for a learned concept using macOS `say` + `ffmpeg`
    Short { slug: String },

    /// Scan tracked projects on disk and show objective completeness bars + 1 concrete next step to deploy
    Projects,

    /// Track progress across paid video course platforms (FrontendMasters, Boot.dev, Low Level Academy, etc.)
    Course {
        #[command(subcommand)]
        action: CourseAction,
    },

    /// Export sanitized live snapshot (Wiki, Skill Tree, Courses, Project Readiness) to apps/desktop/public/snapshot.json for Vercel / iPhone PWA
    ExportWeb {
        #[arg(long, default_value = "apps/desktop/public/snapshot.json")]
        output: PathBuf,
    },

    /// Run lightweight local HTTP capture server (default 127.0.0.1:4789) for the 1-click browser bookmarklet
    CaptureServer {
        #[arg(long, default_value_t = 4789)]
        port: u16,
    },

    /// Send an iPhone push notification via ntfy.sh with today's Job Hunt scores, funnel progress, due follow-ups, and review nudge
    Notify {
        /// Private ntfy.sh topic name (or set LEARNFORGE_NTFY_TOPIC / macOS Keychain 'learnforge-ntfy-topic')
        #[arg(long)]
        topic: Option<String>,
        /// Preview the notification payload without sending
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(Subcommand)]
enum CourseAction {
    /// List all tracked platforms and progress bars
    List,
    /// Log a finished video lesson (+ optional Feynman takeaway for 3/7-day FSRS review)
    Log {
        /// Course ID from config/courses.toml (e.g. bootdev, lowlevel, frontendmasters)
        id: String,
        #[arg(long)]
        lesson: String,
        #[arg(long)]
        url: Option<String>,
        #[arg(long)]
        note: Option<String>,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .init();

    let cli = Cli::parse();
    let cfg = AppConfig::load(&cli.config)?;

    match cli.command {
        Commands::Health => cmd_health(&cfg)?,
        Commands::Sources => cmd_sources(&cli.sources)?,
        Commands::AddChannel { url, name, domain } => {
            cmd_add_channel(&cli.sources, &url, &name, &domain)?
        }
        Commands::Digest {
            dry_run,
            local_only,
            offline_local_only,
            limit,
            clip,
        } => {
            let sources = SourcesFile::load(&cli.sources)?;
            cmd_digest(
                &cfg,
                &sources,
                dry_run,
                local_only,
                offline_local_only,
                limit,
                clip,
            )
            .await?;
        }
        Commands::Search { query, tag, limit } => cmd_search(&cfg, &query, tag.as_deref(), limit)?,
        Commands::ImportYoutube {
            csv_path,
            include_all,
            dry_run,
        } => {
            let summary =
                import_takeout_subscriptions(&csv_path, &cli.sources, include_all, !dry_run)?;
            println!(
                "Scanned {} subscriptions -> {} tech/AI channels {}, {} non-tech filtered, {} duplicates skipped.",
                summary.total_rows,
                summary.imported.len(),
                if dry_run {
                    "matched (dry-run)"
                } else {
                    "added to sources.toml"
                },
                summary.skipped_non_tech,
                summary.skipped_duplicate
            );
            for s in &summary.imported {
                println!("  + [{}] {} -> {}", s.skill_domain, s.name, s.target);
            }
        }
        Commands::Status => cmd_status(&cfg)?,
        Commands::Career { write, per_skill } => cmd_career(&cfg, write, per_skill)?,
        Commands::Review { slug, rating } => cmd_review(&cfg, &slug, &rating)?,
        Commands::Apply { slug, project } => cmd_apply(&cfg, &slug, project.as_deref())?,
        Commands::Watch {
            debounce,
            no_notify,
        } => run_watch_loop(&cfg, debounce, !no_notify)?,
        Commands::Mcp => run_stdio_server(&cfg)?,
        Commands::Short { slug } => cmd_short(&cfg, &slug)?,
        Commands::Projects => cmd_projects(&cli.portfolio)?,
        Commands::Course { action } => cmd_course(&cfg, &cli.courses, action)?,
        Commands::ExportWeb { output } => {
            cmd_export_web(&cfg, &cli.portfolio, &cli.courses, &output)?
        }
        Commands::CaptureServer { port } => cmd_capture_server(&cfg, &cli.courses, port).await?,
        Commands::Notify { topic, dry_run } => {
            cmd_notify(&cfg, &cli.portfolio, topic.as_deref(), dry_run).await?
        }
    }

    Ok(())
}

fn cmd_health(cfg: &AppConfig) -> Result<()> {
    let snap = capture_snapshot();
    let public_decision = evaluate_local_guard(&snap, &cfg.guard, false);
    let private_decision = evaluate_local_guard(&snap, &cfg.guard, true);
    let has_gemini = resolve_gemini_api_key().is_some();

    println!("=== LearnForge macOS Resource & Thermal Guard ===");
    println!(
        "CPU Usage        : {:.1}%  (limit: {:.0}%)",
        snap.cpu_usage_percent, cfg.guard.max_cpu_percent
    );
    println!(
        "RAM Usage        : {:.2} / {:.2} GB ({:.1}%)  (limit: {:.0}%)",
        snap.ram_used_gb, snap.ram_total_gb, snap.ram_usage_percent, cfg.guard.max_ram_percent
    );
    println!(
        "Swap Used        : {:.2} GB  (limit: {:.1} GB)",
        snap.swap_used_gb, cfg.guard.max_swap_used_gb
    );
    println!("Memory Pressure  : {}", snap.memory_pressure);
    println!("Thermal Level    : {}", snap.thermal_level);
    println!(
        "Power            : {}{}",
        if snap.on_ac_power {
            "AC Power"
        } else {
            "Battery"
        },
        snap.battery_percent
            .map(|b| format!(" ({b:.0}%)"))
            .unwrap_or_default()
    );
    println!(
        "Ollama Process   : {} (RSS: {:.1} MB, CPU: {:.1}%)",
        if snap.ollama_running {
            "Running"
        } else {
            "Idle / Not Running"
        },
        snap.ollama_rss_mb,
        snap.ollama_cpu_percent
    );
    println!(
        "Gemini API Key   : {}",
        if has_gemini {
            "Configured (Primary for public synthesis)"
        } else {
            "Not set (export GEMINI_API_KEY or store in macOS Keychain)"
        }
    );
    println!();
    println!(
        "Guard Pre-flight (Public task)  : {}",
        fmt_decision(&public_decision)
    );
    println!(
        "Guard Pre-flight (Private task) : {}",
        fmt_decision(&private_decision)
    );

    if let Ok(store) = Store::open(&cfg.db_path())
        && let Ok(summary) = store.telemetry_summary(7)
    {
        println!();
        println!("=== Last 7 Days Inference Telemetry ===");
        println!(
            "Runs             : {} total ({} Gemini, {} local Ollama)",
            summary.total_runs, summary.cloud_runs, summary.local_runs
        );
        println!("Overload Events  : {}", summary.overloaded_events);
        println!("Peak Ollama RSS  : {:.1} MB", summary.peak_ollama_rss_mb);
        println!("Avg Local Time   : {:.0} ms", summary.avg_local_latency_ms);
    }

    Ok(())
}

fn fmt_decision(decision: &GuardDecision) -> String {
    match decision {
        GuardDecision::AllowLocal => "OK — Safe to run local Ollama".into(),
        GuardDecision::FallbackCloud { reason } => {
            format!("THROTTLED -> Fallback to Gemini ({reason})")
        }
        GuardDecision::Defer { reason } => format!("DEFERRED — Waiting for Mac idle ({reason})"),
    }
}

fn cmd_sources(sources_path: &Path) -> Result<()> {
    let sources = SourcesFile::load(sources_path)?;
    println!("=== Configured Knowledge Radar Sources ===");
    for s in &sources.sources {
        let mark = if s.enabled { "ON " } else { "OFF" };
        println!(
            "[{mark}] {:<24} | {:<15} | {:<14} | {}",
            s.name,
            s.kind.to_string(),
            s.skill_domain.to_string(),
            s.target
        );
    }
    Ok(())
}

fn cmd_add_channel(sources_path: &Path, url: &str, name: &str, domain: &str) -> Result<()> {
    let mut sources = SourcesFile::load(sources_path)?;
    let normalized = if url.contains("/videos") || url.contains("feeds/videos.xml") {
        url.trim().to_string()
    } else {
        format!("{}/videos", url.trim().trim_end_matches('/'))
    };
    if sources.sources.iter().any(|s| s.target == normalized) {
        println!(
            "Channel '{}' is already tracked in {}",
            name,
            sources_path.display()
        );
        return Ok(());
    }
    let skill_domain = match domain.trim().to_ascii_lowercase().as_str() {
        "system_design" | "network" | "networking" | "it" => SkillDomain::SystemDesign,
        "dsa_algorithms" | "dsa" | "jobs" | "tech_jobs" => SkillDomain::DsaAlgorithms,
        "reverse_eng" | "security" => SkillDomain::ReverseEng,
        "rust_systems" | "systems" => SkillDomain::RustSystems,
        "frontend_craft" | "frontend" => SkillDomain::FrontendCraft,
        _ => SkillDomain::AiWorkflow,
    };
    let id = format!("yt-{}", slugify(name));
    sources.sources.push(SourceConfig {
        id: id.clone(),
        name: name.trim().to_string(),
        kind: SourceKind::YoutubeChannel,
        target: normalized.clone(),
        skill_domain,
        enabled: true,
    });
    sources.save(sources_path)?;
    println!(
        "Added YouTube channel '{}' ({id}) -> {normalized} [domain: {skill_domain}]",
        name.trim()
    );
    Ok(())
}

async fn cmd_digest(
    cfg: &AppConfig,
    sources: &SourcesFile,
    dry_run: bool,
    local_only: bool,
    offline_local_only: bool,
    limit_override: Option<usize>,
    force_clip: bool,
) -> Result<()> {
    let mut store = Store::open(&cfg.db_path())?;
    let ingestor = Ingestor::new();
    let router = HybridRouter::new(cfg.clone());

    let max_external = limit_override.unwrap_or(cfg.ai.daily_external_limit);
    let max_local = limit_override.unwrap_or(cfg.ai.daily_local_course_limit);

    let mut external_candidates = Vec::new();
    let mut local_candidates = Vec::new();

    for source in &sources.sources {
        if !source.enabled {
            continue;
        }
        let is_local_source =
            matches!(source.kind, SourceKind::LocalCourses | SourceKind::BrainRaw);
        if offline_local_only && !is_local_source {
            continue;
        }

        let per_source_limit = if is_local_source { max_local + 2 } else { 2 };
        match ingestor.fetch_source(source, per_source_limit).await {
            Ok(items) => {
                for item in items {
                    if store.has_item_hash(&item.content_hash)? {
                        continue;
                    }
                    if is_local_source {
                        local_candidates.push(item);
                    } else {
                        external_candidates.push(item);
                    }
                }
            }
            Err(err) => {
                eprintln!("[warn] skipped source '{}': {err}", source.name);
            }
        }
    }

    external_candidates.truncate(max_external);
    local_candidates.truncate(max_local);

    let mut selected = external_candidates;
    selected.extend(local_candidates);

    if selected.is_empty() {
        println!("No new undigested items found today.");
        return Ok(());
    }

    println!(
        "Processing {} item(s) (mode: {})...",
        selected.len(),
        if dry_run { "dry-run" } else { "live" }
    );

    let mut daily_entries = Vec::new();
    for item in &selected {
        println!("  -> [{}] {}", item.source_name, item.title);
        match router.synthesize(item, dry_run, local_only).await {
            Ok(out) => {
                let clip_res = prepare_highlight_clip(
                    &item.url_or_path,
                    &out.concept.slug,
                    out.concept.highlight_start_secs,
                    &cfg.paths.brain_dir,
                    &cfg.media,
                    force_clip && !dry_run,
                )?;

                if dry_run {
                    println!(
                        "     [dry-run] slug={} | provider={} | diagram={} lines | quizzes={}",
                        out.concept.slug,
                        out.telemetry.provider,
                        out.concept.mermaid_diagram.lines().count(),
                        out.concept.quizzes.len()
                    );
                    if let Some(link) = &clip_res.deep_link {
                        println!("     [dry-run] highlight link: {link}");
                    }
                } else {
                    let (full_path, rel_path) = write_concept_file(
                        &cfg.paths.brain_dir,
                        item,
                        &out.concept,
                        clip_res.local_clip_rel_path.as_deref(),
                        clip_res.deep_link.as_deref(),
                    )?;
                    store.save_concept(
                        item,
                        &out.concept,
                        &rel_path,
                        clip_res.local_clip_rel_path.as_deref(),
                    )?;
                    store.record_telemetry(&out.telemetry)?;

                    println!(
                        "     [saved] {} (provider: {}, {}ms)",
                        full_path.display(),
                        out.telemetry.provider,
                        out.telemetry.latency_ms
                    );

                    daily_entries.push(DailyEntry {
                        slug: out.concept.slug.clone(),
                        title: out.concept.title.clone(),
                        source_name: item.source_name.clone(),
                        skill_domain: out.concept.skill_domain.to_string(),
                    });
                }
            }
            Err(err) => {
                let msg = err.to_string();
                if !dry_run && (msg.contains("hype/slop") || msg.contains("signal judge")) {
                    let pre = assess_slop_prefilter(item, &cfg.quality);
                    let reasons = if pre.reasons.is_empty() {
                        vec![msg.clone()]
                    } else {
                        pre.reasons
                    };
                    let _ = store.record_slop_block(
                        &item.source_name,
                        &item.title,
                        &item.url_or_path,
                        pre.signal_score,
                        &reasons,
                    );
                }
                eprintln!("     [skipped] {msg}");
            }
        }
    }

    if !dry_run {
        println!(
            "Slop Shield: {} hype/slop item(s) blocked today",
            store.slop_blocked_today()?
        );
    }

    if !dry_run && !daily_entries.is_empty() {
        let today = Utc::now().format("%Y-%m-%d").to_string();
        let reviews: Vec<DueReviewEntry> = store
            .upcoming_reviews(7)?
            .into_iter()
            .map(|r| DueReviewEntry {
                slug: r.concept_slug,
                title: r.title,
                due_at: r.due_at,
            })
            .collect();
        let daily_path =
            write_daily_quest_note(&cfg.paths.brain_dir, &today, &daily_entries, &reviews)?;
        println!("Daily Quest note updated: {}", daily_path.display());
    }

    Ok(())
}

fn cmd_search(cfg: &AppConfig, query: &str, tag: Option<&str>, limit: usize) -> Result<()> {
    let store = Store::open(&cfg.db_path())?;
    let hits = store.search_concepts_filtered(query, tag, limit)?;
    if hits.is_empty() {
        println!("No concepts matched '{query}'.");
        return Ok(());
    }
    println!("=== Search Results for '{query}' ===");
    for h in hits {
        println!("- [{}] {} ({})", h.skill_domain, h.title, h.wiki_path);
        println!("  {}", h.tldr);
    }
    Ok(())
}

fn cmd_career(cfg: &AppConfig, write: bool, per_skill: usize) -> Result<()> {
    let dir = &cfg.paths.job_search_dir;
    let Some(apps) = learnforge_portfolio::load_vault_applications(dir) else {
        anyhow::bail!(
            "No '{}' folder in {} — set [paths] job_search_dir to your Obsidian job-search vault",
            learnforge_portfolio::job_hunt::VAULT_APPLICATIONS_DIR,
            dir.display()
        );
    };
    let store = Store::open(&cfg.db_path())?;
    let mut focus = Vec::new();
    for skill in learnforge_portfolio::interview_skills(&apps) {
        let cards = store
            .search_concepts(&skill.skill, per_skill)?
            .into_iter()
            .map(|h| learnforge_portfolio::FocusCard {
                title: h.title,
                wiki_path: h.wiki_path,
                tldr: h.tldr,
            })
            .collect::<Vec<_>>();
        focus.push((skill, cards));
    }
    let today = chrono::Local::now().date_naive();
    let link_cards = dir.starts_with(&cfg.paths.brain_dir);
    let note = learnforge_portfolio::render_interview_focus(today, &focus, link_cards);
    if write {
        let path = dir.join(learnforge_portfolio::INTERVIEW_FOCUS_NOTE);
        std::fs::write(&path, &note)?;
        println!("Wrote {}", path.display());
    } else {
        print!("{note}");
    }
    Ok(())
}

fn cmd_status(cfg: &AppConfig) -> Result<()> {
    let store = Store::open(&cfg.db_path())?;
    let summary = store.status_summary()?;
    let tree = store.skill_tree()?;
    let upcoming = store.upcoming_reviews(7)?;

    println!("=== LearnForge Progress ===");
    println!("Learned Concepts : {}", summary.total_concepts);
    println!("Boss Quizzes     : {}", summary.total_quizzes);
    println!(
        "Daily Flame      : {} {} day(s){}",
        if summary.flame_lit_today {
            "🔥"
        } else {
            "○"
        },
        summary.current_streak,
        if summary.flame_lit_today {
            " · lit today"
        } else {
            " · not lit yet (1 review / quiz / repo apply)"
        }
    );
    println!(
        "Streak Freezes   : {}/{}",
        summary.streak_freezes, MAX_STREAK_FREEZES
    );
    println!(
        "Builder XP       : {} XP ({} repo apply/applies)",
        summary.builder_xp, summary.repo_applies
    );
    println!(
        "Slop Shield      : {} blocked today",
        summary.slop_blocked_today
    );
    println!("Today Stages     : {}/3", summary.today_stages_completed);
    println!("Total XP         : {} XP", summary.total_xp);
    println!(
        "Reviews Due      : {} now / {} within 7 days",
        summary.due_now, summary.due_within_7_days
    );

    println!();
    println!("=== Skill Tree ===");
    for s in tree {
        println!(
            "- {:<32} Lv.{:<2} ({:>3} XP, {:>3}% | {} cards)",
            s.label, s.level, s.xp, s.progress_pct, s.concepts_count
        );
    }

    if !upcoming.is_empty() {
        println!();
        println!("=== Upcoming 3/7-Day Reviews ===");
        for r in upcoming {
            println!(
                "- {} [{}] (due: {}) -> {}",
                r.title,
                r.skill_domain,
                &r.due_at[..r.due_at.len().min(10)],
                r.wiki_path
            );
        }
    }

    Ok(())
}

fn cmd_review(cfg: &AppConfig, slug: &str, rating_str: &str) -> Result<()> {
    let rating = match rating_str.to_ascii_lowercase().as_str() {
        "again" => ReviewRating::Again,
        "hard" => ReviewRating::Hard,
        "good" => ReviewRating::Good,
        "easy" => ReviewRating::Easy,
        other => anyhow::bail!("invalid rating '{other}' (expected: again | hard | good | easy)"),
    };
    let mut store = Store::open(&cfg.db_path())?;
    let next = store.submit_review(slug, rating)?;
    println!(
        "Reviewed '{slug}' ({rating_str}) -> next review: {} (reps: {}, state: {})",
        next.due_at.format("%Y-%m-%d"),
        next.reps,
        next.state
    );
    let summary = store.status_summary()?;
    println!(
        "Daily Flame      : 🔥 {} day(s) · freezes {}/{}",
        summary.current_streak, summary.streak_freezes, MAX_STREAK_FREEZES
    );
    Ok(())
}

fn cmd_apply(cfg: &AppConfig, slug: &str, project: Option<&str>) -> Result<()> {
    let store = Store::open(&cfg.db_path())?;
    let out = store.apply_concept_to_repo(slug, project)?;
    let target = out.project_name.as_deref().unwrap_or("a repo");
    if out.already_applied {
        println!(
            "'{slug}' was already applied — no XP awarded (Builder XP total: {} XP).",
            out.builder_xp_total
        );
    } else {
        println!(
            "Applied '{slug}' in {target} -> +{} Builder XP (total: {} XP)",
            out.xp_awarded, out.builder_xp_total
        );
    }
    println!(
        "Daily Flame      : {} {} day(s) · freezes {}/{}{}",
        if out.flame.streak.flame_lit_today {
            "🔥"
        } else {
            "○"
        },
        out.flame.streak.current_streak,
        out.flame.streak.freezes_available,
        MAX_STREAK_FREEZES,
        if out.flame.freeze_granted {
            " (+1 freeze banked)"
        } else {
            ""
        }
    );
    Ok(())
}

fn cmd_short(cfg: &AppConfig, slug: &str) -> Result<()> {
    let store = Store::open(&cfg.db_path())?;
    let concept = store
        .get_concept_by_slug(slug)?
        .ok_or_else(|| anyhow::anyhow!("concept '{slug}' not found in SQLite"))?;
    let out = generate_narrated_short(
        &concept.slug,
        &concept.title,
        &concept.skill_domain,
        &concept.tldr,
        &concept.mental_model,
        &cfg.paths.brain_dir,
    )?;
    println!("Generated narrated visual short: {}", out.display());
    Ok(())
}

fn cmd_projects(portfolio_path: &Path) -> Result<()> {
    let portfolio = PortfolioFile::load(portfolio_path)?;
    let reports = scan_portfolio(&portfolio);

    println!("=== LearnForge Portfolio Ship-Readiness Scan ===");
    for r in reports {
        let filled = (r.completeness_pct as usize) / 10;
        let bar = format!("[{}{}]", "#".repeat(filled), "-".repeat(10 - filled));
        println!(
            "\n{} {:>3}%  {}  ({})",
            bar, r.completeness_pct, r.name, r.ship_verdict
        );
        println!("  Role Focus : {}", r.role_focus);
        println!("  Pain Solved: {}", r.core_pain_solved);
        if let Some(branch) = &r.git_branch {
            println!(
                "  Git        : branch '{}' | {} uncommitted | last commit: {}d ago",
                branch,
                r.uncommitted_files,
                r.days_since_last_commit
                    .map(|d| d.to_string())
                    .unwrap_or_else(|| "?".into())
            );
        }
        println!("  Next Step  : {}", r.concrete_next_step);
    }
    Ok(())
}

fn cmd_course(cfg: &AppConfig, courses_path: &Path, action: CourseAction) -> Result<()> {
    match action {
        CourseAction::List => {
            let file = CoursesFile::load(courses_path)?;
            println!("=== Active Course Platforms ===");
            for c in file.views() {
                let filled = (c.progress_pct as usize) / 10;
                let bar = format!("[{}{}]", "#".repeat(filled), "-".repeat(10 - filled));
                println!(
                    "{} {:>3}%  {:<16} | {} ({}/{})",
                    bar, c.progress_pct, c.id, c.platform, c.completed_lessons, c.total_lessons
                );
                if let Some(nudge) = c.nudge {
                    println!("             -> {nudge}");
                }
            }
        }
        CourseAction::Log {
            id,
            lesson,
            url,
            note,
        } => {
            let updated = log_course_lesson(
                courses_path,
                &cfg.paths.brain_dir,
                &id,
                &lesson,
                url.as_deref(),
                note.as_deref(),
            )?;
            let store = Store::open(&cfg.db_path())?;
            let _ = store.award_xp(30, Some(&updated.skill_domain), false);
            println!(
                "Logged lesson '{}' for {} ({}/{}) +30 XP",
                lesson, updated.platform, updated.completed_lessons, updated.total_lessons
            );
        }
    }
    Ok(())
}

fn cmd_export_web(
    cfg: &AppConfig,
    portfolio_path: &Path,
    courses_path: &Path,
    output_path: &Path,
) -> Result<()> {
    let store = Store::open(&cfg.db_path())?;
    let health = capture_snapshot();
    let guard_public = fmt_decision(&evaluate_local_guard(&health, &cfg.guard, false));
    let guard_private = fmt_decision(&evaluate_local_guard(&health, &cfg.guard, true));

    let projects = PortfolioFile::load(portfolio_path)
        .map(|p| scan_portfolio(&p))
        .unwrap_or_default();
    let courses = CoursesFile::load(courses_path)
        .map(|c| c.views())
        .unwrap_or_default();

    let snapshot = serde_json::json!({
        "generated_at": Utc::now().to_rfc3339(),
        "status": store.status_summary()?,
        "skill_tree": store.skill_tree()?,
        "concepts": store.list_concepts(40)?,
        "quizzes": store.list_recent_quizzes(24)?,
        "reviews": store.upcoming_reviews(7)?,
        "hints": store.recent_project_hints(10)?,
        "slop_log": store.recent_slop_blocks(20)?,
        "projects": projects,
        "courses": courses,
        "health": health,
        "guard_public": guard_public,
        "guard_private": guard_private,
        "telemetry": store.telemetry_summary(7)?
    });

    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(output_path, serde_json::to_string_pretty(&snapshot)?)?;
    println!(
        "Exported live web/iPhone snapshot to {}",
        output_path.display()
    );
    Ok(())
}

async fn cmd_capture_server(cfg: &AppConfig, courses_path: &Path, port: u16) -> Result<()> {
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr).await?;
    println!(
        "LearnForge Bookmarklet Capture Server listening on http://{addr}/api/lesson (local-only)"
    );

    loop {
        let (mut stream, _) = listener.accept().await?;
        let mut buf = vec![0u8; 16_384];
        let n = stream.read(&mut buf).await.unwrap_or(0);
        if n == 0 {
            continue;
        }
        let req = String::from_utf8_lossy(&buf[..n]);

        if req.starts_with("OPTIONS ") {
            let resp = "HTTP/1.1 204 No Content\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\nContent-Length: 0\r\n\r\n";
            let _ = stream.write_all(resp.as_bytes()).await;
            continue;
        }

        let body = req.split("\r\n\r\n").nth(1).unwrap_or("").trim();
        let (status_line, resp_body) = match serde_json::from_str::<serde_json::Value>(body) {
            Ok(v) => {
                let url = v["url"].as_str().unwrap_or("");
                let lesson = v["title"].as_str().unwrap_or("Completed Lesson");
                let note = v["note"].as_str();
                let course_id = v["course_id"]
                    .as_str()
                    .unwrap_or_else(|| infer_course_id_from_url(url));

                match log_course_lesson(
                    courses_path,
                    &cfg.paths.brain_dir,
                    course_id,
                    lesson,
                    Some(url),
                    note,
                ) {
                    Ok(updated) => {
                        if let Ok(store) = Store::open(&cfg.db_path()) {
                            let _ = store.award_xp(30, Some(&updated.skill_domain), false);
                        }
                        println!(
                            "[captured] {} — '{}' ({}/{})",
                            updated.platform,
                            lesson,
                            updated.completed_lessons,
                            updated.total_lessons
                        );
                        (
                            "HTTP/1.1 200 OK",
                            serde_json::json!({
                                "ok": true,
                                "platform": updated.platform,
                                "completed": updated.completed_lessons,
                                "total": updated.total_lessons
                            })
                            .to_string(),
                        )
                    }
                    Err(e) => (
                        "HTTP/1.1 400 Bad Request",
                        serde_json::json!({ "ok": false, "error": e.to_string() }).to_string(),
                    ),
                }
            }
            Err(e) => (
                "HTTP/1.1 400 Bad Request",
                serde_json::json!({ "ok": false, "error": format!("invalid json: {e}") })
                    .to_string(),
            ),
        };

        let response = format!(
            "{status_line}\r\nContent-Type: application/json\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: {}\r\n\r\n{resp_body}",
            resp_body.len()
        );
        let _ = stream.write_all(response.as_bytes()).await;
    }
}

fn resolve_ntfy_topic(cli_topic: Option<&str>) -> Option<String> {
    if let Some(t) = cli_topic
        && !t.trim().is_empty()
    {
        return Some(t.trim().to_string());
    }
    if let Ok(env_t) = std::env::var("LEARNFORGE_NTFY_TOPIC")
        && !env_t.trim().is_empty()
    {
        return Some(env_t.trim().to_string());
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(out) = std::process::Command::new("/usr/bin/security")
            .args(["find-generic-password", "-s", "learnforge-ntfy-topic", "-w"])
            .output()
            && out.status.success()
        {
            let val = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !val.is_empty() {
                return Some(val);
            }
        }
    }
    None
}

const DAILY_WHATS_NEW: &[(&str, &str)] = &[
    (
        "🔥 Agent-Native & Agent Harness",
        "真正的 Agent-Native 是 CLI/MCP 契約＋沙盒驗證，不是塞聊天框（3 分鐘開刷）",
    ),
    (
        "🔥 Software Factory & Spec-Driven Dev",
        "人守 Gate 1 規格與 Gate 2 驗收，中間用測試＋跨模型審查穩定交付",
    ),
    (
        "🔥 Context Engineering & RLVR",
        "Prompt 咒語退場：精準管理 Context RAM＋可驗證測試獎勵才是新護城河",
    ),
    (
        "🛡️ IBM Open-Shell Agent Sandboxes",
        "用佔位符密鑰替換＋Default-Deny 代理防 Prompt Injection 外洩 Token",
    ),
    (
        "🏗️ 4-Workload AI Agent Architecture",
        "別讓 GPU 跑閒置 while 迴圈：推論(GPU)、迴圈(CPU)、工具(沙盒)、狀態(DB)拆開擴展",
    ),
    (
        "🧠 Andrej Karpathy: Pretraining → SFT → RLVR",
        "3.5 小時 LLM 長片濃縮成 3 分鐘：看懂幻覺成因與可驗證推理湧現",
    ),
    (
        "⚡ CS Dojo: 7 Agent Orchestration Patterns",
        "避開多 Agent 協作稅：Builder/Verifier 分離＋原文直傳規格（Verbatim）",
    ),
    (
        "🌐 HTTP/3 QUIC vs TCP HoL Blocking",
        "為什麼手機從 Wi-Fi 切 5G 不會斷線？QUIC Connection ID 3 分鐘搞懂",
    ),
    (
        "🦀 Jon Gjengset: Rust Lifetimes & Tokio Async",
        "編譯期讀寫鎖消除 Data Race＋為什麼 async 裡不能阻塞 Worker Thread",
    ),
    (
        "💼 Hello Interview: System Design Rubric",
        "45 分鐘系統設計高分節奏：先簡後繁、用真實瓶頸驅動引入 Redis/Kafka",
    ),
];

fn send_macos_notification(title: &str, subtitle: &str, body: &str) {
    #[cfg(target_os = "macos")]
    {
        let esc = |s: &str| {
            s.replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('\n', " · ")
        };
        let script = format!(
            "display notification \"{}\" with title \"{}\" subtitle \"{}\"",
            esc(body),
            esc(title),
            esc(subtitle)
        );
        let _ = std::process::Command::new("/usr/bin/osascript")
            .args(["-e", &script])
            .output();
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (title, subtitle, body);
    }
}

async fn cmd_notify(
    cfg: &AppConfig,
    portfolio_path: &Path,
    cli_topic: Option<&str>,
    dry_run: bool,
) -> Result<()> {
    let store = Store::open(&cfg.db_path())?;
    let status = store.status_summary()?;
    let jh = load_job_hunt_summary(&cfg.paths.job_search_dir, 10);
    let ready_project = PortfolioFile::load(portfolio_path)
        .ok()
        .map(|p| scan_portfolio(&p))
        .unwrap_or_default()
        .into_iter()
        .find(|p| p.ready_to_deploy && p.live_url.is_none());

    let day_idx = (Utc::now().ordinal() as usize) % DAILY_WHATS_NEW.len();
    let (whats_new_topic, whats_new_pitch) = DAILY_WHATS_NEW[day_idx];

    let scores = format!(
        "Resume {} | LI {} | GH {}",
        jh.resume_score
            .map(|s| s.to_string())
            .unwrap_or_else(|| "-".into()),
        jh.linkedin_score
            .map(|s| s.to_string())
            .unwrap_or_else(|| "-".into()),
        jh.github_score
            .map(|s| s.to_string())
            .unwrap_or_else(|| "-".into()),
    );

    let mut lines = vec![
        format!("🆕 今日最值得學：{whats_new_topic}"),
        format!("💡 {whats_new_pitch}"),
        format!(
            "📊 {scores} · {} · 🔥 Streak {} 天",
            if jh.source_present {
                format!("本週投遞 {}/{}", jh.applied_this_week, jh.weekly_target)
            } else {
                "求職來源未讀到".to_string()
            },
            status.current_streak
        ),
        format!("🎯 {}", jh.next_action),
    ];
    if let Some(proj) = ready_project {
        lines.push(format!(
            "🚀 待部署：{} ({}%)",
            proj.name, proj.completeness_pct
        ));
    }
    if status.due_now > 0 {
        lines.push(format!("🧠 今日待複習 FSRS 卡片：{} 張", status.due_now));
    }

    let title = if jh.followups_due > 0 {
        format!(
            "LearnForge · {} 筆 Follow-up 到期 + 今日新知",
            jh.followups_due
        )
    } else {
        format!("LearnForge 今日新知 · {whats_new_topic}")
    };
    let body = lines.join("\n");

    if dry_run {
        println!("=== Daily Push Preview (macOS + iPhone ntfy) ===");
        println!("Title: {title}");
        println!("{body}");
        println!("Click: https://learnforge-alpha.vercel.app");
        return Ok(());
    }

    // 1. Always deliver native macOS Notification Center banner (zero setup, instant motivation).
    let mac_body = format!("{whats_new_pitch} | {}", jh.next_action);
    send_macos_notification("LearnForge 今日新知 & 學習提醒", whats_new_topic, &mac_body);
    println!("Sent macOS Notification Center alert: {title}");

    // 2. Also push to iPhone via ntfy.sh whenever a private topic is configured.
    if let Some(topic) = resolve_ntfy_topic(cli_topic) {
        let url = format!("https://ntfy.sh/{topic}");
        let client = reqwest::Client::new();
        let resp = client
            .post(&url)
            .header("Title", &title)
            .header("Tags", "fire,rocket,briefcase")
            .header("Click", "https://learnforge-alpha.vercel.app")
            .body(body)
            .send()
            .await?;

        if !resp.status().is_success() {
            anyhow::bail!("ntfy.sh returned HTTP {}", resp.status());
        }
        println!("Sent iPhone push notification to https://ntfy.sh/{topic}");
    } else {
        println!(
            "Tip: iPhone push via ntfy.sh not configured yet (macOS alert already sent). Save a private topic with:\n  security add-generic-password -a \"$USER\" -s learnforge-ntfy-topic -w \"<your-secret-topic>\" -U"
        );
    }
    Ok(())
}
