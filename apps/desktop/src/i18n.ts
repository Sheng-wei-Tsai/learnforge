import type {
  ConceptSummary,
  CourseProgressView,
  JobHuntSummary,
  ProjectHintRecord,
  ProjectReadinessReport,
  ReviewItem,
  StoredQuiz,
} from "./types";

export type Lang = "zh" | "en";

export const GENERATE_COPY: Record<Lang, { generate: string; reveal: string }> = {
  en: {
    generate: "Generate resume + cover letter",
    reveal: "Reveal in Finder",
  },
  zh: {
    generate: "產生履歷與求職信",
    reveal: "在 Finder 中顯示",
  },
};

export function detectInitialLang(): Lang {
  if (typeof window === "undefined") return "zh";
  const param = new URLSearchParams(window.location.search).get("lang");
  if (param === "en" || param === "zh") return param;
  const saved = window.localStorage.getItem("learnforge_lang");
  if (saved === "en" || saved === "zh") return saved;
  return "zh";
}

export const UI_COPY: Record<
  Lang,
  {
    subtitle: string;
    tabProjects: string;
    tabJobs: string;
    tabChannels: string;
    tabQuest: string;
    tabWiki: string;
    tabHealth: string;
    mobProjects: string;
    mobJobs: string;
    mobChannels: string;
    mobQuest: string;
    mobWiki: string;
    mobHealth: string;
    jobHuntBadge: string;
    alignedPostings: (n: number) => string;
    resumeLabel: string;
    linkedinLabel: string;
    githubLabel: string;
    weeklyAppsLabel: string;
    interviewsFollowupsLabel: string;
    todayJobAction: string;
    jobMissingTitle: string;
    jobMissingBody: string;
    weeklyProgress: (done: number, target: number, pct: number) => string;
    interviewsLabel: string;
    followupsLabel: string;
    scoreMissing: string;
    showcaseJobsNote: string;
    projectsNoteStrong: string;
    projectsNoteBody: string;
    noProjectsSnapshot: string;
    nextStepLabel: string;
    branchLabel: string;
    uncommittedLabel: string;
    lastCommitDays: (d: number) => string;
    openLiveDemo: string;
    expandChecks: string;
    collapseChecks: string;
    questTitle: string;
    stage1Desc: string;
    stage2Desc: string;
    stage3Desc: string;
    explanationLabel: string;
    fsrsHeading: string;
    scheduledLabel: string;
    repsLabel: (n: number) => string;
    revealRecall: string;
    rateAgain: string;
    rateHard: string;
    rateGood: string;
    rateEasy: string;
    coursesHeading: string;
    lessonsCount: (done: number, total: number) => string;
    resumeCourse: string;
    skillWikiHeading: string;
    cardsCount: (n: number) => string;
    searchPlaceholder: string;
    allTags: string;
    casesHeading: string;
    problemLabel: string;
    solutionLabel: string;
    shortVideoBtn: string;
    cpuLabel: string;
    cpuLimit: string;
    ramLabel: string;
    ollamaLabel: string;
    ollamaRunning: string;
    ollamaIdle: string;
    overloadLabel: string;
    guardHeading: string;
    publicGate: string;
    privateGate: string;
    radarHeading: string;
    radarEmpty: string;
    fileLabel: string;
    helpfulBtn: string;
    dismissBtn: string;
    toastCorrect: (combo: number, xp: number) => string;
    toastWrong: string;
    toastReviewed: (rating: string, date?: string) => string;
    toastHelpful: string;
    toastDismissed: string;
    toastShortWeb: string;
    toastShortGenerating: string;
    toastStageCleared: (title: string, xp: number) => string;
  }
