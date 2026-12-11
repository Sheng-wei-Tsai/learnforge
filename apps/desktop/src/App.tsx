import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import NumberFlow from "@number-flow/react";
import { Toaster, toast as sonnerToast } from "sonner";
import { ChannelWorlds } from "./components/ChannelWorlds";
import { MermaidDiagram } from "./components/MermaidDiagram";
import { getSeedSlopLog } from "./channelWorlds";
import {
  burstBuilderReward,
  burstFlameIgnite,
  burstMilestone,
  isSoundMuted,
  playBuilderApply,
  playClick,
  playError,
  playFlameIgnite,
  playSuccess,
  setSoundMuted,
  spawnFloatingXp,
} from "./lib/dopamine";
import {
  detectInitialLang,
  getDemoContent,
  localizeCourseNudge,
  localizeJobAction,
  localizeProjectStep,
  UI_COPY,
  type Lang,
} from "./i18n";
import type { ConceptSummary, DashboardPayload } from "./types";

type TabKey = "projects" | "channels" | "quest" | "wiki" | "health";

/** Evidence tags mirrored from crates/ai/src/slop.rs HIGH_SIGNAL_TERMS. */
const EVIDENCE_TAGS = [
  "benchmark",
  "unhobbling",
  "progressive disclosure",
  "latency",
  "harness",
  "verification-first",
  "context pruning",
  "worktree",
  "mcp",
  "throughput",
  "raft",
  "idempotency",
] as const;

const ACTIVE_REPO_HOOKS = [
  "health-tracking",
  "au-safety-net",
  "au-microsaas-studio",
  "agent-dotfiles",
] as const;

const BUILDER_APPLY_XP = 40;

function evidenceTagsFor(concept: ConceptSummary): string[] {
  const hay = `${concept.tags.join(" ")} ${concept.tldr} ${concept.mental_model}`.toLowerCase();
  return EVIDENCE_TAGS.filter((t) => hay.includes(t)).slice(0, 4);
}

function repoHookFor(concept: ConceptSummary): string {
  const domain = concept.skill_domain;
  if (domain === "ai_workflow") {
    return `Wire this into agent-dotfiles harness / progressive disclosure for ${ACTIVE_REPO_HOOKS[3]} digests.`;
  }
  if (domain === "system_design" || domain.includes("health")) {
    return `Apply the trade-off in health-tracking ingestion / au-safety-net data path.`;
  }
  if (domain === "frontend_craft") {
    return `Ship a 1-line UX guard in au-microsaas-studio using this pattern.`;
  }
  const idx = concept.title.length % ACTIVE_REPO_HOOKS.length;
  return `Apply in ${ACTIVE_REPO_HOOKS[idx]}: one concrete PR that uses this concept.`;
}

function SignalBadge({ score, tags }: { score: number; tags?: string[] }) {
  const verified = score >= 80;
  return (
    <span className="signal-badge-wrap">
      <span className="signal-badge">
        Signal {score}/100{verified ? " · Verified Engineering" : ""}
      </span>
      {tags && tags.length > 0 && (
        <span className="evidence-tags">
          {tags.map((t) => (
            <span key={t} className="evidence-tag">
              {t}
            </span>
          ))}
        </span>
      )}
    </span>
  );
}

const BASE_FALLBACK: DashboardPayload = {
  status: {
    total_concepts: 3,
    total_quizzes: 2,
    due_now: 1,
    due_within_7_days: 2,
    total_xp: 410,
    current_streak: 6,
    streak_freezes: 1,
    flame_lit_today: false,
    today_stages_completed: 1,
  },
  skill_tree: [
    { domain: "ai_workflow", label: "AI Engineering & Workflows", xp: 160, level: 1, progress_pct: 80, concepts_count: 1 },
    { domain: "system_design", label: "System Design & Distributed", xp: 130, level: 1, progress_pct: 65, concepts_count: 1 },
    { domain: "dsa_algorithms", label: "DSA & Algorithms (Real Cases)", xp: 120, level: 1, progress_pct: 60, concepts_count: 1 },
    { domain: "reverse_eng", label: "Reverse Engineering & Internals", xp: 40, level: 1, progress_pct: 20, concepts_count: 0 },
    { domain: "rust_systems", label: "Rust & Native Systems", xp: 90, level: 1, progress_pct: 45, concepts_count: 0 },
    { domain: "frontend_craft", label: "Frontend / UI Craft", xp: 60, level: 1, progress_pct: 30, concepts_count: 0 },
  ],
  concepts: [],
  quizzes: [],
  reviews: [],
  hints: [],
  projects: [],
  courses: [],
  job_hunt: {
    resume_score: 93,
    linkedin_score: 85,
    github_score: 75,
    market_postings: 37,
    total_applied: 0,
    applied_this_week: 0,
    weekly_target: 10,
    active_applications: 0,
    interviews: 0,
    offers: 0,
    followups_due: 0,
    next_action: "本週投遞 0/10：再精準投 2 份 Brisbane / AU-Remote 職缺並用 funnel.py add 打卡！",
  },
  health: {
    captured_at: "2026-12-03T10:00:00Z",
    cpu_usage_percent: 21.4,
    ram_used_gb: 21.2,
    ram_total_gb: 36.0,
    ram_usage_percent: 58.9,
    swap_used_gb: 0.0,
    memory_pressure: "Normal",
    thermal_level: "Nominal",
    on_ac_power: true,
    battery_percent: 100,
    ollama_running: false,
    ollama_rss_mb: 0,
    ollama_cpu_percent: 0,
  },
  guard_public: "OK — Safe for local Ollama (Google AI Studio primary)",
  guard_private: "OK — Safe for local Ollama (Zero cloud exfiltration)",
  telemetry: {
    total_runs: 12,
    local_runs: 3,
    cloud_runs: 9,
    overloaded_events: 0,
    peak_ollama_rss_mb: 1450,
    avg_local_latency_ms: 820,
  },
};

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

function detectInitialShowcaseMode(): boolean {
  if (typeof window === "undefined") return false;
  const params = new URLSearchParams(window.location.search);
  const mode = params.get("mode");
  if (mode === "showcase" || mode === "recruiter") return true;
  if (mode === "cockpit") return false;
  return params.get("lang") === "en";
}

