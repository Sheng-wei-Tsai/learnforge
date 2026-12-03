import { useCallback, useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { MermaidDiagram } from "./components/MermaidDiagram";
import type { DashboardPayload } from "./types";

type TabKey = "projects" | "quest" | "wiki" | "health";

const DEMO_FALLBACK: DashboardPayload = {
  status: {
    total_concepts: 3,
    total_quizzes: 2,
    due_now: 1,
    due_within_7_days: 2,
    total_xp: 410,
    current_streak: 6,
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
  concepts: [
    {
      id: "demo-1",
      slug: "transactional-outbox-pattern",
      title: "Transactional Outbox Pattern",
      skill_domain: "system_design",
      category: "system_design",
      difficulty: "intermediate",
      signal_score: 93,
      tldr: "將領域資料寫入與事件紀錄放進同一個 ACID 交易，徹底消除資料庫與 Message Broker 之間的雙寫不一致問題。",
      mental_model: "先寫本地 Outbox 表，再由背景 Relay 非同步派送，保證 At-Least-Once 並搭配 Idempotency Key。",
      mermaid_diagram:
        "flowchart LR\n  App[\"Payment Service\"] --> DB[(\"Postgres: Orders + Outbox\")]\n  Relay[\"Outbox Relay\"] --> Broker[\"Kafka / Webhook Queue\"]\n  Broker --> Consumer[\"Idempotent Worker\"]",
      real_world_cases: [
        {
          company_or_system: "Stripe / Payment & Order Webhooks",
          problem: "付款狀態已寫入 PostgreSQL，但在呼叫外部 webhook 或 Kafka 前服務崩潰，導致下游系統漏單或帳務不同步。",
          how_concept_solves_it: "在同一個 DB transaction 裡寫入付款紀錄與 outbox_events，背景 worker 持續輪詢確保事件必達。",
          interview_pitch:
            "Whenever a service must update Postgres and emit an event reliably, I use the Transactional Outbox pattern with idempotent consumers to eliminate the dual-write race.",
        },
      ],
      wiki_path: "topics/transactional-outbox-pattern.md",
      source_name: "IBM Technology",
      source_url: "https://www.youtube.com/@IBMTechnology",
      clip_path: null,
      tags: ["system-design", "distributed", "outbox", "postgres", "webhooks"],
      learned_at: "2026-12-03",
    },
    {
      id: "demo-2",
      slug: "radix-trie-prefix-tree",
      title: "Radix Trie（壓縮前綴樹）",
      skill_domain: "dsa_algorithms",
      category: "dsa_algorithms",
      difficulty: "intermediate",
      signal_score: 95,
      tldr: "把共用的字元前綴壓縮成邊（Edge），讓查詢時間只跟輸入長度 O(L) 有關，跟總資料量大小無關。",
      mental_model: "Hash Map 無法高效做前綴搜尋，而標準 Trie 浪費記憶體；Radix Trie 合併單分支節點，兼顧 O(L) 速度與低記憶體。",
      mermaid_diagram:
        "flowchart TD\n  Root[\"/\"] --> Api[\"api/v1/\"]\n  Api --> Users[\"users/:id\"]\n  Api --> Jobs[\"jobs/search\"]\n  Root --> Health[\"health\"]",
      real_world_cases: [
        {
          company_or_system: "Cloudflare Edge / Go & Rust HTTP Routers (axum / chi)",
          problem: "大型 API Gateway 有數千條動態路由，若線性比對正則表達式，每個請求延遲會隨路由數飆升。",
          how_concept_solves_it: "底層把所有路徑編成 Radix Trie，請求進來只走 O(URL length) 步就能鎖定 handler，幾乎零記憶體配置。",
          interview_pitch:
            "A Radix Trie isn't just a LeetCode exercise — it's the core data structure behind high-throughput HTTP routers, IP longest-prefix matching, and search autocomplete.",
        },
      ],
      wiki_path: "topics/radix-trie-prefix-tree.md",
      source_name: "NeetCode / Systems Internals",
      source_url: "https://www.youtube.com/@NeetCodeIO",
      clip_path: null,
      tags: ["dsa", "trie", "routing", "autocomplete", "algorithms"],
      learned_at: "2026-12-03",
    },
    {
      id: "demo-3",
      slug: "piv-loop-deterministic-evals",
      title: "PIV Loop + Deterministic AI Eval Gates",
      skill_domain: "ai_workflow",
      category: "ai_workflow",
      difficulty: "deep_dive",
      signal_score: 91,
      tldr: "把 AI 開發拆成 Plan → Implement → Validate 閉環，將結構驗證與語意評測分離，防止 Prompt 改動造成回歸。",
      mental_model: "不要靠感覺測試 LLM；用可重現的黃金測試集在 CI 自動卡關，才敢升級模型或改 Prompt。",
      mermaid_diagram:
        "flowchart LR\n  Plan[\"Spec / PRD\"] --> Impl[\"Agent Synthesis\"]\n  Impl --> Gate1[\"Deterministic Schema Check\"]\n  Gate1 --> Gate2[\"Golden Eval Precision\"]",
      real_world_cases: [
        {
          company_or_system: "Production AI Engineering Teams (Cursor / Pydantic / Devfolio)",
          problem: "改了一行 System Prompt 看似變聰明，結果把 15% 邊緣案例 JSON 格式搞壞，直到上線才爆掉。",
          how_concept_solves_it: "在 CI 每次跑固定輸入集的確定性評測，讓 AI 系統跟傳統後端一樣有回歸測試防護。",
          interview_pitch:
            "I treat prompts like production code: structural schema assertions run deterministically on every PR, separated from semantic evals against golden test cases.",
        },
      ],
      wiki_path: "topics/piv-loop-deterministic-evals.md",
      source_name: "AI Engineer / Matt Pocock",
      source_url: "https://www.youtube.com/@aiDotEngineer",
      clip_path: null,
      tags: ["ai-workflow", "evals", "mcp", "testing", "agents"],
      learned_at: "2026-12-03",
    },
  ],
  quizzes: [
    {
      id: "q-1",
      concept_slug: "transactional-outbox-pattern",
      concept_title: "Transactional Outbox Pattern",
      skill_domain: "system_design",
      question_type: "scenario",
      prompt: "如果在寫入 PostgreSQL 之後直接呼叫 webhook 發送事件，什麼情況會造成資料不一致？",
      options: [
        "DB commit 成功但服務在送出 webhook 前崩潰或逾時，事件永久遺失",
        "PostgreSQL 不支援非同步 JSON 欄位",
        "Webhook 只能使用 GraphQL 呼叫",
      ],
      correct_index: 0,
      explanation: "雙寫（Dual Write）無法跨系統原子化，Outbox Pattern 把事件寫進同一個 ACID 交易即可避免遺失。",
      xp_reward: 50,
    },
    {
      id: "q-2",
      concept_slug: "radix-trie-prefix-tree",
      concept_title: "Radix Trie（壓縮前綴樹）",
      skill_domain: "dsa_algorithms",
      question_type: "scenario",
      prompt: "為什麼 Cloudflare / Axum HTTP Router 底層會選用 Radix Trie，而不是單純用 HashMap 存所有路由？",
      options: [
        "Radix Trie 可以用 O(路徑長度) 高效比對前綴與動態參數（如 /users/:id），HashMap 只能精確比對完整字串",
        "HashMap 在 Rust 裡不能存字串",
        "Radix Trie 的空間複雜度永遠是 O(1)",
      ],
      correct_index: 0,
      explanation: "HashMap 無法做前綴樹狀匹配與路徑參數萃取，Radix Trie 透過合併共用前綴在速度與記憶體間達到最佳平衡。",
      xp_reward: 50,
    },
  ],
  reviews: [
    {
      concept_slug: "radix-trie-prefix-tree",
      title: "Radix Trie（壓縮前綴樹）",
      skill_domain: "dsa_algorithms",
      tldr: "合併共用字元前綴，讓 HTTP 路由與搜尋自動補全以 O(L) 時間完成。",
      mermaid_diagram: "flowchart TD\n  Root[\"/\"] --> Api[\"api/v1/\"] --> Users[\"users/:id\"]",
      due_at: "2026-12-06",
      reps: 1,
      wiki_path: "topics/radix-trie-prefix-tree.md",
    },
  ],
  hints: [
    {
      id: "h-1",
      project_name: "gradland",
      file_context: "gradland/src/webhook_queue.ts",
      concept_slug: "transactional-outbox-pattern",
      concept_title: "Transactional Outbox Pattern",
      concept_tldr: "單一 ACID 交易同時寫入領域表與 Outbox 事件表，避免雙寫遺失。",
      wiki_path: "topics/transactional-outbox-pattern.md",
      similarity_score: 0.89,
      user_feedback: null,
      shown_at: "2026-12-03T10:00:00Z",
    },
  ],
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

export function App() {
  const [tab, setTab] = useState<TabKey>("projects");
  const [data, setData] = useState<DashboardPayload>(DEMO_FALLBACK);
  const [toast, setToast] = useState<string | null>(null);
  const [answered, setAnswered] = useState<Record<string, number>>({});
  const [combo, setCombo] = useState(0);
  const [searchQuery, setSearchQuery] = useState("");
  const [activeTag, setActiveTag] = useState<string | null>(null);
  const [showAnswerMap, setShowAnswerMap] = useState<Record<string, boolean>>({});
  const [expandedProject, setExpandedProject] = useState<string | null>(null);

  const flash = (msg: string) => {
    setToast(msg);
    setTimeout(() => setToast(null), 3400);
  };

  const refresh = useCallback(async () => {
    if (isTauriRuntime()) {
      try {
        const payload = await invoke<DashboardPayload>("get_dashboard_state");
        setData({
          ...payload,
          concepts: payload.concepts.length > 0 ? payload.concepts : DEMO_FALLBACK.concepts,
          quizzes: payload.quizzes.length > 0 ? payload.quizzes : DEMO_FALLBACK.quizzes,
          reviews: payload.reviews.length > 0 ? payload.reviews : DEMO_FALLBACK.reviews,
        });
      } catch (err) {
        flash(`讀取本地資料庫失敗：${String(err)}`);
      }
      return;
    }

    // In Vercel / iPhone PWA mode, load exported live snapshot if present.
    try {
      const resp = await fetch("/snapshot.json");
      if (resp.ok) {
        const snap = (await resp.json()) as Partial<DashboardPayload>;
        setData((prev) => ({
          ...prev,
          ...snap,
          concepts: snap.concepts && snap.concepts.length > 0 ? snap.concepts : prev.concepts,
          quizzes: snap.quizzes && snap.quizzes.length > 0 ? snap.quizzes : prev.quizzes,
          reviews: snap.reviews && snap.reviews.length > 0 ? snap.reviews : prev.reviews,
          projects: snap.projects ?? prev.projects,
          courses: snap.courses ?? prev.courses,
          job_hunt: snap.job_hunt ?? prev.job_hunt,
        }));
      }
    } catch {
      // Keep built-in interactive demo fallback silently.
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const allTags = useMemo(() => {
    const set = new Set<string>();
    for (const c of data.concepts) {
      set.add(c.skill_domain);
      for (const t of c.tags) set.add(t);
    }
    return Array.from(set).sort();
  }, [data.concepts]);

  const filteredConcepts = useMemo(() => {
    return data.concepts.filter((c) => {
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
  }, [data.concepts, activeTag, searchQuery]);

  const handleAnswerQuiz = async (
    quizId: string,
    optionIdx: number,
    correctIdx: number,
    skillDomain: string,
    baseXp: number,
  ) => {
    if (answered[quizId] !== undefined) return;
    setAnswered((prev) => ({ ...prev, [quizId]: optionIdx }));
    if (optionIdx === correctIdx) {
      const nextCombo = combo + 1;
      setCombo(nextCombo);
      const earned = baseXp + Math.min(nextCombo, 5) * 10;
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
      flash(`🔥 答對了！Combo x${nextCombo} (+${earned} XP)`);
    } else {
      setCombo(0);
      flash("看一眼解析與業界案例，3 天後 FSRS 會再幫你強化記憶！");
    }
  };

  const handleReview = async (slug: string, rating: "again" | "hard" | "good" | "easy") => {
    if (isTauriRuntime()) {
      const nextDate = await invoke<string>("submit_review", { slug, rating });
      await refresh();
      flash(`已記錄 FSRS 複習（${rating}），下次複習：${nextDate}`);
    } else {
      flash(`已記錄 FSRS 評分 (${rating})，卡片將依 3/7/21 天節奏排程`);
    }
  };

  const handleRateHint = async (hintId: string, feedback: "helpful" | "dismissed") => {
    if (isTauriRuntime()) {
      await invoke("rate_hint", { hintId, feedback });
      await refresh();
    } else {
      setData((prev) => ({
        ...prev,
        hints: prev.hints.map((h) => (h.id === hintId ? { ...h, user_feedback: feedback } : h)),
        status:
          feedback === "helpful"
            ? { ...prev.status, total_xp: prev.status.total_xp + 30 }
            : prev.status,
      }));
    }
    flash(feedback === "helpful" ? "💡 專案實戰應用 +30 XP" : "已忽略此提示");
  };

  const handleGenerateShort = async (slug: string) => {
    if (!isTauriRuntime()) {
      flash("在 Mac 本機模式可呼叫系統語音 `say` + `ffmpeg` 產出 60s 離線複習短片");
      return;
    }
    try {
      flash("正在用 macOS 語音與 ffmpeg 合成 60 秒複習短片...");
      const path = await invoke<string>("generate_short", { slug });
      flash(`🎬 短片已生成：${path}`);
    } catch (err) {
      flash(`短片生成失敗：${String(err)}`);
    }
  };

  return (
    <div className="shell">
      <header className="topbar">
        <div className="brand">
          <div className="logo">LF</div>
          <div>
            <h1>LearnForge</h1>
            <p className="subtitle">Ship Projects · Track Courses · Anti-Slop Tech Wiki</p>
          </div>
        </div>
        <div className="hud-pills">
          <span className="pill streak">🔥 {data.status.current_streak}d</span>
          <span className="pill xp">⚡ {data.status.total_xp} XP</span>
          <span className="pill health">RAM {data.health.ram_usage_percent.toFixed(0)}%</span>
        </div>
      </header>

      <nav className="tabs">
        <button className={tab === "projects" ? "active" : ""} onClick={() => setTab("projects")}>
          專案進度與部署 ({data.projects.length})
        </button>
        <button className={tab === "quest" ? "active" : ""} onClick={() => setTab("quest")}>
          每日闖關與複習 ({data.status.today_stages_completed}/3)
        </button>
        <button className={tab === "wiki" ? "active" : ""} onClick={() => setTab("wiki")}>
          Wiki 與 8 大課程
        </button>
        <button className={tab === "health" ? "active" : ""} onClick={() => setTab("health")}>
          macOS 效能與雷達
        </button>
      </nav>

      {toast && <div className="toast">{toast}</div>}

      <main className="content">
        {tab === "projects" && (
          <section className="stack">
            {data.job_hunt && (
              <div className="card job-hunt-card">
                <div className="card-head">
                  <span className="verdict-badge verdict-ready">🎯 Brisbane &amp; AU-Remote Job Hunt</span>
                  <span className="muted">對齊 {data.job_hunt.market_postings} 份澳洲即時職缺</span>
                </div>
                <div className="score-strip">
                  <div className="score-tile">
                    <span>Resume (AU)</span>
                    <strong>{data.job_hunt.resume_score ?? "-"} / 100</strong>
                  </div>
                  <div className="score-tile">
                    <span>LinkedIn</span>
                    <strong>{data.job_hunt.linkedin_score ?? "-"} / 100</strong>
                  </div>
                  <div className="score-tile">
                    <span>GitHub</span>
                    <strong>{data.job_hunt.github_score ?? "-"} / 100</strong>
                  </div>
                  <div className="score-tile">
                    <span>本週投遞</span>
                    <strong>
                      {data.job_hunt.applied_this_week} / {data.job_hunt.weekly_target}
                    </strong>
                  </div>
                  <div className="score-tile">
                    <span>面試 / 待跟進</span>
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
                  <strong>📌 今日求職行動：</strong> {data.job_hunt.next_action}
                </div>
              </div>
            )}

            <div className="section-note">
              <strong>客觀完整度檢查（拒絕過度設計 / 縫合怪）</strong>：每個專案只看 6 項真實工程證據（README、乾淨 Git、核心測試、CI、決策文件、線上部署），直接告訴你<strong>能不能 Deploy</strong> 與<strong>唯一最該做的下一步</strong>。
            </div>

            {data.projects.length === 0 ? (
              <div className="card empty">
                尚未匯入專案掃描快照。請在 Mac 執行 <code>learnforge export-web</code>，即可同步所有本地專案真實進度到 iPhone / Vercel！
              </div>
            ) : (
              data.projects.map((p) => {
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

                    <div className="next-step-box">
                      <strong>🎯 客觀建議（下一步）：</strong> {p.concrete_next_step}
                    </div>

                    <div className="project-meta">
                      {p.git_branch && (
                        <span>
                          Branch: <code>{p.git_branch}</code> · 未提交: {p.uncommitted_files}
                          {p.days_since_last_commit !== null ? ` · 上次提交: ${p.days_since_last_commit} 天前` : ""}
                        </span>
                      )}
                    </div>

                    <div className="card-footer">
                      <div className="inline-tags">
                        {p.target_stack.map((st) => (
                          <span key={st} className="mini-tag static-tag">
                            {st}
                          </span>
                        ))}
                      </div>
                      <div className="hint-actions">
                        {p.live_url && (
                          <a className="btn-primary link-btn" href={p.live_url} target="_blank" rel="noreferrer">
                            開啟 Live Demo
                          </a>
                        )}
                        {p.repo_url && (
                          <a className="btn-ghost link-btn" href={p.repo_url} target="_blank" rel="noreferrer">
                            GitHub
                          </a>
                        )}
                        <button
                          className="btn-ghost"
                          onClick={() => setExpandedProject(isOpen ? null : p.id)}
                        >
                          {isOpen ? "收合檢查項" : "展開 6 項證據"}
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
              <h2>今日三階段闖關（10 分鐘多巴胺迴圈）</h2>
              <div className="stage-grid">
                <div className={`stage ${data.status.today_stages_completed >= 1 ? "done" : ""}`}>
                  <span>Stage 1 · Scout</span>
                  <strong>讀一張高訊噪比卡片 + 業界案例</strong>
                  <small>+20 XP</small>
                </div>
                <div className={`stage ${data.status.today_stages_completed >= 2 ? "done" : ""}`}>
                  <span>Stage 2 · Boss Quiz</span>
                  <strong>答對 2 題實戰架構 / DSA 情境題</strong>
                  <small>+50 XP + Combo</small>
                </div>
                <div className={`stage ${data.status.today_stages_completed >= 3 ? "done" : ""}`}>
                  <span>Stage 3 · Recall / Ship</span>
                  <strong>完成 3/7 天複習或推進專案下一步</strong>
                  <small>+100 XP</small>
                </div>
              </div>
            </div>

            {data.quizzes.map((q) => {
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
                          onClick={() =>
                            void handleAnswerQuiz(q.id, idx, q.correct_index, q.skill_domain, q.xp_reward)
                          }
                        >
                          {String.fromCharCode(65 + idx)}. {opt}
                        </button>
                      );
                    })}
                  </div>
                  {chosen !== undefined && (
                    <div className="explanation">
                      <strong>解析：</strong> {q.explanation}
                    </div>
                  )}
                </article>
              );
            })}

            <h3 className="subhead">3 天 / 7 天 FSRS 圖表主動回想</h3>
            {data.reviews.map((r) => {
              const revealed = !!showAnswerMap[r.concept_slug];
              return (
                <article key={r.concept_slug} className="card">
                  <div className="card-head">
                    <span className="badge">{r.skill_domain}</span>
                    <span className="muted">排程：{r.due_at.slice(0, 10)} · 已複習 {r.reps} 次</span>
                  </div>
                  <h3>{r.title}</h3>
                  <MermaidDiagram chart={r.mermaid_diagram} />
                  {!revealed ? (
                    <button
                      className="btn-primary"
                      onClick={() => setShowAnswerMap((m) => ({ ...m, [r.concept_slug]: true }))}
                    >
                      我想好了，顯示重點回想
                    </button>
                  ) : (
                    <>
                      <p className="tldr">{r.tldr}</p>
                      <div className="rating-row">
                        <button className="rate again" onClick={() => void handleReview(r.concept_slug, "again")}>
                          忘記了 (1天)
                        </button>
                        <button className="rate hard" onClick={() => void handleReview(r.concept_slug, "hard")}>
                          有點卡 (2天)
                        </button>
                        <button className="rate good" onClick={() => void handleReview(r.concept_slug, "good")}>
                          記得住 (3/7/21天)
                        </button>
                        <button className="rate easy" onClick={() => void handleReview(r.concept_slug, "easy")}>
                          秒懂 (+50 XP)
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
                <h3 className="subhead">8 大付費影音課程平台進度追蹤</h3>
                <div className="course-grid">
                  {data.courses.map((c) => (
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
                          {c.completed_lessons}/{c.total_lessons} 堂
                          {c.last_lesson ? ` · ${c.last_lesson}` : ""}
                        </small>
                        <a className="resume-link" href={c.resume_url} target="_blank" rel="noreferrer">
                          繼續上課 →
                        </a>
                      </div>
                      {c.nudge && <small className="nudge-text">⏱ {c.nudge}</small>}
                    </div>
                  ))}
                </div>
              </>
            )}

            <h3 className="subhead">技能樹與 Anti-Slop 知識庫</h3>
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
                    {s.xp} XP · {s.concepts_count} 張知識卡
                  </small>
                </div>
              ))}
            </div>

            <input
              className="search-input"
              placeholder="搜尋概念、標籤、DSA 或真實公司案例（Stripe、Cloudflare、Outbox、Trie）..."
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
            />

            <div className="tag-bar">
              <button className={`tag-chip ${activeTag === null ? "active" : ""}`} onClick={() => setActiveTag(null)}>
                全部標籤
              </button>
              {allTags.map((t) => (
                <button
                  key={t}
                  className={`tag-chip ${activeTag === t ? "active" : ""}`}
                  onClick={() => setActiveTag(activeTag === t ? null : t)}
                >
                  #{t}
                </button>
              ))}
            </div>

            {filteredConcepts.map((c) => (
              <article key={c.id} className="card">
                <div className="card-head">
                  <div className="badge-group">
                    <span className="badge">{c.skill_domain}</span>
                    <span className="signal-badge">Signal {c.signal_score}/100</span>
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
                    <h4>🏢 真實業界案例（為什麼要學這個抽象概念？）</h4>
                    {c.real_world_cases.map((rc, i) => (
                      <div key={i} className="case-item">
                        <strong>{rc.company_or_system}</strong>
                        <p>
                          <span className="case-label">痛點：</span>
                          {rc.problem}
                        </p>
                        <p>
                          <span className="case-label">解法：</span>
                          {rc.how_concept_solves_it}
                        </p>
                        <p className="pitch">
                          <strong>Interview Pitch:</strong> &ldquo;{rc.interview_pitch}&rdquo;
                        </p>
                      </div>
                    ))}
                  </div>
                )}

                <div className="card-footer">
                  <div className="inline-tags">
                    {c.tags.map((t) => (
                      <button key={t} className="mini-tag" onClick={() => setActiveTag(t)}>
                        #{t}
                      </button>
                    ))}
                  </div>
                  <button className="btn-ghost" onClick={() => void handleGenerateShort(c.slug)}>
                    🎬 60s 語音短片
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
                <span>CPU 使用率</span>
                <strong>{data.health.cpu_usage_percent.toFixed(1)}%</strong>
                <small>安全門檻 ≤ 70%</small>
              </div>
              <div className="metric-card">
                <span>統一記憶體 (RAM)</span>
                <strong>
                  {data.health.ram_used_gb.toFixed(1)} / {data.health.ram_total_gb.toFixed(0)} GB
                </strong>
                <small>
                  {data.health.ram_usage_percent.toFixed(1)}% · Pressure: {data.health.memory_pressure}
                </small>
              </div>
              <div className="metric-card">
                <span>Ollama 程序佔用</span>
                <strong>{data.health.ollama_rss_mb.toFixed(0)} MB</strong>
                <small>{data.health.ollama_running ? "執行中" : "已釋放 / 閒置"}</small>
              </div>
              <div className="metric-card">
                <span>近 7 天過載次數</span>
                <strong>{data.telemetry.overloaded_events}</strong>
                <small>
                  Gemini {data.telemetry.cloud_runs} 次 · Ollama {data.telemetry.local_runs} 次
                </small>
              </div>
            </div>

            <div className="card">
              <h3>macOS Resource Guard + Anti-Slop 品質雙閘門</h3>
              <p className="muted">公開任務閘門：{data.guard_public}</p>
              <p className="muted">私有任務閘門：{data.guard_private}</p>
            </div>

            <div className="card">
              <h3>專案概念雷達提示（FSEvents + MCP）</h3>
              {data.hints.length === 0 ? (
                <p className="muted">
                  啟動 <code>learnforge watch</code> 或連接 MCP 即可在寫專案時自動觸發概念提醒。
                </p>
              ) : (
                data.hints.map((h) => (
                  <div key={h.id} className="hint-row">
                    <div>
                      <strong>
                        💡 [{h.project_name}] {h.concept_title}
                      </strong>
                      <p className="muted">
                        檔案：<code>{h.file_context}</code> — {h.concept_tldr}
                      </p>
                    </div>
                    <div className="hint-actions">
                      {h.user_feedback ? (
                        <span className="badge">{h.user_feedback}</span>
                      ) : (
                        <>
                          <button className="btn-primary" onClick={() => void handleRateHint(h.id, "helpful")}>
                            這招有用 +30 XP
                          </button>
                          <button className="btn-ghost" onClick={() => void handleRateHint(h.id, "dismissed")}>
                            忽略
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

      <nav className="mobile-nav" aria-label="Mobile Navigation">
        <button className={tab === "projects" ? "active" : ""} onClick={() => setTab("projects")}>
          專案
        </button>
        <button className={tab === "quest" ? "active" : ""} onClick={() => setTab("quest")}>
          闖關
        </button>
        <button className={tab === "wiki" ? "active" : ""} onClick={() => setTab("wiki")}>
          Wiki/課
        </button>
        <button className={tab === "health" ? "active" : ""} onClick={() => setTab("health")}>
          系統
        </button>
      </nav>
    </div>
  );
}