> = {
  zh: {
    subtitle: "專案推進 · YouTube 頻道闖關 · Anti-Slop 技術 Wiki",
    tabProjects: "專案進度與部署",
    tabJobs: "求職進度",
    tabChannels: "📺 YouTube 頻道闖關",
    tabQuest: "每日闖關與複習",
    tabWiki: "Wiki 與 8 大課程",
    tabHealth: "macOS 效能與雷達",
    mobProjects: "專案",
    mobJobs: "求職",
    mobChannels: "頻道",
    mobQuest: "闖關",
    mobWiki: "Wiki",
    mobHealth: "系統",
    jobHuntBadge: "🎯 Brisbane & AU-Remote 求職進度",
    alignedPostings: (n) => `對齊 ${n} 份澳洲即時職缺`,
    resumeLabel: "Resume (AU)",
    linkedinLabel: "LinkedIn",
    githubLabel: "GitHub",
    weeklyAppsLabel: "本週投遞",
    interviewsFollowupsLabel: "面試 / 待跟進",
    todayJobAction: "📌 今日求職行動：",
    jobMissingTitle: "尚未讀到求職來源",
    jobMissingBody: "沒有來源時不會把進度顯示成 0。本機有申請紀錄後，重新整理即可看到本週進度、面試與待跟進。",
    weeklyProgress: (done, target, pct) => `本週進度 ${done} / ${target}（${pct}%）`,
    interviewsLabel: "面試",
    followupsLabel: "待跟進",
    scoreMissing: "未評分",
    showcaseJobsNote: "展示模式不顯示私人求職數字。",
    projectsNoteStrong: "客觀完整度檢查（拒絕過度設計 / 縫合怪）",
    projectsNoteBody:
      "：每個專案只看 6 項真實工程證據（README、乾淨 Git、核心測試、CI、決策文件、線上部署），直接告訴你能不能 Deploy 與唯一最該做的下一步。",
    noProjectsSnapshot:
      "尚未匯入專案掃描快照。請在 Mac 執行 learnforge export-web 同步所有本地專案真實進度！",
    nextStepLabel: "🎯 客觀建議（下一步）：",
    branchLabel: "分支",
    uncommittedLabel: "未提交",
    lastCommitDays: (d) => `上次提交：${d} 天前`,
    openLiveDemo: "開啟 Live Demo",
    expandChecks: "展開 6 項證據",
    collapseChecks: "收合檢查項",
    questTitle: "今日三階段闖關（10 分鐘多巴胺迴圈）",
    stage1Desc: "讀一張高訊噪比卡片 + 業界案例",
    stage2Desc: "答對 2 題實戰架構 / DSA 情境題",
    stage3Desc: "完成 3/7 天複習或推進專案下一步",
    explanationLabel: "解析：",
    fsrsHeading: "3 天 / 7 天 FSRS 圖表主動回想",
    scheduledLabel: "排程",
    repsLabel: (n) => `已複習 ${n} 次`,
    revealRecall: "我想好了，顯示重點回想",
    rateAgain: "忘記了 (1天)",
    rateHard: "有點卡 (2天)",
    rateGood: "記得住 (3/7/21天)",
    rateEasy: "秒懂 (+50 XP)",
    coursesHeading: "8 大付費影音課程平台進度追蹤",
    lessonsCount: (done, total) => `${done}/${total} 堂`,
    resumeCourse: "繼續上課 →",
    skillWikiHeading: "技能樹與 Anti-Slop 知識庫",
    cardsCount: (n) => `${n} 張知識卡`,
    searchPlaceholder: "搜尋概念、標籤、DSA 或真實公司案例（Stripe、Cloudflare、Outbox、Trie）...",
    allTags: "全部標籤",
    casesHeading: "🏢 真實業界案例（為什麼要學這個抽象概念？）",
    problemLabel: "痛點：",
    solutionLabel: "解法：",
    shortVideoBtn: "🎬 60s 語音短片",
    cpuLabel: "CPU 使用率",
    cpuLimit: "安全門檻 ≤ 70%",
    ramLabel: "統一記憶體 (RAM)",
    ollamaLabel: "Ollama 程序佔用",
    ollamaRunning: "執行中",
    ollamaIdle: "已釋放 / 閒置",
    overloadLabel: "近 7 天過載次數",
    guardHeading: "macOS Resource Guard + Anti-Slop 品質雙閘門",
    publicGate: "公開任務閘門：",
    privateGate: "私有任務閘門：",
    radarHeading: "專案概念雷達提示（FSEvents + MCP）",
    radarEmpty: "啟動 learnforge watch 或連接 MCP 即可在寫專案時自動觸發概念提醒。",
    fileLabel: "檔案：",
    helpfulBtn: "這招有用 +30 XP",
    dismissBtn: "忽略",
    toastCorrect: (combo, xp) => `🔥 答對了！Combo x${combo} (+${xp} XP)`,
    toastWrong: "看一眼解析與業界案例，3 天後 FSRS 會再幫你強化記憶！",
    toastReviewed: (rating, date) =>
      date
        ? `已記錄 FSRS 複習（${rating}），下次複習：${date}`
        : `已記錄 FSRS 評分 (${rating})，卡片將依 3/7/21 天節奏排程`,
    toastHelpful: "💡 專案實戰應用 +30 XP",
    toastDismissed: "已忽略此提示",
    toastShortWeb: "在 Mac 本機模式可呼叫系統語音 `say` + `ffmpeg` 產出 60s 離線複習短片",
    toastShortGenerating: "正在用 macOS 語音與 ffmpeg 合成 60 秒複習短片...",
    toastStageCleared: (title, xp) => `🏆 通關成功！「${title}」(+${xp} XP)`,
  },
  en: {
    subtitle: "Ship Projects · YouTube Channel Worlds · Anti-Slop Tech Wiki",
    tabProjects: "Projects & Ship",
    tabJobs: "Job Hunting",
    tabChannels: "📺 Channel Worlds",
    tabQuest: "Daily Quest & FSRS",
    tabWiki: "Wiki & Courses",
    tabHealth: "macOS Guard & Radar",
    mobProjects: "Projects",
    mobJobs: "Jobs",
    mobChannels: "Channels",
    mobQuest: "Quest",
    mobWiki: "Wiki",
    mobHealth: "System",
    jobHuntBadge: "🎯 Brisbane & AU-Remote Job Hunt",
    alignedPostings: (n) => `Calibrated on ${n} live AU/Remote JDs`,
    resumeLabel: "Resume (AU)",
    linkedinLabel: "LinkedIn",
    githubLabel: "GitHub",
    weeklyAppsLabel: "Weekly Apps",
    interviewsFollowupsLabel: "Interviews / Due",
    todayJobAction: "📌 Today's Job Action:",
    jobMissingTitle: "Job source missing",
    jobMissingBody:
      "A missing source is not shown as zero. Refresh after local applications exist to see weekly progress, interviews, and follow-ups.",
    weeklyProgress: (done, target, pct) => `This week ${done} of ${target} (${pct}%)`,
    interviewsLabel: "Interviews",
    followupsLabel: "Follow-ups due",
    scoreMissing: "Not scored",
    showcaseJobsNote: "Showcase hides private job numbers.",
    projectsNoteStrong: "Objective Ship-Readiness (Anti-Overengineering)",
    projectsNoteBody:
      ": Each repo is scored strictly on 6 real engineering checks (README, clean Git, tests, CI, ADRs/PRD, live demo) to tell you whether it is ready to deploy and the single best next step.",
    noProjectsSnapshot:
      "No project snapshot loaded yet. Run `learnforge export-web` on macOS to sync local repositories.",
    nextStepLabel: "🎯 Objective Next Step:",
    branchLabel: "Branch",
    uncommittedLabel: "uncommitted",
    lastCommitDays: (d) => `last commit: ${d}d ago`,
    openLiveDemo: "Open Live Demo",
    expandChecks: "Inspect 6 Checks",
    collapseChecks: "Hide Checks",
    questTitle: "Daily 3-Stage Quest (10-Minute Dopamine Loop)",
    stage1Desc: "Read 1 high-signal card + real-world case",
    stage2Desc: "Pass 2 practical System Design / DSA scenarios",
    stage3Desc: "Complete Day 3/7 review or ship 1 project step",
    explanationLabel: "Explanation:",
    fsrsHeading: "Day 3 / Day 7 FSRS Active Recall",
    scheduledLabel: "Due",
    repsLabel: (n) => `${n} review(s)`,
    revealRecall: "Show Key Takeaway",
    rateAgain: "Again (1d)",
    rateHard: "Hard (2d)",
    rateGood: "Good (3/7/21d)",
    rateEasy: "Easy (+50 XP)",
    coursesHeading: "8 Learning Platforms Progress Tracker",
    lessonsCount: (done, total) => `${done}/${total} lessons`,
    resumeCourse: "Resume →",
    skillWikiHeading: "Skill Tree & Anti-Slop Knowledge Wiki",
    cardsCount: (n) => `${n} cards`,
    searchPlaceholder: "Search concepts, tags, DSA, or production cases (Stripe, Cloudflare, Outbox, Trie)...",
    allTags: "All Tags",
    casesHeading: "🏢 Real-World Production Cases (Why This Matters)",
    problemLabel: "Bottleneck: ",
    solutionLabel: "Solution: ",
    shortVideoBtn: "🎬 60s Voice Short",
    cpuLabel: "CPU Usage",
    cpuLimit: "Guard limit ≤ 70%",
    ramLabel: "Unified Memory (RAM)",
    ollamaLabel: "Ollama Process RSS",
    ollamaRunning: "Running",
    ollamaIdle: "Released / Idle",
    overloadLabel: "7-Day Overload Events",
    guardHeading: "macOS Resource Guard + Anti-Slop Quality Gate",
    publicGate: "Public task gate: ",
    privateGate: "Private task gate: ",
    radarHeading: "Contextual Project Radar (FSEvents + MCP)",
    radarEmpty: "Start `learnforge watch` or connect MCP to receive learned concept hints while coding.",
    fileLabel: "File: ",
    helpfulBtn: "Helpful +30 XP",
    dismissBtn: "Dismiss",
    toastCorrect: (combo, xp) => `🔥 Correct! Combo x${combo} (+${xp} XP)`,
    toastWrong: "Review the explanation & production case — FSRS will test you again in 3 days!",
    toastReviewed: (rating, date) =>
      date
        ? `Logged FSRS review (${rating}) — next due: ${date}`
        : `Logged FSRS rating (${rating}) on Day 3/7/21 cadence`,
    toastHelpful: "💡 Applied in production +30 XP",
    toastDismissed: "Hint dismissed — cooldown updated",
    toastShortWeb: "Run locally on macOS to synthesize a 60s narrated MP4 via `say` + `ffmpeg`",
    toastShortGenerating: "Generating 60s narrated diagram short via macOS `say` + `ffmpeg`...",
    toastStageCleared: (title, xp) => `🏆 Stage Cleared! "${title}" (+${xp} XP)`,
  },
};