export function App() {
  const [lang, setLang] = useState<Lang>(detectInitialLang);
  const [showcaseMode, setShowcaseMode] = useState<boolean>(detectInitialShowcaseMode);
  const [activeDemo, setActiveDemo] = useState<{
    name: string;
    url: string;
    repoUrl: string | null;
    caseStudyUrl: string | null;
  } | null>(null);
  const [tab, setTab] = useState<TabKey>("projects");
  const [data, setData] = useState<DashboardPayload>(BASE_FALLBACK);
  const [snapshotReady, setSnapshotReady] = useState(isTauriRuntime);
  const [answered, setAnswered] = useState<Record<string, number>>({});
  const [combo, setCombo] = useState(0);
  const [searchQuery, setSearchQuery] = useState("");
  const [activeTag, setActiveTag] = useState<string | null>(null);
  const [showAnswerMap, setShowAnswerMap] = useState<Record<string, boolean>>({});
  const [expandedProject, setExpandedProject] = useState<string | null>(null);
  const [showSlopDrawer, setShowSlopDrawer] = useState(false);
  const [appliedRepos, setAppliedRepos] = useState<Record<string, boolean>>({});
  const [sprintRecallOpen, setSprintRecallOpen] = useState(false);
  const [soundMuted, setSoundMutedState] = useState<boolean>(isSoundMuted);
  const [flameJustLit, setFlameJustLit] = useState(false);
  const [xpPulsing, setXpPulsing] = useState(false);
  const flamePillRef = useRef<HTMLSpanElement | null>(null);
  const flameStateRef = useRef({ lit: false, streak: 0 });
  flameStateRef.current = {
    lit: !!data.status.flame_lit_today,
    streak: data.status.current_streak || 0,
  };

  const t = UI_COPY[lang];
  const demo = useMemo(() => getDemoContent(lang), [lang]);
  const isZh = lang === "zh";

  const toggleSound = () => {
    const next = !soundMuted;
    setSoundMutedState(next);
    setSoundMuted(next);
    if (!next) playClick();
  };

  const pulseXp = useCallback(() => {
    setXpPulsing(true);
    window.setTimeout(() => setXpPulsing(false), 380);
  }, []);

  const toggleLang = () => {
    playClick();
    const next: Lang = lang === "zh" ? "en" : "zh";
    setLang(next);
    window.localStorage.setItem("learnforge_lang", next);
    document.documentElement.lang = next === "zh" ? "zh-Hant" : "en";
  };

  useEffect(() => {
    document.documentElement.lang = lang === "zh" ? "zh-Hant" : "en";
  }, [lang]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setShowSlopDrawer(false);
        setActiveDemo(null);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  const flash = useCallback((msg: string, kind: "default" | "success" | "error" = "default") => {
    if (kind === "success") {
      sonnerToast.success(msg);
    } else if (kind === "error") {
      sonnerToast.error(msg);
    } else {
      sonnerToast(msg);
    }
  }, []);

  const refresh = useCallback(async () => {
    if (isTauriRuntime()) {
      try {
        const payload = await invoke<DashboardPayload>("get_dashboard_state");
        setData(payload);
      } catch (err) {
        flash(String(err));
      }
      return;
    }

    try {
      const resp = await fetch("/snapshot.json");
      if (resp.ok) {
        const snap = (await resp.json()) as Partial<DashboardPayload>;
        const learningEmpty =
          (snap.concepts?.length ?? 0) === 0 && (snap.status?.total_concepts ?? 0) === 0;
        setData((prev) => ({
          ...prev,
          ...snap,
          // Keep curated demo learning state when the live export is empty,
          // so the Vercel recruiter showcase never looks like a blank install.
          status: learningEmpty ? prev.status : (snap.status ?? prev.status),
          skill_tree: learningEmpty ? prev.skill_tree : (snap.skill_tree ?? prev.skill_tree),
          concepts: learningEmpty ? prev.concepts : (snap.concepts ?? prev.concepts),
          quizzes: learningEmpty ? prev.quizzes : (snap.quizzes ?? prev.quizzes),
          reviews: learningEmpty ? prev.reviews : (snap.reviews ?? prev.reviews),
          hints: learningEmpty ? prev.hints : (snap.hints ?? prev.hints),
          telemetry: learningEmpty ? prev.telemetry : (snap.telemetry ?? prev.telemetry),
          projects: snap.projects ?? prev.projects,
          courses: snap.courses ?? prev.courses,
          job_hunt: snap.job_hunt ?? prev.job_hunt,
          slop_log: snap.slop_log ?? prev.slop_log,
        }));
      }
    } catch {
      // Keep base fallback silently.
    } finally {
      setSnapshotReady(true);
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const activeConcepts = data.concepts.length > 0 ? data.concepts : demo.concepts;
  const activeQuizzes = data.quizzes.length > 0 ? data.quizzes : demo.quizzes;
  const activeReviews = data.reviews.length > 0 ? data.reviews : demo.reviews;
  const activeHints = data.hints.length > 0 ? data.hints : demo.hints;
  const activeSlopLog =
    data.slop_log && data.slop_log.length > 0 ? data.slop_log : getSeedSlopLog(lang);
  const slopBlockedToday = data.status.slop_blocked_today ?? activeSlopLog.length;

  const sprintConcept = useMemo(() => {
    const sorted = [...activeConcepts].sort((a, b) => b.signal_score - a.signal_score);
    return sorted[0] ?? null;
  }, [activeConcepts]);

  const sprintQuiz = useMemo(() => {
    if (!sprintConcept) return activeQuizzes[0] ?? null;
    return (
      activeQuizzes.find((q) => q.concept_slug === sprintConcept.slug) ??
      activeQuizzes[0] ??
      null
    );
  }, [activeQuizzes, sprintConcept]);

  const lightFlameLocal = useCallback(
    (originEl?: HTMLElement | null): boolean => {
      if (flameStateRef.current.lit) return false;
      const nextStreak = flameStateRef.current.streak + 1;
      const hitMilestone = nextStreak > 0 && nextStreak % 7 === 0;
      flameStateRef.current = { lit: true, streak: nextStreak };

      setData((prev) => {
        if (prev.status.flame_lit_today) return prev;
        let freezes = prev.status.streak_freezes ?? 0;
        if (hitMilestone) {
          freezes = Math.min(2, freezes + 1);
        }
        return {
          ...prev,
          status: {
            ...prev.status,
            current_streak: nextStreak,
            flame_lit_today: true,
            streak_freezes: freezes,
          },
        };
      });

      setFlameJustLit(true);
      window.setTimeout(() => setFlameJustLit(false), 900);
      playFlameIgnite();
      if (hitMilestone) {
        burstMilestone();
        spawnFloatingXp("❄ +1 STREAK FREEZE!", flamePillRef.current, "flame");
      } else {
        burstFlameIgnite(originEl ?? flamePillRef.current);
        spawnFloatingXp("🔥 FLAME LIT!", flamePillRef.current, "flame");
      }
      return true;
    },
    [],
  );

  const handleApplyToRepo = (
    conceptId: string,
    slug: string,
    originEl?: HTMLElement | null,
  ) => {
    if (appliedRepos[conceptId]) return;
    if (isTauriRuntime()) {
      // Persist in SQLite; on failure (e.g. demo concept not in the DB) keep the
      // optimistic local update below.
      void invoke("apply_to_repo", { slug, project: null })
        .then(() => refresh())
        .catch(() => undefined);
    }
    setAppliedRepos((prev) => ({ ...prev, [conceptId]: true }));
    setData((prev) => ({
      ...prev,
      status: {
        ...prev.status,
        total_xp: prev.status.total_xp + BUILDER_APPLY_XP,
      },
    }));
    const ignitedNow = lightFlameLocal(originEl);
    if (!ignitedNow) {
      playBuilderApply();
      burstBuilderReward(originEl);
    }
    pulseXp();
    spawnFloatingXp(`+${BUILDER_APPLY_XP} Builder XP`, originEl, "builder");
    flash(
      isZh
        ? `🛠️ 已標記套用到 Repo · +${BUILDER_APPLY_XP} Builder XP`
        : `🛠️ Applied to repo · +${BUILDER_APPLY_XP} Builder XP`,
      "success",
    );
  };

  const allTags = useMemo(() => {
    const set = new Set<string>();
    for (const c of activeConcepts) {
      set.add(c.skill_domain);
      for (const tag of c.tags) set.add(tag);
    }
    return Array.from(set).sort();
  }, [activeConcepts]);

  const filteredConcepts = useMemo(() => {
    return activeConcepts.filter((c) => {
      if (activeTag) {
        const match =
          c.skill_domain === activeTag || c.category === activeTag || c.tags.includes(activeTag);
        if (!match) return false;
      }
      if (!searchQuery.trim()) return true;
      const haystack = `${c.title} ${c.tldr} ${c.mental_model} ${c.tags.join(" ")} ${c.real_world_cases
        .map((r) => `${r.company_or_system} ${r.problem}`)
        .join(" ")}`.toLowerCase();
      return haystack.includes(searchQuery.toLowerCase());
    });
  }, [activeConcepts, activeTag, searchQuery]);

  const handleAnswerQuiz = async (
    quizId: string,
    optionIdx: number,
    correctIdx: number,
    skillDomain: string,
    baseXp: number,
    originEl?: HTMLElement | null,
  ) => {
    if (answered[quizId] !== undefined) return;
    setAnswered((prev) => ({ ...prev, [quizId]: optionIdx }));
    if (optionIdx === correctIdx) {
      const nextCombo = combo + 1;
      setCombo(nextCombo);
      const earned = baseXp + Math.min(nextCombo, 5) * 10;
      const ignitedNow = lightFlameLocal(originEl);
      if (!ignitedNow) {
        playSuccess(nextCombo);
      }
      pulseXp();
      spawnFloatingXp(
        nextCombo >= 2 ? `+${earned} XP · ${nextCombo}x 🔥` : `+${earned} XP`,
        originEl,
        nextCombo >= 2 ? "combo" : "xp",
      );
      if (isTauriRuntime()) {
        await invoke("complete_quiz", { skillDomain, xp: earned, incrementStage: true });
        await refresh();
      } else {
        setData((prev) => ({
          ...prev,
          status: {
            ...prev.status,
            total_xp: prev.status.total_xp + earned,
            today_stages_completed: Math.min(3, prev.status.today_stages_completed + 1),
          },
        }));
      }
      flash(t.toastCorrect(nextCombo, earned), "success");
    } else {
      setCombo(0);
      playError();
      flash(t.toastWrong, "error");
    }
  };

  const handleReview = async (
    slug: string,
    rating: "again" | "hard" | "good" | "easy",
    originEl?: HTMLElement | null,
  ) => {
    if (rating === "good" || rating === "easy") {
      const ignitedNow = lightFlameLocal(originEl);
      if (!ignitedNow) playSuccess(1);
      spawnFloatingXp(rating === "easy" ? "⚡ Easy +XP" : "✓ Recall +XP", originEl, "xp");
      pulseXp();
    } else {
      playClick();
    }
    if (isTauriRuntime()) {
      const nextDate = await invoke<string>("submit_review", { slug, rating });
      await refresh();
      flash(t.toastReviewed(rating, nextDate), "success");
    } else {
      flash(t.toastReviewed(rating), "success");
    }
  };

  const handleRateHint = async (hintId: string, feedback: "helpful" | "dismissed") => {
    if (isTauriRuntime()) {
      await invoke("rate_hint", { hintId, feedback });
      await refresh();
    } else {
      setData((prev) => ({
        ...prev,
        hints: activeHints.map((h) => (h.id === hintId ? { ...h, user_feedback: feedback } : h)),
        status:
          feedback === "helpful"
            ? { ...prev.status, total_xp: prev.status.total_xp + 30 }
            : prev.status,
      }));
    }
    flash(feedback === "helpful" ? t.toastHelpful : t.toastDismissed);
  };

  const handleGenerateShort = async (slug: string) => {
    if (!isTauriRuntime()) {
      flash(t.toastShortWeb);
      return;
    }
    try {
      flash(t.toastShortGenerating);
      const path = await invoke<string>("generate_short", { slug });
      flash(`🎬 ${path}`);
    } catch (err) {
      flash(String(err));
    }
  };

  return (
    <div className={`shell ${snapshotReady ? "is-ready" : "is-loading"}`}>
      <header className="topbar">
        <div className="brand">
          <div className="logo" aria-hidden>
            <img src="/logo-mark.png" alt="" width={40} height={40} />
          </div>
          <div>
            <h1>LearnForge</h1>
            <p className="subtitle">{t.subtitle}</p>
          </div>
        </div>
        <div className="hud-pills">
          <span
            ref={flamePillRef}
            className={`pill streak flame-pill ${data.status.flame_lit_today ? "lit" : ""} ${flameJustLit ? "just-lit" : ""}`}
            title={
              isZh
                ? "每日學習火焰：完成 1 次 FSRS / Quiz / Apply to Repo 即可點燃"
                : "Daily Learning Flame — light with 1 FSRS / Quiz / Apply to Repo"
            }
          >
            <span className="pill-label">🔥 flame</span>{" "}
            <NumberFlow value={data.status.current_streak} suffix="d" />
            {(data.status.streak_freezes ?? 0) > 0 && (
              <span className="freeze-chip">❄×{data.status.streak_freezes}</span>
            )}
          </span>
          {combo >= 2 && (
            <span
              className="pill combo-pill"
              title={isZh ? "連續答對加成" : "Active answer combo streak"}
            >
              ⚡ {combo}x
            </span>
          )}
          <button
            type="button"
            className="pill slop-shield-pill"
            onClick={() => {
              playClick();
              setShowSlopDrawer(true);
            }}
            title={isZh ? "開啟今日 Anti-Slop 攔截抽屜" : "Open today's Slop Shield quarantine drawer"}
          >
            <span className="pill-label">🛡️ shield</span>
            {isZh ? (
              <>
                攔截 <NumberFlow value={slopBlockedToday} /> 則標題黨
              </>
            ) : (
              <>
                Blocked <NumberFlow value={slopBlockedToday} /> hype items today
              </>
            )}
          </button>
          <span className={`pill xp ${xpPulsing ? "xp-pulse" : ""}`}>
            <span className="pill-label">xp</span> <NumberFlow value={data.status.total_xp} />
          </span>
          <span className="pill health">
            <span className="pill-label">ram</span>{" "}
            <NumberFlow value={Math.round(data.health.ram_usage_percent)} suffix="%" />
          </span>
          <button
            type="button"
            className="lang-toggle sound-toggle"
            onClick={toggleSound}
            aria-label={soundMuted ? "Unmute tactile sound effects" : "Mute tactile sound effects"}
            title={
              soundMuted
                ? isZh
                  ? "開啟互動音效"
                  : "Enable sound effects"
                : isZh
                  ? "靜音互動音效"
                  : "Mute sound effects"
            }
          >
            {soundMuted ? "🔇" : "🔊"}
          </button>
          <button
            type="button"
            className="lang-toggle"
            onClick={() => {
              playClick();
              setShowcaseMode((v) => !v);
            }}
            title={
              showcaseMode
                ? lang === "zh"
                  ? "切換成個人控制台（含求職漏斗與全部 Repo）"
                  : "Switch to Personal Cockpit"
                : lang === "zh"
                  ? "切換成 Recruiter 展示視角（隱藏私人漏斗與未完成 Repo）"
                  : "Switch to Recruiter Showcase"
            }
          >
            <span className={showcaseMode ? "lang-active" : ""}>
              {showcaseMode
                ? lang === "zh"
                  ? "🎯 展示模式"
                  : "🎯 Showcase"
                : lang === "zh"
                  ? "🛠️ 個人控制台"
                  : "🛠️ Cockpit"}
            </span>
          </button>
          <button
            type="button"
            className="lang-toggle"
            onClick={toggleLang}
            aria-label="Switch language between English and Traditional Chinese"
            title={lang === "zh" ? "Switch to English" : "切換成繁體中文"}
          >
            <span className={lang === "zh" ? "lang-active" : ""}>繁中</span>
            <span className="lang-sep">/</span>
            <span className={lang === "en" ? "lang-active" : ""}>EN</span>
          </button>
        </div>
      </header>

      <nav className="tabs" aria-label="Primary">
        <button
          className={tab === "projects" ? "active" : ""}
          onClick={() => {
            playClick();
            setTab("projects");
          }}
        >
          {t.tabProjects} <em>{snapshotReady ? data.projects.length : "…"}</em>
        </button>
        <button
          className={tab === "channels" ? "active" : ""}
          onClick={() => {
            playClick();
            setTab("channels");
          }}
        >
          {t.tabChannels}
        </button>
        <button
          className={tab === "quest" ? "active" : ""}
          onClick={() => {
            playClick();
            setTab("quest");
          }}
        >
          {t.tabQuest} <em>{data.status.today_stages_completed}/3</em>
        </button>
        <button
          className={tab === "wiki" ? "active" : ""}
          onClick={() => {
            playClick();
            setTab("wiki");
          }}
        >
          {t.tabWiki}
        </button>
        <button
          className={tab === "health" ? "active" : ""}
          onClick={() => {
            playClick();
            setTab("health");
          }}
        >
          {t.tabHealth}
        </button>
      </nav>

      <Toaster
        position="bottom-right"
        theme="dark"
        richColors
        toastOptions={{
          className: "lf-sonner-toast",
        }}
      />

      {showSlopDrawer && (
        <div
          className="slop-drawer-backdrop"
          role="dialog"
          aria-modal="true"
          aria-label="Slop Shield quarantine"
          onClick={() => setShowSlopDrawer(false)}
        >
          <aside className="slop-drawer" onClick={(e) => e.stopPropagation()}>
            <div className="card-head">
              <div>
                <h3>
                  {isZh
                    ? `🛡️ Slop Shield：今日攔截 ${slopBlockedToday} 則`
                    : `🛡️ Slop Shield: Blocked ${slopBlockedToday} hype items today`}
                </h3>
                <p className="muted">
                  {isZh
                    ? "以下為 crates/ai/src/slop.rs 精確拒絕理由（quarantine drawer）"
                    : "Exact rejection reasons from crates/ai/src/slop.rs"}
                </p>
              </div>
              <button type="button" className="btn-ghost" onClick={() => setShowSlopDrawer(false)}>
                ✕
              </button>
            </div>
            <div className="slop-log-box">
              {activeSlopLog.map((item) => (
                <div key={item.id} className="slop-row">
                  <div className="card-head">
                    <span className="slop-score-pill">Signal {item.signal_score}/100</span>
                    <span className="muted">{item.source_name}</span>
                  </div>
                  <strong className="slop-title">{item.title}</strong>
                  <ul className="slop-reason-list">
                    {item.reasons.map((reason) => (
                      <li key={reason}>
                        <code>{reason}</code>
                      </li>
                    ))}
                  </ul>
                </div>
              ))}
            </div>
          </aside>
        </div>
      )}

      <main className="content">
        {(tab === "quest" || tab === "channels" || tab === "wiki") && sprintConcept && (
          <article className="card sprint-card">
            <div className="card-head">
              <div className="badge-group">
                <span className="verdict-badge verdict-ready">
                  {isZh ? "⚡ 5 分鐘班休 Sprint" : "⚡ 5-Min Shift-Break Sprint"}
                </span>
                <SignalBadge
                  score={sprintConcept.signal_score}
                  tags={evidenceTagsFor(sprintConcept)}
                />
              </div>
              <span className="muted">
                {data.status.flame_lit_today
                  ? isZh
                    ? "🔥 今日火焰已點燃"
                    : "🔥 Flame lit today"
                  : isZh
                    ? "完成下方任一動作即可點燃火焰"
                    : "Any action below lights today's flame"}
              </span>
            </div>
            <h3>{sprintConcept.title}</h3>
            <p className="tldr">{sprintConcept.tldr}</p>
            {sprintQuiz && (
              <div className="sprint-recall">
                <strong>{isZh ? "1 題主動回想" : "1 recall question"}</strong>
                {!sprintRecallOpen ? (
                  <button
                    type="button"
                    className="btn-primary"
                    onClick={() => setSprintRecallOpen(true)}
                  >
                    {isZh ? "顯示題目（~2 分鐘）" : "Reveal question (~2 min)"}
                  </button>
                ) : (
                  <>
                    <p className="prompt">{sprintQuiz.prompt}</p>
                    <div className="options">
                      {sprintQuiz.options.map((opt, idx) => {
                        const chosen = answered[sprintQuiz.id];
                        const stateClass =
                          chosen === undefined
                            ? ""
                            : idx === sprintQuiz.correct_index
                              ? "correct"
                              : idx === chosen
                                ? "wrong"
                                : "";
                        return (
                          <button
                            key={idx}
                            type="button"
                            className={`opt-btn ${stateClass}`}
                            onClick={(e) => {
                              void handleAnswerQuiz(
                                sprintQuiz.id,
                                idx,
                                sprintQuiz.correct_index,
                                sprintQuiz.skill_domain,
                                sprintQuiz.xp_reward,
                                e.currentTarget,
                              );
                            }}
                          >
                            {String.fromCharCode(65 + idx)}. {opt}
                          </button>
                        );
                      })}
                    </div>
                  </>
                )}
              </div>
            )}
            <div className="sprint-repo-hook">
              <strong>{isZh ? "1 行 Repo Hook" : "1 concrete repo hook"}</strong>
              <p className="muted">{repoHookFor(sprintConcept)}</p>
              <button
                type="button"
                className="btn-primary"
                disabled={!!appliedRepos[sprintConcept.id]}
                onClick={(e) => handleApplyToRepo(sprintConcept.id, sprintConcept.slug, e.currentTarget)}
              >
                {appliedRepos[sprintConcept.id]
                  ? isZh
                    ? `已套用 · +${BUILDER_APPLY_XP} XP`
                    : `Applied · +${BUILDER_APPLY_XP} XP`
                  : isZh
                    ? `Applied in code → +${BUILDER_APPLY_XP} Builder XP`
                    : `Applied in code → +${BUILDER_APPLY_XP} Builder XP`}
              </button>
            </div>
          </article>
        )}

        {tab === "channels" && (
          <ChannelWorlds
            lang={lang}
            concepts={data.concepts}
            quizzes={data.quizzes}
            slopLog={activeSlopLog}
            onStageCleared={(xp, stageTitle) => {
              setData((prev) => ({
                ...prev,
                status: {
                  ...prev.status,
                  total_xp: prev.status.total_xp + xp,
                  today_stages_completed: Math.min(3, prev.status.today_stages_completed + 1),
                },
              }));
              lightFlameLocal();
              playFlameIgnite();
              burstMilestone();
              pulseXp();
              spawnFloatingXp(`🏆 +${xp} XP`, null, "combo");
              flash(t.toastStageCleared(stageTitle, xp), "success");
              if (isTauriRuntime()) {
                void invoke("complete_quiz", {
                  skillDomain: "ai_workflow",
                  xp,
                  incrementStage: true,
                }).catch(() => {});
              }
            }}
          />
        )}

        {tab === "projects" && (
          <section className="stack">
            {showcaseMode ? (
              <div className="card recruiter-hero-card">
                <div className="card-head">
                  <div className="badge-group">
                    <span className="verdict-badge verdict-ready">
                      {lang === "zh" ? "🎯 工程作品展示" : "🎯 Engineering Portfolio Showcase"}
                    </span>
                    <span className="diff-badge">
                      {lang === "zh"
                        ? "Brisbane, AU · 澳洲全職工簽 (485) · Open to Remote"
                        : "Brisbane, AU · Full Australian Work Rights · Open to Remote"}
                    </span>
                  </div>
                  <div className="hint-actions">
                    <a
                      className="btn-ghost link-btn"
                      href="https://github.com/Sheng-wei-Tsai"
                      target="_blank"
                      rel="noreferrer"
                    >
                      GitHub
                    </a>
                    <a
                      className="btn-ghost link-btn"
                      href="https://www.linkedin.com/in/sheng-wei-tsai/"
                      target="_blank"
                      rel="noreferrer"
                    >
                      LinkedIn
                    </a>
                  </div>
                </div>
                <h2 className="recruiter-hero-title">
                  {lang === "zh"
                    ? "Henry (Sheng-Wei) Tsai — Full-Stack & AI Systems Engineer"
                    : "Henry (Sheng-Wei) Tsai — Full-Stack & AI Systems Engineer"}
                </h2>
                <p className="tldr">
                  {lang === "zh"
                    ? "專注打造可驗證、可上線的工程產品（Rust、TypeScript/React、Next.js、PostgreSQL/Supabase、MCP 與 AI 評估管線）。每個專案皆附 45 秒實機 Demo 與「問題與解法」工程紀錄。"
                    : "Building verified, production-shipped software across Rust, TypeScript/React, Next.js, PostgreSQL/Supabase, MCP, and AI evaluation pipelines. Every showcase repo includes a 45-second walkthrough demo and an Engineering Case Study documenting real challenges solved."}
                </p>
                <div className="score-strip">
                  <div className="score-tile">
                    <span>{lang === "zh" ? "核心技術棧" : "Core Stack"}</span>
                    <strong>Rust · TS · SQL</strong>
                  </div>
                  <div className="score-tile">
                    <span>{lang === "zh" ? "自動化測試實證" : "Automated Tests"}</span>
                    <strong>1,100+ PASS</strong>
                  </div>
                  <div className="score-tile">
                    <span>{lang === "zh" ? "AI 工程實作" : "AI Systems"}</span>
                    <strong>MCP · Evals · Guard</strong>
                  </div>
                  <div className="score-tile">
                    <span>{lang === "zh" ? "工作模式" : "Availability"}</span>
                    <strong>Brisbane / AU Remote</strong>
                  </div>
                </div>
              </div>
            ) : (
              data.job_hunt && (
                <div className="card job-hunt-card">
                  <div className="card-head">
                    <span className="verdict-badge verdict-ready">{t.jobHuntBadge}</span>
                    <span className="muted">{t.alignedPostings(data.job_hunt.market_postings)}</span>
                  </div>
                  <div className="score-strip">
                    <div className="score-tile">
                      <span>{t.resumeLabel}</span>
                      <strong>{data.job_hunt.resume_score ?? "-"} / 100</strong>
                    </div>
                    <div className="score-tile">
                      <span>{t.linkedinLabel}</span>
                      <strong>{data.job_hunt.linkedin_score ?? "-"} / 100</strong>
                    </div>
                    <div className="score-tile">
                      <span>{t.githubLabel}</span>
                      <strong>{data.job_hunt.github_score ?? "-"} / 100</strong>
                    </div>
                    <div className="score-tile">
                      <span>{t.weeklyAppsLabel}</span>
                      <strong>
                        {data.job_hunt.applied_this_week} / {data.job_hunt.weekly_target}
                      </strong>
                    </div>
                    <div className="score-tile">
                      <span>{t.interviewsFollowupsLabel}</span>
                      <strong>
                        {data.job_hunt.interviews} / {data.job_hunt.followups_due}
                      </strong>
                    </div>
                  </div>
                  <div className="bar bar-lg">
                    <div
                      className="fill fill-ready"
                      style={{
                        width: `${Math.min(
                          100,
                          Math.round(
                            (data.job_hunt.applied_this_week / Math.max(1, data.job_hunt.weekly_target)) * 100,
                          ),
                        )}%`,
                      }}
                    />
                  </div>
                  <div className="next-step-box">
                    <strong>{t.todayJobAction}</strong> {localizeJobAction(data.job_hunt, lang)}
                  </div>
                </div>
              )
            )}

            {!showcaseMode && (
              <div className="section-note">
                <strong>{t.projectsNoteStrong}</strong>
                {t.projectsNoteBody}
              </div>
            )}

            {!snapshotReady ? (
              <div className="card empty">
                {lang === "zh" ? "載入作品展示中…" : "Loading showcase…"}
              </div>
            ) : data.projects.length === 0 ? (
              <div className="card empty">{t.noProjectsSnapshot}</div>
            ) : (
              (showcaseMode
                ? data.projects.filter((p) => p.showcase !== false && (p.showcase === true || p.completeness_pct >= 70))
                : data.projects
              ).map((p) => {
                const isOpen = expandedProject === p.id;
                const verdictClass = p.ready_to_deploy ? "verdict-ready" : "verdict-wip";
                return (
                  <article key={p.id} className="card project-card">
                    <div className="card-head">
                      <div className="badge-group">
                        <span className={`verdict-badge ${verdictClass}`}>{p.ship_verdict}</span>
                        <span className="diff-badge">{p.role_focus}</span>
                      </div>
                      <strong className="pct-label">{p.completeness_pct}%</strong>
                    </div>

                    <h3>{p.name}</h3>
                    <p className="tldr">{p.core_pain_solved}</p>

                    <div className="bar bar-lg">
                      <div
                        className={`fill ${p.ready_to_deploy ? "fill-ready" : ""}`}
                        style={{ width: `${p.completeness_pct}%` }}
                      />
                    </div>

                    {!showcaseMode && (
                      <>
                        <div className="next-step-box">
                          <strong>{t.nextStepLabel}</strong> {localizeProjectStep(p, lang)}
                        </div>

                        <div className="project-meta">
                          {p.git_branch && (
                            <span>
                              {t.branchLabel}: <code>{p.git_branch}</code> · {t.uncommittedLabel}:{" "}
                              {p.uncommitted_files}
                              {p.days_since_last_commit !== null
                                ? ` · ${t.lastCommitDays(p.days_since_last_commit)}`
                                : ""}
                            </span>
                          )}
                        </div>
                      </>
                    )}

                    <div className="card-footer">
                      <div className="inline-tags">
                        {p.target_stack.map((st) => (
                          <span key={st} className="mini-tag static-tag">
                            {st}
                          </span>
                        ))}
                      </div>
                      <div className="hint-actions">
                        {p.demo_url && (
                          <button
                            type="button"
                            className="btn-demo"
                            onClick={() =>
                              setActiveDemo({
                                name: p.name,
                                url: p.demo_url!,
                                repoUrl: p.repo_url,
                                caseStudyUrl: p.case_study_url ?? null,
                              })
                            }
                          >
                            {lang === "zh" ? "▶ 觀看 45s 實機 Demo" : "▶ Watch 45s Demo"}
                          </button>
                        )}
                        {p.case_study_url && (
                          <a
                            className="btn-ghost link-btn"
                            href={p.case_study_url}
                            target="_blank"
                            rel="noreferrer"
                          >
                            {lang === "zh" ? "📖 問題與解法文件" : "📖 Case Study"}
                          </a>
                        )}
                        {p.live_url && (
                          <a className="btn-primary link-btn" href={p.live_url} target="_blank" rel="noreferrer">
                            {t.openLiveDemo}
                          </a>
                        )}
                        {p.repo_url && (
                          <a className="btn-ghost link-btn" href={p.repo_url} target="_blank" rel="noreferrer">
                            GitHub
                          </a>
                        )}
                        <button className="btn-ghost" onClick={() => setExpandedProject(isOpen ? null : p.id)}>
                          {isOpen ? t.collapseChecks : t.expandChecks}
                        </button>
                      </div>
                    </div>

                    {isOpen && (
                      <div className="checks-list">
                        {p.checks.map((ch) => (
                          <div key={ch.key} className="check-row">
                            <span>
                              {ch.passed ? "✅" : "⬜"} <strong>{ch.label}</strong> ({ch.weight}%)
                            </span>
                            <small className="muted">{ch.detail}</small>
                          </div>
                        ))}
                      </div>
                    )}
                  </article>
                );
              })
            )}
          </section>
        )}

        {tab === "quest" && (
          <section className="stack">
            <div className="quest-banner">
              <h2>{t.questTitle}</h2>
              <div className="stage-grid">
                <div className={`stage ${data.status.today_stages_completed >= 1 ? "done" : ""}`}>
                  <span>Stage 1 · Scout</span>
                  <strong>{t.stage1Desc}</strong>
                  <small>+20 XP</small>
                </div>
                <div className={`stage ${data.status.today_stages_completed >= 2 ? "done" : ""}`}>
                  <span>Stage 2 · Boss Quiz</span>
                  <strong>{t.stage2Desc}</strong>
                  <small>+50 XP + Combo</small>
                </div>
                <div className={`stage ${data.status.today_stages_completed >= 3 ? "done" : ""}`}>
                  <span>Stage 3 · Recall / Ship</span>
                  <strong>{t.stage3Desc}</strong>
                  <small>+100 XP</small>
                </div>
              </div>
            </div>

            {activeQuizzes.map((q) => {
              const chosen = answered[q.id];
              return (
                <article key={q.id} className="card quiz-card">
                  <div className="card-head">
                    <span className="badge">{q.skill_domain}</span>
                    <span className="xp-tag">+{q.xp_reward} XP</span>
                  </div>
                  <h3>{q.concept_title}</h3>
                  <p className="prompt">{q.prompt}</p>
                  <div className="options">
                    {q.options.map((opt, idx) => {
                      const stateClass =
                        chosen === undefined
                          ? ""
                          : idx === q.correct_index
                            ? "correct"
                            : idx === chosen
                              ? "wrong"
                              : "";
                      return (
                        <button
                          key={idx}
                          className={`opt-btn ${stateClass}`}
                          onClick={(e) =>
                            void handleAnswerQuiz(
                              q.id,
                              idx,
                              q.correct_index,
                              q.skill_domain,
                              q.xp_reward,
                              e.currentTarget,
                            )
                          }
                        >
                          {String.fromCharCode(65 + idx)}. {opt}
                        </button>
                      );
                    })}
                  </div>
                  {chosen !== undefined && (
                    <div className="explanation">
                      <strong>{t.explanationLabel}</strong> {q.explanation}
                    </div>
                  )}
                </article>
              );
            })}

            <h3 className="subhead">{t.fsrsHeading}</h3>
            {activeReviews.map((r) => {
              const revealed = !!showAnswerMap[r.concept_slug];
              return (
                <article key={r.concept_slug} className="card">
                  <div className="card-head">
                    <span className="badge">{r.skill_domain}</span>
                    <span className="muted">
                      {t.scheduledLabel}: {r.due_at.slice(0, 10)} · {t.repsLabel(r.reps)}
                    </span>
                  </div>
                  <h3>{r.title}</h3>
                  <MermaidDiagram chart={r.mermaid_diagram} />
                  {!revealed ? (
                    <button
                      className="btn-primary"
                      onClick={() => setShowAnswerMap((m) => ({ ...m, [r.concept_slug]: true }))}
                    >
                      {t.revealRecall}
                    </button>
                  ) : (
                    <>
                      <p className="tldr">{r.tldr}</p>
                      <div className="rating-row">
                        <button
                          className="rate again"
                          onClick={(e) => void handleReview(r.concept_slug, "again", e.currentTarget)}
                        >
                          {t.rateAgain}
                        </button>
                        <button
                          className="rate hard"
                          onClick={(e) => void handleReview(r.concept_slug, "hard", e.currentTarget)}
                        >
                          {t.rateHard}
                        </button>
                        <button
                          className="rate good"
                          onClick={(e) => {
                            void handleReview(r.concept_slug, "good", e.currentTarget);
                          }}
                        >
                          {t.rateGood}
                        </button>
                        <button
                          className="rate easy"
                          onClick={(e) => {
                            void handleReview(r.concept_slug, "easy", e.currentTarget);
                          }}
                        >
                          {t.rateEasy}
                        </button>
                      </div>
                    </>
                  )}
                </article>
              );
            })}
          </section>
        )}

        {tab === "wiki" && (
          <section className="stack">
            {data.courses.length > 0 && (
              <>
                <h3 className="subhead">{t.coursesHeading}</h3>
                <div className="course-grid">
                  {data.courses.map((c) => {
                    const nudge = localizeCourseNudge(c, lang);
                    return (
                      <div key={c.id} className="skill-card">
                        <div className="skill-top">
                          <strong>{c.platform}</strong>
                          <span className="badge">{c.progress_pct}%</span>
                        </div>
                        <small className="muted">{c.title}</small>
                        <div className="bar">
                          <div className="fill" style={{ width: `${c.progress_pct}%` }} />
                        </div>
                        <div className="course-foot">
                          <small>
                            {t.lessonsCount(c.completed_lessons, c.total_lessons)}
                            {c.last_lesson ? ` · ${c.last_lesson}` : ""}
                          </small>
                          <a className="resume-link" href={c.resume_url} target="_blank" rel="noreferrer">
                            {t.resumeCourse}
                          </a>
                        </div>
                        {nudge && <small className="nudge-text">⏱ {nudge}</small>}
                      </div>
                    );
                  })}
                </div>
              </>
            )}

            <h3 className="subhead">{t.skillWikiHeading}</h3>
            <div className="skill-grid">
              {data.skill_tree.map((s) => (
                <div key={s.domain} className="skill-card">
                  <div className="skill-top">
                    <strong>{s.label}</strong>
                    <span className="badge">Lv.{s.level}</span>
                  </div>
                  <div className="bar">
                    <div className="fill" style={{ width: `${s.progress_pct}%` }} />
                  </div>
                  <small>
                    {s.xp} XP · {t.cardsCount(s.concepts_count)}
                  </small>
                </div>
              ))}
            </div>

            <input
              className="search-input"
              placeholder={t.searchPlaceholder}
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
            />

            <div className="tag-bar">
              <button className={`tag-chip ${activeTag === null ? "active" : ""}`} onClick={() => setActiveTag(null)}>
                {t.allTags}
              </button>
              {allTags.map((tag) => (
                <button
                  key={tag}
                  className={`tag-chip ${activeTag === tag ? "active" : ""}`}
                  onClick={() => setActiveTag(activeTag === tag ? null : tag)}
                >
                  #{tag}
                </button>
              ))}
            </div>

            {filteredConcepts.map((c) => (
              <article key={c.id} className="card">
                <div className="card-head">
                  <div className="badge-group">
                    <span className="badge">{c.skill_domain}</span>
                    <SignalBadge score={c.signal_score} tags={evidenceTagsFor(c)} />
                    <span className="diff-badge">{c.difficulty}</span>
                  </div>
                  <span className="muted">{c.source_name}</span>
                </div>
                <h3>{c.title}</h3>
                <p className="tldr">{c.tldr}</p>
                <p className="muted">{c.mental_model}</p>
                <MermaidDiagram chart={c.mermaid_diagram} />

                {c.real_world_cases.length > 0 && (
                  <div className="cases-block">
                    <h4>{t.casesHeading}</h4>
                    {c.real_world_cases.map((rc, i) => (
                      <div key={i} className="case-item">
                        <strong>{rc.company_or_system}</strong>
                        <p>
                          <span className="case-label">{t.problemLabel}</span>
                          {rc.problem}
                        </p>
                        <p>
                          <span className="case-label">{t.solutionLabel}</span>
                          {rc.how_concept_solves_it}
                        </p>
                        <p className="pitch">
                          <strong>Interview Pitch:</strong> &ldquo;{rc.interview_pitch}&rdquo;
                        </p>
                      </div>
                    ))}
                  </div>
                )}

                <div className="repo-apply-row">
                  <p className="muted">{repoHookFor(c)}</p>
                  <button
                    type="button"
                    className="btn-primary"
                    disabled={!!appliedRepos[c.id]}
                    onClick={(e) => handleApplyToRepo(c.id, c.slug, e.currentTarget)}
                  >
                    {appliedRepos[c.id]
                      ? `+${BUILDER_APPLY_XP} XP ✓`
                      : `Applied in code → +${BUILDER_APPLY_XP} Builder XP`}
                  </button>
                </div>

                <div className="card-footer">
                  <div className="inline-tags">
                    {c.tags.map((tag) => (
                      <button key={tag} className="mini-tag" onClick={() => setActiveTag(tag)}>
                        #{tag}
                      </button>
                    ))}
                  </div>
                  <button className="btn-ghost" onClick={() => void handleGenerateShort(c.slug)}>
                    {t.shortVideoBtn}
                  </button>
                </div>
              </article>
            ))}
          </section>
        )}

        {tab === "health" && (
          <section className="stack">
            <div className="metric-grid">
              <div className="metric-card">
                <span>{t.cpuLabel}</span>
                <strong>{data.health.cpu_usage_percent.toFixed(1)}%</strong>
                <small>{t.cpuLimit}</small>
              </div>
              <div className="metric-card">
                <span>{t.ramLabel}</span>
                <strong>
                  {data.health.ram_used_gb.toFixed(1)} / {data.health.ram_total_gb.toFixed(0)} GB
                </strong>
                <small>
                  {data.health.ram_usage_percent.toFixed(1)}% · Pressure: {data.health.memory_pressure}
                </small>
              </div>
              <div className="metric-card">
                <span>{t.ollamaLabel}</span>
                <strong>{data.health.ollama_rss_mb.toFixed(0)} MB</strong>
                <small>{data.health.ollama_running ? t.ollamaRunning : t.ollamaIdle}</small>
              </div>
              <div className="metric-card">
                <span>{t.overloadLabel}</span>
                <strong>{data.telemetry.overloaded_events}</strong>
                <small>
                  Gemini {data.telemetry.cloud_runs} · Ollama {data.telemetry.local_runs}
                </small>
              </div>
            </div>

            <div className="card">
              <h3>{t.guardHeading}</h3>
              <p className="muted">
                {t.publicGate}
                {data.guard_public}
              </p>
              <p className="muted">
                {t.privateGate}
                {data.guard_private}
              </p>
            </div>

            <div className="card">
              <h3>{t.radarHeading}</h3>
              {activeHints.length === 0 ? (
                <p className="muted">{t.radarEmpty}</p>
              ) : (
                activeHints.map((h) => (
                  <div key={h.id} className="hint-row">
                    <div>
                      <strong>
                        💡 [{h.project_name}] {h.concept_title}
                      </strong>
                      <p className="muted">
                        {t.fileLabel}
                        <code>{h.file_context}</code> — {h.concept_tldr}
                      </p>
                    </div>
                    <div className="hint-actions">
                      {h.user_feedback ? (
                        <span className="badge">{h.user_feedback}</span>
                      ) : (
                        <>
                          <button className="btn-primary" onClick={() => void handleRateHint(h.id, "helpful")}>
                            {t.helpfulBtn}
                          </button>
                          <button className="btn-ghost" onClick={() => void handleRateHint(h.id, "dismissed")}>
                            {t.dismissBtn}
                          </button>
                        </>
                      )}
                    </div>
                  </div>
                ))
              )}
            </div>
          </section>
        )}
      </main>

      {activeDemo && (
        <div
          className="demo-modal-backdrop"
          role="dialog"
          aria-modal="true"
          onClick={() => setActiveDemo(null)}
        >
          <div className="demo-modal" onClick={(e) => e.stopPropagation()}>
            <div className="card-head">
              <h3>
                🎬 {activeDemo.name} —{" "}
                {lang === "zh" ? "Computer-in-Use 實機演示" : "Computer-in-Use Walkthrough"}
              </h3>
              <button
                type="button"
                className="btn-ghost"
                onClick={() => setActiveDemo(null)}
              >
                ✕
              </button>
            </div>
            <video
              className="demo-video"
              src={activeDemo.url}
              controls
              autoPlay
              playsInline
              muted
            />
            <div className="card-footer" style={{ marginTop: 10 }}>
              <span className="muted">
                {lang === "zh"
                  ? "此 Demo 檔案存放於專案專屬 GitHub Repo 內，展現真實互動與系統驗證。"
                  : "Recorded directly from the live app and versioned inside this project's own GitHub repository."}
              </span>
              <div className="hint-actions">
                {activeDemo.caseStudyUrl && (
                  <a
                    className="btn-primary link-btn"
                    href={activeDemo.caseStudyUrl}
                    target="_blank"
                    rel="noreferrer"
                  >
                    {lang === "zh" ? "📖 閱讀問題與解法紀錄" : "📖 Read Engineering Case Study"}
                  </a>
                )}
                {activeDemo.repoUrl && (
                  <a
                    className="btn-ghost link-btn"
                    href={activeDemo.repoUrl}
                    target="_blank"
                    rel="noreferrer"
                  >
                    GitHub
                  </a>
                )}
              </div>
            </div>
          </div>
        </div>
      )}

      <nav className="mobile-nav" aria-label="Mobile Navigation">
        <button className={tab === "projects" ? "active" : ""} onClick={() => setTab("projects")}>
          {t.mobProjects}
        </button>
        <button className={tab === "channels" ? "active" : ""} onClick={() => setTab("channels")}>
          {t.mobChannels}
        </button>
        <button className={tab === "quest" ? "active" : ""} onClick={() => setTab("quest")}>
          {t.mobQuest}
        </button>
        <button className={tab === "wiki" ? "active" : ""} onClick={() => setTab("wiki")}>
          {t.mobWiki}
        </button>
        <button className={tab === "health" ? "active" : ""} onClick={() => setTab("health")}>
          {t.mobHealth}
        </button>
      </nav>
    </div>
  );
}