export function localizeJobAction(jh: JobHuntSummary, lang: Lang): string {
  if (jh.source_present === false) {
    return lang === "zh" ? "尚未讀到求職來源。" : "Job source is missing.";
  }
  if (lang === "zh") return jh.next_action;
  if (jh.followups_due > 0) {
    return `${jh.followups_due} application follow-up(s) due today — send a brief email or LinkedIn ping.`;
  }
  if (jh.applied_this_week < jh.weekly_target) {
    const rem = Math.min(2, jh.weekly_target - jh.applied_this_week);
    return `Weekly applications ${jh.applied_this_week}/${jh.weekly_target}: send ${rem} targeted Brisbane / AU-Remote applications and log via funnel.py.`;
  }
  return "Weekly target hit! Focus on interview prep, Day 3/7 FSRS reviews, and active follow-ups.";
}

export function localizeProjectStep(p: ProjectReadinessReport, lang: Lang): string {
  if (lang === "zh") return p.concrete_next_step;
  if (p.live_url && p.completeness_pct >= 85) {
    return "Showcase-ready! Avoid feature creep — feature it on your resume and practice a 2-min architecture walkthrough.";
  }
  if (p.ready_to_deploy && !p.live_url) {
    if (p.uncommitted_files > 0) {
      return `Core checks passed (${p.completeness_pct}%): commit & push ${p.uncommitted_files} pending change(s), then publish a live URL.`;
    }
    return "Tests & deploy config are ready — stop adding features, deploy now, and record live_url.";
  }
  if (p.uncommitted_files > 0) {
    return `Clean up and commit ${p.uncommitted_files} uncommitted path(s) so progress is reproducible and deployable.`;
  }
  const firstFail = p.checks.find((c) => !c.passed);
  return firstFail ? firstFail.detail : "Complete one focused end-to-end user flow before shipping.";
}

export function localizeCourseNudge(c: CourseProgressView, lang: Lang): string | null {
  if (!c.nudge) return null;
  if (lang === "zh") return c.nudge;
  if (c.stale_days !== null && c.stale_days >= 5 && c.progress_pct < 100) {
    return `${c.stale_days}d since last lesson — do a 2-min recap to resume effortlessly`;
  }
  if (c.completed_lessons === 0) {
    return "Not logged yet — use the 1-click browser bookmarklet after your next video lesson";
  }
  return c.nudge;
}

export function getDemoContent(lang: Lang): {
  concepts: ConceptSummary[];
  quizzes: StoredQuiz[];
  reviews: ReviewItem[];
  hints: ProjectHintRecord[];
} {
  if (lang === "en") {
    return {
      concepts: [
        {
          id: "demo-1",
          slug: "transactional-outbox-pattern",
          title: "Transactional Outbox Pattern",
          skill_domain: "system_design",
          category: "system_design",
          difficulty: "intermediate",
          signal_score: 93,
          tldr: "Write domain state and outbound events in the same ACID database transaction to eliminate dual-write race conditions between Postgres and message brokers.",
          mental_model:
            "Persist events into a local outbox table inside the same transaction, then let a background relay publish asynchronously with idempotent consumers.",
          mermaid_diagram:
            'flowchart LR\n  App["Payment Service"] --> DB[("Postgres: Orders + Outbox")]\n  Relay["Outbox Relay"] --> Broker["Kafka / Webhook Queue"]\n  Broker --> Consumer["Idempotent Worker"]',
          real_world_cases: [
            {
              company_or_system: "Stripe / Payment & Order Webhooks",
              problem:
                "Order state commits in Postgres, then the service crashes before calling the webhook or Kafka broker, silently losing downstream events.",
              how_concept_solves_it:
                "Both the order row and outbox_events row commit atomically in Postgres; a relay worker polls or streams via CDC until delivery succeeds.",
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
          title: "Radix Trie (Compressed Prefix Tree)",
          skill_domain: "dsa_algorithms",
          category: "dsa_algorithms",
          difficulty: "intermediate",
          signal_score: 95,
          tldr: "Compresses single-child chains of characters into shared edges so prefix lookup runs in O(L) time independent of total dataset size.",
          mental_model:
            "HashMaps cannot efficiently match URL prefixes or dynamic route params, while naive Tries waste memory; Radix Tries merge linear paths for speed + compactness.",
          mermaid_diagram:
            'flowchart TD\n  Root["/"] --> Api["api/v1/"]\n  Api --> Users["users/:id"]\n  Api --> Jobs["jobs/search"]\n  Root --> Health["health"]',
          real_world_cases: [
            {
              company_or_system: "Cloudflare Edge / Go & Rust HTTP Routers (axum / chi)",
              problem:
                "API gateways with thousands of parameterized routes degrade linearly when matching regex arrays per request.",
              how_concept_solves_it:
                "Routes compile into a Radix Trie; each incoming request traverses O(URL length) edges with near-zero heap allocation.",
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
          tldr: "Structure AI engineering around Plan → Implement → Validate, separating deterministic schema checks from golden-dataset semantic evaluations in CI.",
          mental_model:
            "Never vibe-check prompt edits; gate every model or prompt change against a reproducible golden test suite just like backend regression tests.",
          mermaid_diagram:
            'flowchart LR\n  Plan["Spec / PRD"] --> Impl["Agent Synthesis"]\n  Impl --> Gate1["Deterministic Schema Check"]\n  Gate1 --> Gate2["Golden Eval Precision"]',
          real_world_cases: [
            {
              company_or_system: "Production AI Engineering Teams (Cursor / Pydantic / Devfolio)",
              problem:
                "A seemingly small prompt tweak silently breaks 15% of edge-case JSON outputs until production users report failures.",
              how_concept_solves_it:
                "CI executes deterministic contract assertions and golden eval fixtures on every PR before merging.",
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
          prompt:
            "What goes wrong if a backend commits a payment to PostgreSQL and then directly calls an external webhook?",
          options: [
            "The DB commits, then the process crashes or times out before the webhook fires — silently losing the event",
            "PostgreSQL cannot store JSON payloads asynchronously",
            "Webhooks require GraphQL subscriptions",
          ],
          correct_index: 0,
          explanation:
            "Dual writes across a database and an external system cannot be atomic. Writing to an outbox table in the same ACID transaction prevents lost events.",
          xp_reward: 50,
        },
        {
          id: "q-2",
          concept_slug: "radix-trie-prefix-tree",
          concept_title: "Radix Trie (Compressed Prefix Tree)",
          skill_domain: "dsa_algorithms",
          question_type: "scenario",
          prompt:
            "Why do high-throughput HTTP routers (like Axum / Cloudflare) use a Radix Trie instead of a plain HashMap?",
          options: [
            "Radix Tries match URL prefixes and dynamic params (/users/:id) in O(path length), whereas HashMaps only match exact strings",
            "HashMaps cannot store string keys in Rust",
            "Radix Tries always use O(1) memory regardless of routes",
          ],
          correct_index: 0,
          explanation:
            "HashMaps cannot match hierarchical path prefixes or extract route parameters; Radix Tries merge shared edges for O(L) lookup with minimal allocations.",
          xp_reward: 50,
        },
      ],
      reviews: [
        {
          concept_slug: "radix-trie-prefix-tree",
          title: "Radix Trie (Compressed Prefix Tree)",
          skill_domain: "dsa_algorithms",
          tldr: "Compresses shared character prefixes so HTTP routing and autocomplete run in O(L) time.",
          mermaid_diagram: 'flowchart TD\n  Root["/"] --> Api["api/v1/"] --> Users["users/:id"]',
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
          concept_tldr: "Write domain row and outbox event in one ACID transaction to prevent dual-write loss.",
          wiki_path: "topics/transactional-outbox-pattern.md",
          similarity_score: 0.89,
          user_feedback: null,
          shown_at: "2026-12-03T10:00:00Z",
        },
      ],
    };
  }

  return {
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
          'flowchart LR\n  App["Payment Service"] --> DB[("Postgres: Orders + Outbox")]\n  Relay["Outbox Relay"] --> Broker["Kafka / Webhook Queue"]\n  Broker --> Consumer["Idempotent Worker"]',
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
          'flowchart TD\n  Root["/"] --> Api["api/v1/"]\n  Api --> Users["users/:id"]\n  Api --> Jobs["jobs/search"]\n  Root --> Health["health"]',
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
          'flowchart LR\n  Plan["Spec / PRD"] --> Impl["Agent Synthesis"]\n  Impl --> Gate1["Deterministic Schema Check"]\n  Gate1 --> Gate2["Golden Eval Precision"]',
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
        mermaid_diagram: 'flowchart TD\n  Root["/"] --> Api["api/v1/"] --> Users["users/:id"]',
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
  };
}
