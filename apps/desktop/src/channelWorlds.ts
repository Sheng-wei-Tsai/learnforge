import type { Lang } from "./i18n";
import type { ConceptSummary, SlopBlockedRecord, StoredQuiz } from "./types";

export type ChannelTrack =
  | "all"
  | "hot_emerging"
  | "ai_engineering"
  | "software_dev"
  | "networking_it"
  | "rust_systems"
  | "tech_jobs";

export interface TrackTagMeta {
  key: Exclude<ChannelTrack, "all">;
  labelZh: string;
  labelEn: string;
  cssClass: string;
}

export const TRACK_TAG_META: Record<Exclude<ChannelTrack, "all">, TrackTagMeta> = {
  hot_emerging: {
    key: "hot_emerging",
    labelZh: "🔥 熱門新詞",
    labelEn: "🔥 Hot & Emerging",
    cssClass: "track-tag-hot",
  },
  ai_engineering: {
    key: "ai_engineering",
    labelZh: "🤖 AI 工程",
    labelEn: "🤖 AI Engineering",
    cssClass: "track-tag-ai",
  },
  software_dev: {
    key: "software_dev",
    labelZh: "🏗️ 軟體架構",
    labelEn: "🏗️ Software & System Design",
    cssClass: "track-tag-sw",
  },
  networking_it: {
    key: "networking_it",
    labelZh: "🌐 網路與資安",
    labelEn: "🌐 Networking & Security",
    cssClass: "track-tag-net",
  },
  rust_systems: {
    key: "rust_systems",
    labelZh: "🦀 Rust 與底層",
    labelEn: "🦀 Rust & Systems",
    cssClass: "track-tag-rust",
  },
  tech_jobs: {
    key: "tech_jobs",
    labelZh: "💼 求職與面試",
    labelEn: "💼 Tech Jobs & Interviews",
    cssClass: "track-tag-jobs",
  },
};

export interface ChannelQuiz {
  id: string;
  prompt: string;
  options: string[];
  correct_index: number;
  explanation: string;
  xp_reward: number;
}

export interface ChannelStage {
  id: string;
  stageNumber: number;
  title: string;
  videoUrl: string;
  durationMins: number;
  digestMins: number;
  signalScore: number;
  tldr: string;
  keyTakeaways: string[];
  mentalModel: string;
  mermaidDiagram: string;
  quizzes: ChannelQuiz[];
  isLiveIngested?: boolean;
}

export interface ChannelWorld {
  id: string;
  name: string;
  handle: string;
  channelUrl: string;
  track: Exclude<ChannelTrack, "all">;
  tags?: string[];
  tagline: string;
  avgSignal: number;
  blockedCount: number;
  stages: ChannelStage[];
}

export function formatDuration(mins: number, lang: Lang): string {
  const h = Math.floor(mins / 60);
  const m = mins % 60;
  if (h === 0) return lang === "zh" ? `${m} 分鐘` : `${m}m`;
  if (m === 0) return lang === "zh" ? `${h} 小時` : `${h}h`;
  return lang === "zh" ? `${h} 小時 ${m} 分` : `${h}h ${m}m`;
}

export function getSeedSlopLog(lang: Lang): SlopBlockedRecord[] {
  if (lang === "en") {
    return [
      {
        id: "slop-gopher-1",
        source_name: "The Coding Gopher (Filtered)",
        title: "This New Language Just Beat C++",
        url_or_path: "https://www.youtube.com/watch?v=5AAZSKEF4gI",
        signal_score: 42,
        // Exact reason strings mirror crates/ai/src/slop.rs assess_slop_prefilter output.
        reasons: [
          "clickbait/hype title phrase: 'this changes everything'",
          "very short content with no concrete technical signals",
        ],
        blocked_at: "2026-12-04T12:10:00Z",
      },
      {
        id: "slop-gopher-2",
        source_name: "The Coding Gopher (Filtered)",
        title: "Learn To Code Like a GENIUS and Not Waste Time",
        url_or_path: "https://www.youtube.com/watch?v=J73sT7-CtTg",
        signal_score: 38,
        reasons: [
          "excessive ALL-CAPS title formatting",
          "very short content with no concrete technical signals",
        ],
        blocked_at: "2026-12-04T12:10:00Z",
      },
      {
        id: "slop-gopher-3",
        source_name: "The Coding Gopher (Filtered)",
        title: "The AI Takeover Has Completely Backfired",
        url_or_path: "https://www.youtube.com/watch?v=zvFkhtJtsYw",
        signal_score: 45,
        reasons: [
          "clickbait/hype title phrase: 'game over'",
          "very short content with no concrete technical signals",
        ],
        blocked_at: "2026-12-04T12:10:00Z",
      },
      {
        id: "slop-cxb-1",
        source_name: "Cloud X Berry (Filtered)",
        title: "10 Insanely Powerful AI Tools For Developers (That I Actually Use)",
        url_or_path: "https://www.youtube.com/watch?v=wt6e9C2S_fs",
        signal_score: 51,
        reasons: [
          "clickbait/hype title phrase: 'insane'",
          "hype language in body: 'secret prompt'",
        ],
        blocked_at: "2026-12-04T12:10:00Z",
      },
      {
        id: "slop-2026-factory",
        source_name: "Hype Tube (Filtered)",
        title: "Software Factory! Run 100 Agents While You Sleep — One Prompt App Game Changer!",
        url_or_path: "https://www.youtube.com/watch?v=slop-factory",
        signal_score: 18,
        reasons: [
          "clickbait/hype title phrase: 'software factory'",
          "clickbait/hype title phrase: '100 agents while you sleep'",
          "clickbait/hype title phrase: 'one prompt app'",
          "clickbait/hype title phrase: 'game changer'",
          "excessive punctuation spam in title",
        ],
        blocked_at: "2026-12-11T08:00:00Z",
      },
    ];
  }
  return [
    {
      id: "slop-gopher-1",
      source_name: "The Coding Gopher（已過濾）",
      title: "This New Language Just Beat C++",
      url_or_path: "https://www.youtube.com/watch?v=5AAZSKEF4gI",
      signal_score: 42,
      reasons: [
        "clickbait/hype title phrase: 'this changes everything'",
        "very short content with no concrete technical signals",
      ],
      blocked_at: "2026-12-04T12:10:00Z",
    },
    {
      id: "slop-gopher-2",
      source_name: "The Coding Gopher（已過濾）",
      title: "Learn To Code Like a GENIUS and Not Waste Time",
      url_or_path: "https://www.youtube.com/watch?v=J73sT7-CtTg",
      signal_score: 38,
      reasons: [
        "excessive ALL-CAPS title formatting",
        "very short content with no concrete technical signals",
      ],
      blocked_at: "2026-12-04T12:10:00Z",
    },
    {
      id: "slop-gopher-3",
      source_name: "The Coding Gopher（已過濾）",
      title: "The AI Takeover Has Completely Backfired",
      url_or_path: "https://www.youtube.com/watch?v=zvFkhtJtsYw",
      signal_score: 45,
      reasons: [
        "clickbait/hype title phrase: 'game over'",
        "very short content with no concrete technical signals",
      ],
      blocked_at: "2026-12-04T12:10:00Z",
    },
    {
      id: "slop-cxb-1",
      source_name: "Cloud X Berry（已過濾）",
      title: "10 Insanely Powerful AI Tools For Developers (That I Actually Use)",
      url_or_path: "https://www.youtube.com/watch?v=wt6e9C2S_fs",
      signal_score: 51,
      reasons: [
        "clickbait/hype title phrase: 'insane'",
        "hype language in body: 'secret prompt'",
      ],
      blocked_at: "2026-12-04T12:10:00Z",
    },
    {
      id: "slop-2026-factory",
      source_name: "Hype Tube（已過濾）",
      title: "Software Factory! Run 100 Agents While You Sleep — One Prompt App Game Changer!",
      url_or_path: "https://www.youtube.com/watch?v=slop-factory",
      signal_score: 18,
      reasons: [
        "clickbait/hype title phrase: 'software factory'",
        "clickbait/hype title phrase: '100 agents while you sleep'",
        "clickbait/hype title phrase: 'one prompt app'",
        "clickbait/hype title phrase: 'game changer'",
        "excessive punctuation spam in title",
      ],
      blocked_at: "2026-12-11T08:00:00Z",
    },
  ];
}

export function getCuratedChannelWorlds(lang: Lang): ChannelWorld[] {
  const isZh = lang === "zh";
  return [
    {
      id: "yt-hot-emerging-terms",
      name: isZh ? "🔥 熱門新詞雷達 (Anti-Hype 解碼)" : "🔥 Hot AI & Dev Terms Radar",
      handle: "Agent-Native · Software Factory · Context Eng · RLVR",
      channelUrl: "https://www.youtube.com/@aiDotEngineer/videos",
      track: "hot_emerging",
      tags: ["HOT", "Agent-Native", "Software Factory", "Context Eng"],
      tagline: isZh
        ? "每天都有新 AI 名詞冒出來 — 這裡幫你剝掉炒作包裝，只留面試與實戰真正用得到的硬核定義"
        : "New AI terms drop every week — stripped of hype so you learn only the durable engineering definitions",
      avgSignal: 98,
      blockedCount: 4,
      stages: [
        {
          id: "hot-agent-native-harness",
          stageNumber: 1,
          title: isZh
            ? "🔥 Agent-Native & Agent Harness：什麼才是真正的 Agent-Native 軟體？"
            : "🔥 Agent-Native & Agent Harness: What Real Agent-Native Software Looks Like",
          videoUrl: "https://www.youtube.com/watch?v=hUCn9ZnXujQ",
          durationMins: 35,
          digestMins: 3,
          signalScore: 98,
          tldr: isZh
            ? "在舊網站右下角塞一顆 ChatGPT 泡泡不是 Agent-Native！真正的 Agent-Native 是從第一天就把 AI Agent 當作一等公民使用者：提供結構化 CLI/MCP/API、清楚的錯誤回饋、權限沙盒與自動驗證迴圈。"
            : "Bolting a chat bubble onto a legacy UI is NOT Agent-Native. Real Agent-Native software treats AI agents as first-class users via structured CLI/MCP contracts, deterministic verification hooks, and sandboxed permissions.",
          keyTakeaways: isZh
            ? [
                "反炒作解碼：套殼聊天框（Chatbot Wrapper）≠ Agent-Native；真正的 Agent-Native 讓 Agent 能透過乾淨的 CLI、MCP Tool 或 Typed API 直接讀寫狀態並自己跑測試驗證結果。",
                "Agent Harness（外層安全骨架）：包含 Tool Registry、Permission Gate（高危操作審批）、Token 預算上限、Context 壓縮與 Default-Deny 沙盒。",
                "為什麼澳洲與全球團隊重視？因為你的 LearnForge（同時有 Rust CLI + JSON-RPC MCP Server + Tauri/Web UI）就是標準的 Agent-Native 架構實例，面試直接能講！",
              ]
            : [
                "Anti-hype test: a floating chat widget != Agent-Native. Real Agent-Native apps expose clean CLI/MCP/API primitives so agents can act and self-verify deterministically.",
                "Agent Harness = the engineering wrapper around the LLM loop: Tool Registry, Permission Gates, Usage Budgets, Context Compaction, and Default-Deny Sandboxes.",
                "Interview leverage: your own LearnForge (Rust CLI + stdio MCP Server + Web/Desktop UI) is a concrete Agent-Native architecture you can demo live.",
              ],
          mentalModel: isZh
            ? "以前做軟體是「為人類點按鈕設計 UI」；Agent-Native 是「先設計機器可驗證的乾淨介面（CLI/MCP/Tests），再把人類 UI 蓋在上面」。"
            : "Legacy apps design clicks for humans first; Agent-Native apps design verifiable CLI/MCP contracts first and layer the human UI on top.",
          mermaidDiagram:
            "flowchart LR\n  Core[Clean Domain Core + Deterministic Tests] --> Human[Human UI / iPhone PWA]\n  Core --> Agent[CLI + MCP Server + Sandboxed Harness]\n  Agent -->|Verify Every Action| Core",
          quizzes: [
            {
              id: "q-hot-agent-native",
              prompt: isZh
                ? "以下哪一種設計才算真正符合「Agent-Native」工程定義？"
                : "Which design genuinely meets the engineering definition of 'Agent-Native'?",
              options: isZh
                ? [
                    "在現有網站右下角嵌入一個只能聊天、無法呼叫系統驗證的 AI 客服泡泡",
                    "從底層就提供結構化 CLI / MCP 工具契約、最小權限沙盒與可自動驗證結果的測試介面，讓 Agent 與人類都能安全操作核心能力",
                    "把公司產品名稱前面加上 AI 兩個字",
                  ]
                : [
                    "Adding a floating Q&A chat bubble to the bottom-right corner of a legacy website",
                    "Exposing structured CLI/MCP contracts, sandboxed permissions, and deterministic verification hooks so agents operate core capabilities safely alongside humans",
                    "Renaming an existing CRUD app to include 'AI' in the title",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "Agent-Native 的本質是「介面可操作＋權限受控＋結果可驗證」，而不是多一顆聊天按鈕。"
                : "Agent-Native means machine-operable contracts, guarded execution boundaries, and deterministic verification — not cosmetic chat bubbles.",
              xp_reward: 65,
            },
          ],
        },
        {
          id: "hot-software-factory",
          stageNumber: 2,
          title: isZh
            ? "🔥 Software Factory & Spec-Driven Dev：從手寫樣板進化成經營軟體工廠"
            : "🔥 Software Factory & Spec-Driven Dev: Operating an Agentic Delivery Line",
          videoUrl: "https://www.youtube.com/watch?v=Zo4hSRXD1Ww",
          durationMins: 40,
          digestMins: 3,
          signalScore: 98,
          tldr: isZh
            ? "Software Factory（軟體工廠）不是放任 AI 亂寫 code，而是由人類牢牢守住「Gate 1 規格審查」與「Gate 2 實機驗收」兩道大門，中間用獨立分支、自動化測試、跨模型 Code Review 與證據包（Evidence Packet）穩定交付。"
            : "A Software Factory is NOT autonomous YOLO coding: humans own Gate 1 (Spec/Ticket approval) and Gate 2 (Live Preview Acceptance), while agents run isolated branches with TDD, cross-model review, and verifiable evidence packets.",
          keyTakeaways: isZh
            ? [
                "Spec-Driven Development（規格驅動開發）：先寫清楚目標、非目標、邊界條件與驗證方式，再讓 Agent 實作 — 規格模糊是 AI 寫出垃圾扣的頭號元兇。",
                "兩道人類閘門（Two Human Gates）：Gate 1 審 Spec / Ticket（標記 `ready-for-agent`）；Gate 2 親自照 2 分鐘試用腳本驗收 Preview 與截圖證據後才 Merge。",
                "跨模型審查（Author ≠ Reviewer）：寫扣的 Agent 絕不自己審自己，改由不同模型對照 Acceptance Criteria 逐條抓 Bug 並附上指令輸出證據。",
              ]
            : [
                "Spec-Driven Dev: explicit goals, non-goals, and verify criteria come BEFORE coding — vague prompts cause 90% of AI regressions.",
                "Two Human Gates: humans approve Gate 1 (Spec/Ticket) and Gate 2 (Live Acceptance Packet) — unattended agents never merge or deploy blindly.",
                "Cross-Model Review (Author != Reviewer): a separate model verifies diffs line-by-line against acceptance criteria and command evidence.",
              ],
          mentalModel: isZh
            ? "工程師的新槓桿不是打字速度，而是「把模糊需求變成可驗證規格 + 建立自動防呆產線」的能力。"
            : "Your leverage isn't typing speed; it's turning ambiguous needs into airtight specs and automated verification pipelines.",
          mermaidDiagram:
            "flowchart LR\n  G1[Gate 1: Human Approves Spec] --> Build[Isolated Branch + TDD Build]\n  Build --> Rev[CI + Cross-Model Review]\n  Rev --> Packet[Acceptance Packet: Preview + Evidence]\n  Packet --> G2[Gate 2: Human Accepts & Deploys]",
          quizzes: [
            {
              id: "q-hot-factory",
              prompt: isZh
                ? "在 Software Factory 模式裡，為什麼規定「寫扣的 Agent 不能自己當 Reviewer，且人類必須把關 Gate 1 與 Gate 2」？"
                : "In a Software Factory workflow, why enforce Author != Reviewer and keep humans on Gate 1 & Gate 2?",
              options: isZh
                ? [
                    "為了刻意拖慢開發進度",
                    "防止單一模型陷入同一個盲點、避免規格跑偏或未驗證的改動直接上線傷及用戶",
                    "因為 GitHub 不允許同一個帳號開 PR",
                  ]
                : [
                    "To artificially slow down releases",
                    "To break single-model blind spots, prevent spec drift, and guarantee no unverified code reaches production users",
                    "Because GitHub blocks single-author PRs",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "自動化負責高頻實作與測試，跨模型審查抓盲點，人類負責產品意圖與最終上線責任 — 這才是真正可信的 AI 工程團隊做法。"
                : "Automation scales implementation and checks, cross-model review catches blind spots, and humans retain product intent and production accountability.",
              xp_reward: 65,
            },
          ],
        },
        {
          id: "hot-context-eng-rlvr-skills",
          stageNumber: 3,
          title: isZh
            ? "🔥 Context Engineering, RLVR & Agent Skills：取代 Prompt Engineering 的三大新基石"
            : "🔥 Context Engineering, RLVR & Agent Skills: Beyond Prompt Engineering",
          videoUrl: "https://www.youtube.com/watch?v=7xTGNNLPyMI",
          durationMins: 30,
          digestMins: 3,
          signalScore: 97,
          tldr: isZh
            ? "2026 年沒有工程師在背「神奇咒語」了：真正核心變成 Context Engineering（決定每一輪放進什麼精準資訊）、RLVR（用測試/編譯器當獎勵）與 Agent Skills（可跨工具複用的標準作業程序）。"
            : "Prompt tricks are dead; modern AI engineering centers on Context Engineering (curating exact working memory per turn), RLVR (verifiable test/compiler rewards), and portable Agent Skills.",
          keyTakeaways: isZh
            ? [
                "Context Engineering（上下文工程）：把 Context Window 當成稀缺 RAM 管理 — 精簡常駐規則（Progressive Disclosure）、適時 Compaction 壓縮、精準檢索而非整庫亂塞。",
                "Agent Skills（`SKILL.md`）：把重複工程流程（如 TDD、Code Review、PR 拆解）寫成結構化按需載入模組，避免每次對話重新教 AI。",
                "RLVR（Verifiable Rewards）：凡是有客觀驗證器（單元測試、型別檢查、SQL 執行結果）的領域，AI 進步速度是指數級的 — 所以幫程式碼補好測試就是最強的 AI 加速器！",
              ]
            : [
                "Context Engineering treats the Context Window as scarce RAM: progressive disclosure, timely compaction, and surgical retrieval beat dumping whole repos.",
                "Agent Skills (`SKILL.md`) package repeatable engineering SOPs on demand across Claude, Codex, and Antigravity without bloating every prompt.",
                "RLVR proves AI compounds fastest wherever deterministic verifiers exist — writing great automated tests directly supercharges your AI agents.",
              ],
          mentalModel: isZh
            ? "好 Prompt 只能贏一次對話；好的 Context Engineering + Skills + 自動測試，能讓你每一個專案天天複利加速。"
            : "A clever prompt helps one chat; Context Engineering + Skills + fast tests compound across every repo every day.",
          mermaidDiagram:
            "flowchart LR\n  RAM[Context Engineering: Curated RAM] --> Agent[Reasoning Model]\n  Skills[On-Demand SKILL.md SOPs] --> Agent\n  Agent --> Verifier[Deterministic Verifier: Tests / tsc / clippy] -->|RLVR Signal| Fix[Self-Correct & Ship]",
          quizzes: [
            {
              id: "q-hot-context",
              prompt: isZh
                ? "為什麼說「Context Engineering」正在取代早期的「Prompt Engineering」？"
                : "Why is 'Context Engineering' replacing early 'Prompt Engineering'?",
              options: isZh
                ? [
                    "因為模型不再接受文字輸入",
                    "因為單靠措辭技巧不夠，決定 Agent 成敗的是系統性地管理每一輪進入 Context 的檔案、工具結果、記憶壓縮與按需技能（Progressive Disclosure）",
                    "因為 Context Window 越小越好且不能放程式碼",
                  ]
                : [
                    "Because models no longer accept text",
                    "Because phrasing tricks aren't enough — reliability depends on systematically curating retrieved files, tool outputs, compaction, and on-demand skills per turn",
                    "Because code should never enter the context window",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "給對的資訊、清掉雜訊、設計好工具回饋與驗證器，遠比寫一段華麗咒語有效十倍。"
                : "Curating exact signal, compacting noise, and pairing crisp tool feedback with verifiers beats prompt wordsmithing by an order of magnitude.",
              xp_reward: 65,
            },
          ],
        },
      ],
    },
    {
      id: "yt-andrej-karpathy",
      name: "Andrej Karpathy",
      handle: "@AndrejKarpathy",
      channelUrl: "https://www.youtube.com/@AndrejKarpathy/videos",
      track: "ai_engineering",
      tags: ["LLMs", "GPT", "RLVR", "LLM OS"],
      tagline: isZh
        ? "從零拆解 LLM 底層原理（前 OpenAI / Tesla AI 總監）— 2～3.5 小時硬核長片濃縮成 3 分鐘闖關"
        : "First-principles LLM deep dives (ex-OpenAI / Tesla AI) — 1h–3.5h lectures distilled into 3-min playable stages",
      avgSignal: 98,
      blockedCount: 0,
      stages: [
        {
          id: "karpathy-deep-dive-llms",
          stageNumber: 1,
          title: isZh
            ? "Deep Dive into LLMs like ChatGPT（3.5 小時濃縮精華）"
            : "Deep Dive into LLMs like ChatGPT (3.5h Distilled)",
          videoUrl: "https://www.youtube.com/watch?v=7xTGNNLPyMI",
          durationMins: 211,
          digestMins: 3,
          signalScore: 99,
          tldr: isZh
            ? "完整串起現代 LLM 的三階段訓練管線：Pretraining（壓縮網路知識）→ SFT（學會對話格式）→ RL / RLVR（在可驗證任務裡自我探索推理鏈）。"
            : "End-to-end map of modern LLM training: Pretraining (internet compression) -> SFT (assistant style) -> RL / RLVR (self-discovered reasoning on verifiable tasks).",
          keyTakeaways: isZh
            ? [
                "Pretraining 產生的 Base Model 只是「網路文件補全器」，不是助理；它把數 TB 網頁壓縮進神經網路權重（有損壓縮）。",
                "Tokenization（BPE）解釋了為什麼 LLM 數錯草莓有幾個 r、算術或反轉字串常出錯 — 模型看到的不是字母，而是 Token ID。",
                "幻覺（Hallucination）不是 bug，而是模型在權重知識邊界外硬猜下一個 token 的必然結果；解法是 Tool Use（搜尋/程式執行）＋訓練模型承認「我不知道」。",
                "RLVR（Reinforcement Learning with Verifiable Rewards，如數學與寫程式跑測試）讓模型真正湧現「思考鏈與自我糾錯」，不像傳統 RLHF 容易被獎勵模型鑽漏洞（Reward Hacking）。",
                "Context Window 就像作業系統的工作記憶體（RAM），而模型權重像模糊的長期記憶；把精準資料放進 Context（RAG / 檔案原文）永遠比靠背誦可靠。",
              ]
            : [
                "Pretraining produces a Base Model (an internet document simulator, not an assistant) via lossy compression of terabytes of web text into weights.",
                "BPE Tokenization explains why LLMs miscount letters ('strawberry') or fail character-level tasks: the network operates on subword token IDs, not characters.",
                "Hallucinations are an inherent consequence of predicting plausible next tokens past knowledge boundaries; mitigate with tool use (search/code execution) and refusal calibration.",
                "RLVR (RL with Verifiable Rewards on math/code unit tests) unlocks genuine chain-of-thought reasoning without suffering from RLHF reward-model hacking.",
                "Treat the Context Window as working RAM and model weights as hazy long-term memory: placing exact source context in-window beats relying on parametric recall.",
              ],
          mentalModel: isZh
            ? "把 LLM 訓練想成三道工序：Pretraining 灌入知識、SFT 教會說話禮儀、RLVR 讓它在有標準答案（如 unit tests）的考場裡反覆刷題長出推理能力。"
            : "Three-stage pipeline: Pretraining builds hazy world knowledge, SFT teaches assistant format, and RLVR builds real problem-solving by practicing against verifiable checks (tests/math).",
          mermaidDiagram:
            "flowchart LR\n  Web[Internet Corpus] --> Pre[1. Pretraining: Base Model]\n  Pre --> SFT[2. Supervised Fine-Tuning]\n  SFT --> RLVR[3. RLVR: Verifiable Math & Code Tests]\n  RLVR --> Prod[Reasoning Assistant + Tools]",
          quizzes: [
            {
              id: "q-karpathy-1a",
              prompt: isZh
                ? "為什麼 RLVR（可驗證獎勵強化學習）在寫程式與數學任務上比純 RLHF 更能練出穩定推理能力？"
                : "Why does RLVR (RL with Verifiable Rewards) beat pure RLHF for building reliable coding/math reasoning?",
              options: isZh
                ? [
                    "因為 RLVR 不需要 Tokenization",
                    "因為單元測試或數學解答提供客觀驗證訊號，不容易被模型鑽獎勵模型漏洞（Reward Hacking）",
                    "因為 RLVR 只訓練模型 10 分鐘",
                  ]
                : [
                    "Because RLVR removes the need for BPE tokenization",
                    "Because unit tests / exact answers provide objective ground truth that cannot be reward-hacked like a learned reward model",
                    "Because RLVR skips pretraining altogether",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "RLHF 依賴另一個神經網路（Reward Model）打分，刷太久會被鑽漏洞；RLVR 用編譯器、單元測試或數學驗證器當裁判，模型只能靠真正學會拆解與驗算拿分。"
                : "Learned RLHF reward models get gamed over long optimization; deterministic verifiers (compilers, tests, math checkers) force genuine reasoning and self-correction.",
              xp_reward: 60,
            },
            {
              id: "q-karpathy-1b",
              prompt: isZh
                ? "Karpathy 建議在真實工程系統裡，如何最有效降低 LLM 幻覺？"
                : "In production engineering, what is Karpathy's primary recipe for reducing LLM hallucinations?",
              options: isZh
                ? [
                    "把 Temperature 調到 2.0 讓回答更有創意",
                    "不要只靠權重背誦：把精準資料放進 Context Window（RAG）並接上搜尋 / 程式執行等驗證工具",
                    "把 Prompt 重複貼上三次",
                  ]
                : [
                    "Raise sampling temperature to 2.0",
                    "Ground answers in the Context Window (exact docs/code) and give the model verifiable tools (search, code runner)",
                    "Repeat the system prompt three times",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "權重是有損壓縮的記憶，Context Window 才是精準工作記憶體；結合 RAG 與工具執行結果才能把幻覺降到最低。"
                : "Weights are lossy memory while the context window is working RAM; grounding with retrieved evidence plus tool execution eliminates guessing.",
              xp_reward: 60,
            },
          ],
        },
        {
          id: "karpathy-build-gpt",
          stageNumber: 2,
          title: isZh
            ? "Let's build GPT: from scratch, in code（2 小時手刻架構精華）"
            : "Let's build GPT: from scratch, in code (2h Architecture Distilled)",
          videoUrl: "https://www.youtube.com/watch?v=kCc8FmEb1nY",
          durationMins: 116,
          digestMins: 3,
          signalScore: 98,
          tldr: isZh
            ? "用不到 200 行 PyTorch 從 Bigram 一路進化到完整 Decoder-Only Transformer，拆解 Self-Attention（Q/K/V）、Causal Mask、殘差連接與 LayerNorm。"
            : "Evolution from a simple Bigram model to a full Decoder-only Transformer in ~200 lines: Q/K/V Self-Attention, Causal Masking, Residual Highways, and LayerNorm.",
          keyTakeaways: isZh
            ? [
                "Self-Attention 的本質是「資料相依的加權平均」：每個 token 廣播 Key（我有什麼）、發出 Query（我在找什麼），點積決定把多少 Value 聚合進來。",
                "Causal Mask（下三角遮罩）確保位置 t 的 token 只能看到 <= t 的過去資訊，絕不偷看未來，讓整條序列能平行訓練。",
                "除以 sqrt(d_k) 不是魔術數字 — 沒縮放的話點積變異數會爆炸，Softmax 會瞬間飽和成 one-hot，梯度消失。",
                "Multi-Head Attention 讓模型同時建立多條溝通通道（語法、指代、程式碼括號配對），再用 Feed-Forward 讓每個 token 各自「消化剛收到的情報」。",
                "Residual Connection（殘差跳接）給梯度開了一條直達底層的高速公路，深層網路才訓練得動。",
              ]
            : [
                "Self-Attention is data-dependent weighted averaging: each token emits a Key (what I hold) and Query (what I need); dot-product affinity weights which Values get merged.",
                "The lower-triangular Causal Mask guarantees token t only attends to <= t, enabling fully parallel training over entire sequences.",
                "Scaling by 1/sqrt(d_k) keeps dot-product variance ~1 so Softmax doesn't collapse into sharp one-hot spikes that kill gradients.",
                "Multi-Head Attention creates parallel communication channels, followed by per-token MLP layers to compute on the gathered context.",
                "Residual connections provide an unimpeded gradient highway during backpropagation, enabling deep Transformer stacks to train stably.",
              ],
          mentalModel: isZh
            ? "Attention 是「Token 之間的溝通會議」，MLP 是「開完會各自回座位思考」，Residual 是「確保誤差訊號無損傳回每一層的高速公路」。"
            : "Attention is the communication round between tokens; the MLP is per-token thinking time; residuals are the gradient highway.",
          mermaidDiagram:
            "flowchart TD\n  Tok[Token + Pos Embedding] --> LN1[LayerNorm]\n  LN1 --> MHA[Causal Multi-Head Self-Attention]\n  MHA --> Add1((+ Residual))\n  Tok --> Add1\n  Add1 --> LN2[LayerNorm]\n  LN2 --> MLP[Position-wise FFN]\n  MLP --> Add2((+ Residual))\n  Add1 --> Add2 --> Logits[Next-Token Logits]",
          quizzes: [
            {
              id: "q-karpathy-2a",
              prompt: isZh
                ? "在 Scaled Dot-Product Attention 裡，為什麼 Q·K^T 必須除以 sqrt(head_dim)？"
                : "Why must Q·K^T be scaled by 1/sqrt(head_dim) before Softmax?",
              options: isZh
                ? [
                    "為了減少 GPU 記憶體用量",
                    "防止點積數值隨維度變大而爆炸，避免 Softmax 飽和成單一尖峰導致梯度消失",
                    "為了讓注意力矩陣變成下三角矩陣",
                  ]
                : [
                    "To halve GPU VRAM usage",
                    "To control variance so Softmax doesn't saturate into near one-hot peaks and kill gradients",
                    "To enforce causal masking",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "若 Q、K 元素為單位變異數，點積變異數會放大 head_dim 倍；不除 sqrt(d_k) 會讓 Softmax 幾乎只看單一 token，訓練初期就會卡死。"
                : "Without scaling, dot-product variance grows linearly with head_dim, pushing Softmax into extreme saturation where gradients vanish.",
              xp_reward: 65,
            },
          ],
        },
        {
          id: "karpathy-intro-llm",
          stageNumber: 3,
          title: isZh
            ? "Intro to Large Language Models（1 小時 LLM OS 心智模型）"
            : "Intro to Large Language Models (1h LLM OS Mental Model)",
          videoUrl: "https://www.youtube.com/watch?v=zjkBMFhNj_g",
          durationMins: 60,
          digestMins: 3,
          signalScore: 96,
          tldr: isZh
            ? "把整個 AI Agent 生態系類比為新一代作業系統（LLM OS），並剖析 Prompt Injection、Jailbreak 與資料投毒等真實資安威脅。"
            : "Frames AI systems as an emerging Operating System (LLM OS) and breaks down real security threats: Prompt Injection, Jailbreaks, and Data Poisoning.",
          keyTakeaways: isZh
            ? [
                "LLM OS 類比：LLM = CPU、Context Window = RAM、RAG / Vector DB = 硬碟、瀏覽器/終端機/MCP = 系統呼叫（Syscalls）。",
                "一個開源權重模型其實只有兩個檔案：巨大的參數檔（~140GB）＋幾百行推論程式碼（run.c），完全沒有神秘黑盒。",
                "Prompt Injection 是 AI 時代的 SQL Injection：絕不能把不受信任的網頁/文件內容直接與高權限工具指令混在一起執行。",
              ]
            : [
                "LLM OS analogy: LLM = CPU, Context Window = RAM, RAG/Files = Disk, Browser/CLI/MCP tools = OS Syscalls.",
                "A standalone open-weight LLM is just two files: a static parameter binary plus a few hundred lines of inference code.",
                "Prompt Injection is the SQL Injection of the AI era: untrusted retrieved text must never have unguarded authority over privileged tool calls.",
              ],
          mentalModel: isZh
            ? "設計 AI 系統就像設計作業系統：嚴格隔離「不受信任輸入（User/Web Data）」與「特權工具呼叫（Kernel Syscalls）」。"
            : "Design AI apps like an OS kernel: strictly isolate untrusted external data from privileged tool syscalls.",
          mermaidDiagram:
            "flowchart LR\n  Disk[(Disk: Files / RAG)] <--> CPU[LLM Core = CPU]\n  RAM[Context Window = RAM] <--> CPU\n  CPU <--> Tools[Tools / MCP / Shell = Syscalls]",
          quizzes: [
            {
              id: "q-karpathy-3a",
              prompt: isZh
                ? "在 Karpathy 的 LLM OS 類比中，Context Window 對應到傳統電腦的哪個元件？"
                : "In Karpathy's LLM OS analogy, what traditional computer component corresponds to the Context Window?",
              options: isZh
                ? ["硬碟（Disk Storage）", "記憶體（RAM / Working Memory）", "網路卡（NIC）"]
                : ["Hard Disk Storage", "RAM (Working Memory)", "Network Interface Card"],
              correct_index: 1,
              explanation: isZh
                ? "Context Window 容量有限但存取精準、隨取隨用，就像作業系統的 RAM；把精準資料從硬碟（RAG/檔案）頁入 RAM 才是高效架構。"
                : "The Context Window is finite, fast working memory (RAM); RAG and tools page relevant information in from external storage.",
              xp_reward: 50,
            },
          ],
        },
      ],
    },
    {
      id: "yt-ai-engineer",
      name: "AI Engineer",
      handle: "@aiDotEngineer",
      channelUrl: "https://www.youtube.com/@aiDotEngineer/videos",
      track: "ai_engineering",
      tags: ["Agent Harness", "AGENTS.md", "MCP"],
      tagline: isZh
        ? "你追蹤的 @aiDotEngineer 兩場 1 小時實戰工作坊：從零手刻 Coding Agent Harness 與 150 萬行 Codebase 閉環"
        : "Two 1h+ production workshops from @aiDotEngineer: Coding Agent Harnesses (IBM) & Closing the Agentic Loop (Kent C. Dodds)",
      avgSignal: 96,
      blockedCount: 0,
      stages: [
        {
          id: "aie-agent-harness",
          stageNumber: 1,
          title: isZh
            ? "Build a Coding Agent Harness From an Empty Loop — Tejas Kumar, IBM（1 小時精華）"
            : "Build a Coding Agent Harness From an Empty Loop — Tejas Kumar, IBM (1h Distilled)",
          videoUrl: "https://www.youtube.com/watch?v=hUCn9ZnXujQ",
          durationMins: 61,
          digestMins: 3,
          signalScore: 96,
          tldr: isZh
            ? "空對話迴圈不是 Agent — 真正讓 Coding Agent 能上線的是外層 Harness：Tool Registry、權限閘門、Token 預算、Context 壓縮快取與任務階段切分。"
            : "An empty LLM loop isn't a real coding agent until wrapped in a domain harness: Tool Registry, permission gates, usage budgets, prompt caching/compaction, and phased subagents.",
          keyTakeaways: isZh
            ? [
                "沒有 Harness 會怎麼爆？無上限迴圈燒光預算、未受控的檔案/指令執行、以及 Context 膨脹導致品質驟降。",
                "核心架構五件套：Tool Registry（工具註冊表）＋ Permission Gates（危險動作審批）＋ Usage Budgets（Token/步驟上限）＋ Context Compaction（摘要壓縮）＋ Prompt Caching。",
                "長任務必拆 Phases 與 Subagents：把探索、規劃、實作切開，主 Context 才不會被中間日誌塞爆。",
                "同一套 Harness 換上本地模型（如 IBM Granite / Ollama）或瀏覽器工具依然能跑 — 可複用的是 Harness 骨架，客製化的是領域工具與評測。",
              ]
            : [
                "Without a harness, raw loops fail via runaway token spend, unguarded shell/file mutations, and context rot.",
                "Five core harness layers: Tool Registry, Permission Gates, Usage Budgets, Prompt Caching, and Context Compaction.",
                "Long-horizon tasks require explicit Phases and Subagents so exploration logs don't pollute the main implementation context.",
                "The harness skeleton is reusable across cloud models, local models (IBM Granite / Ollama), and browser tools; domain value lives in tools + evals.",
              ],
          mentalModel: isZh
            ? "LLM 只是引擎，Harness 才是煞車、方向盤、油量表與安全氣囊 — 決定能不能真的上路。"
            : "The LLM is just the engine; the Harness provides brakes (permissions), fuel gauge (budgets), and steering (phases/compaction).",
          mermaidDiagram:
            "flowchart LR\n  Loop[Empty Conversation Loop] --> Reg[Tool Registry + Permission Gate]\n  Reg --> Budget[Token Budget + Prompt Cache]\n  Budget --> Compact[Context Compaction + Subagent Phases]\n  Compact --> Eval[Domain Evals]",
          quizzes: [
            {
              id: "q-aie-harness-1",
              prompt: isZh
                ? "根據 Tejas Kumar 的工作坊，為什麼超過一個對話輪次的長任務需要「Phases + Context Compaction」？"
                : "In Tejas Kumar's harness workshop, why do long tasks require Phases and Context Compaction?",
              options: isZh
                ? [
                    "因為模型不支援 JSON 工具呼叫",
                    "避免探索過程的大量工具輸出把 Context 塞爆、拉高未命中快取成本並降低推理準確率",
                    "因為本地模型不能讀檔案",
                  ]
                : [
                    "Because LLMs cannot parse JSON tool schemas",
                    "To prevent verbose exploration logs from bloating context, breaking cache economics, and degrading reasoning accuracy",
                    "Because local models cannot read files",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "未壓縮的長歷程會同時拉高費用（未命中快取）並稀釋模型注意力；拆階段＋壓縮＋快取是生產級 Agent Harness 的關鍵。"
                : "Unbounded context inflates uncached token costs and degrades attention; phased subagents + compaction keep signal density high.",
              xp_reward: 60,
            },
          ],
        },
        {
          id: "aie-closing-loop",
          stageNumber: 2,
          title: isZh
            ? "Closing the Agentic Loop — Kent C. Dodds（1 小時管理 150 萬行 Codebase 精華）"
            : "Closing the Agentic Loop — Kent C. Dodds (1h · 1.5M LOC Codebase Distilled)",
          videoUrl: "https://www.youtube.com/watch?v=Zo4hSRXD1Ww",
          durationMins: 63,
          digestMins: 3,
          signalScore: 97,
          tldr: isZh
            ? "Kent C. Dodds 公開用 Coding Agents 維運 150 萬行專案的完整閉環：精簡 AGENTS.md、ADR 決策紀錄、可重用元件地圖、PR 合約、確定性驗證迴圈與 Friction Log 持續進化。"
            : "How Kent C. Dodds runs a 1.5M-LOC codebase with coding agents: small AGENTS.md, ADRs, primitive maps, PR contracts, deterministic ship checks, friction logs, and feature flags.",
          keyTakeaways: isZh
            ? [
                "AGENTS.md 必須保持短小精悍（Progressive Disclosure）：只放常駐鐵律，細節放按需參考文件與 ADR，避免每次開工塞爆 Context。",
                "先畫「可重用元件地圖（Map of Primitives）」與系統圖，Agent 才不會每次都重複造輪子或寫出縫合怪。",
                "把意圖與驗證寫死在 PR Template + Deterministic Ship PR Loop（型別、測試、Lint、風險分級 Merge Policy），讓人類專注在產品決策。",
                "建立 Friction Log（摩擦日誌）：只要 Agent 在哪裡卡關或犯錯，就反饋回工具/文件/規則，加上 Feature Flags 與可回滾備份形成完整閉環。",
              ]
            : [
                "Keep AGENTS.md concise with progressive disclosure: always-loaded rules stay tiny while detailed ADRs and docs load on demand.",
                "Maintain an explicit map of reusable primitives and system diagrams so agents reuse existing abstractions instead of duplicating code.",
                "Use PR contracts + a deterministic Ship PR loop (tests, typechecks, risk-based merge gates) to keep intent and verification explicit.",
                "Capture agent mistakes in a Friction Log to harden rules/tools, backed by feature flags and tested recovery in production.",
              ],
          mentalModel: isZh
            ? "人類不再逐行手寫樣板，而是經營「規格 + 確定性檢查 + 摩擦日誌」的飛輪，讓系統每週越來越穩。"
            : "Humans shift from typing boilerplate to operating a compounding flywheel: concise rules -> deterministic checks -> friction log -> safer deploys.",
          mermaidDiagram:
            "flowchart LR\n  Rules[Small AGENTS.md + ADRs] --> Agent[Coding Agent + Primitive Map]\n  Agent --> PR[PR Contract + Deterministic Checks]\n  PR --> Prod[Feature Flags + Tested Recovery]\n  Prod --> Friction[Friction Log] --> Rules",
          quizzes: [
            {
              id: "q-aie-kent-1",
              prompt: isZh
                ? "Kent C. Dodds 為什麼特別強調「Keeping AGENTS.md small」並搭配 Friction Log？"
                : "Why does Kent C. Dodds emphasize keeping AGENTS.md small alongside a Friction Log?",
              options: isZh
                ? [
                    "因為 Git 無法提交超過 100 行的 Markdown",
                    "保護 Context 訊噪比（避免無關規則稀釋注意力），並只把真實發生過的卡關透過 Friction Log 沉澱成規則或檢查",
                    "因為 Agent 不需要知道架構決策",
                  ]
                : [
                    "Because Git rejects Markdown files over 100 lines",
                    "To protect context signal-to-noise (progressive disclosure) while turning real recurring failures from the Friction Log into durable checks",
                    "Because agents should ignore architecture decisions",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "把所有規則硬塞進單一超大檔案反而讓 Agent 失焦；精簡常駐規則＋按需載入 ADR＋用 Friction Log 迭代才是長久之道。"
                : "Bloated instruction files dilute attention; concise core rules + on-demand ADRs + friction-log feedback loops scale cleanly to 1.5M LOC.",
              xp_reward: 60,
            },
          ],
        },
      ],
    },
    {
      id: "yt-cs-dojo",
      name: "CS Dojo",
      handle: "@CSDojo",
      channelUrl: "https://www.youtube.com/@CSDojo/videos",
      track: "ai_engineering",
      tags: ["Multi-Agent", "Orchestration", "Evals"],
      tagline: isZh
        ? "你貼的指定實戰片：研究實證的 7 種 Multi-Agent 編排模式（含何時不要亂開多 Agent）"
        : "Your bookmarked video: 7 research-backed multi-agent orchestration patterns & when coordination tax hurts",
      avgSignal: 96,
      blockedCount: 0,
      stages: [
        {
          id: "csdojo-7-agent-patterns",
          stageNumber: 1,
          title: isZh
            ? "7 Agent Orchestration Patterns Backed by Research（14 分鐘精華）"
            : "7 Agent Orchestration Patterns Backed by Research (14m Distilled)",
          videoUrl: "https://www.youtube.com/watch?v=IA6tr2Vq-3s&t=192s",
          durationMins: 14,
          digestMins: 3,
          signalScore: 96,
          tldr: isZh
            ? "盲目開一群 Agent 反而更慢更爛（Coordination Tax / Middle-Manager Tax）；這 7 個有論文與實測支撐的模式告訴你何時該拆 Builder/Verifier、平行軌道與自動化 Best-of-N。"
            : "Blindly spawning agent swarms fails from coordination & middle-manager tax. Master the 7 research-backed patterns: Builder/Verifier, Parallel Lanes, Best-of-N Evals, Model Council, Specialist Reviewers, Verbatim Handoffs, and Super-Team Loop.",
          keyTakeaways: isZh
            ? [
                "Multi-Agent Coordination Tax（協作稅）：多加一個 Coordinator 層轉述需求，不只花更多 Token，還會造成資訊失真（Middle-Manager Tax）。",
                "Pattern 1 & 2（最高 CP 值）：「Builder 與 Verifier 分離」（寫扣跟驗收絕不用同一個盲點）＋「切分無重疊寫入範圍的 Parallel Lanes」。",
                "Pattern 3 & 4（追求極致品質）：「Best of N + 自動化 Eval 裁判」選最優解，以及「Council of Models」跨模型互審抓單一模型盲區。",
                "Pattern 5 & 6（避開傳話失真）：用專科 Reviewer（安全 / 效能 / 測試）取代萬能審核員，且必須 **Pass Instructions Verbatim（原文直傳需求）**，絕不讓中階 Agent 亂改寫原始規格！",
                "Pattern 7（Super Team Agent Loop）：把上述模式依任務風險動態組合，高風險才啟動多模型＋專科審查，低風險直接單線快速交付。",
              ]
            : [
                "Multi-agent Coordination Tax: extra manager layers inflate token cost and introduce lossy paraphrasing (the middle-manager tax).",
                "Patterns 1 & 2 (highest ROI): Separate Builder & Verifier (never grade your own homework) + Parallel Lanes with non-overlapping write scopes.",
                "Patterns 3 & 4 (hard problems): Best-of-N judged by automated evals + Council of Models to catch single-model blind spots.",
                "Patterns 5 & 6 (prevent drift): Specialist Reviewers (security/perf/tests) + Pass Instructions Verbatim instead of letting a coordinator paraphrase specs.",
                "Pattern 7 (Super Team Loop): combine patterns selectively using a decision flowchart rather than defaulting to heavy swarms.",
              ],
          mentalModel: isZh
            ? "多 Agent 不是人海戰術：關鍵在「獨立驗收（Verifier）」＋「原文直傳規格（Verbatim）」＋「不撞檔平行軌道」。"
            : "Multi-agent quality comes from independent verification, verbatim spec passing, and non-overlapping parallel lanes — not extra manager bots.",
          mermaidDiagram:
            "flowchart TD\n  Spec[Verbatim User Spec] --> Lanes[Parallel Lanes: Non-Overlapping Scopes]\n  Lanes --> Build[Builder Agents]\n  Build --> Verify[Independent Verifier + Automated Evals]\n  Verify -->|High Risk| Council[Council of Models / Specialist Reviewers]\n  Verify -->|Pass| Ship[Merge & Ship]",
          quizzes: [
            {
              id: "q-csdojo-1",
              prompt: isZh
                ? "在多 Agent 系統中，為什麼 Pattern 6 特別要求「Pass instructions verbatim（原文直傳指令）」？"
                : "Why does Pattern 6 insist on 'Pass instructions verbatim' in multi-agent orchestration?",
              options: isZh
                ? [
                    "因為模型看不懂英文摘要",
                    "避免中階 Coordinator 轉述時遺漏關鍵限制條件（Middle-Manager Tax），導致下游實作偏離原需求",
                    "為了讓每個 Agent 重複做同一件事",
                  ]
                : [
                    "Because worker models cannot read summaries",
                    "To eliminate the middle-manager tax where coordinator paraphrasing silently drops critical constraints from the original spec",
                    "To force every agent to run sequentially",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "層層轉述像傳話遊戲，邊界條件與驗收標準最容易被摘要掉；把原始規格原封不動傳給執行與驗收 Agent 才能守住精準度。"
                : "Telephone-game summarization drops edge cases and acceptance criteria; verbatim forwarding keeps builders and verifiers aligned to ground truth.",
              xp_reward: 65,
            },
          ],
        },
      ],
    },
    {
      id: "yt-ibm-technology",
      name: "IBM Technology",
      handle: "@IBMTechnology",
      channelUrl: "https://www.youtube.com/@IBMTechnology/videos",
      track: "networking_it",
      tags: ["Sandboxes", "Open-Shell", "Agent Infra"],
      tagline: isZh
        ? "你追蹤的 @IBMTechnology 真實字幕濃縮：AI Agent 安全沙盒（Open-Shell）與 4 大生產負載部署架構"
        : "Distilled directly from @IBMTechnology transcripts: AI Agent Security Sandboxes (Open-Shell) & 4-Workload Production Architecture",
      avgSignal: 96,
      blockedCount: 1,
      stages: [
        {
          id: "ibm-agent-sandboxes",
          stageNumber: 1,
          title: isZh
            ? "Why AI Agents Need Sandboxes for Security & Access Control（實片字幕精華）"
            : "Why AI Agents Need Sandboxes for Security & Access Control (Transcript Distilled)",
          videoUrl: "https://www.youtube.com/watch?v=iR4Cy-RURbo",
          durationMins: 6,
          digestMins: 2,
          signalScore: 96,
          tldr: isZh
            ? "當 Agent 能碰 Email、Jira、檔案與網路，一份藏了白字惡意指令的 PDF 就能觸發 Prompt Injection 外洩密鑰；IBM 拆解三層防禦：Default-Deny 沙盒、Supervisor 代理、與「佔位符密鑰替換」。"
            : "Agents touching email, Jira, files, and the web turn hidden PDF text into credential exfiltration. Defense requires 3 layers: Default-Deny Sandbox, Supervisor Policy Proxy, and Placeholder Secret Swapping.",
          keyTakeaways: isZh
            ? [
                "Default-Deny 策略沙盒：顯式白名單控管網路出口（Egress）、檔案權限與執行程序 — 沒允許的一律拒絕，惡意 curl 外傳直接被攔截。",
                "Agent 永遠不該看到真實密鑰（Placeholder Secret Injection）：只給 Agent 假的佔位符，真正送往已綁定網域（如公司 Jira）的瞬間才由代理層換入真 Token。",
                "跨網域防漏：就算 Prompt Injection 騙 Agent 把 Jira 佔位符貼到「白名單內的 GitHub」，代理層偵測到佔位符目標不符直接回 403 並記帳告警！",
                "Supervisor + Gateway 架構：Supervisor 作為受限子進程的強制代理，甚至可細到「允許 `gh` CLI 連 GitHub，但封鎖裸 `curl` / Python 腳本」。",
              ]
            : [
                "Default-Deny Sandbox: policy strictly gates network egress, filesystem, and process privileges — anything not explicitly allowed is blocked.",
                "Never put real secrets inside the agent: inject placeholders and swap real credentials at request time ONLY for the bound endpoint (e.g. Jira).",
                "Cross-endpoint exfiltration protection: if tricked into sending a Jira placeholder to an allowed GitHub repo, the proxy rejects with 403 and logs the mismatch.",
                "Supervisor + Gateway enforcement: policies can bind both binary AND destination (e.g., allow `gh` CLI to GitHub while blocking raw `curl`).",
              ],
          mentalModel: isZh
            ? "把 Agent 當成「聰明但可能被外部文件催眠的實習生」：給它門禁卡佔位符，真正的保險箱鑰匙只由門口的警衛（Supervisor Proxy）核對目的地後代刷。"
            : "Treat an AI agent as a capable intern reading untrusted mail: never hand over raw keys — let a policy proxy verify the exact destination and inject credentials at the boundary.",
          mermaidDiagram:
            "flowchart LR\n  Agent[Sandboxed Agent: Holds Placeholder Only] --> Sup[Supervisor Policy Proxy: Default-Deny]\n  Sup -->|Bound Endpoint: Jira| Jira[Swap Real Token -> 200 OK]\n  Sup -->|Unbound Endpoint: GitHub / Attacker| Deny[403 Blocked + Audit Log]",
          quizzes: [
            {
              id: "q-ibm-sandbox-1",
              prompt: isZh
                ? "在 Nvidia Open-Shell / IBM 介紹的沙盒架構中，就算攻擊者把 Prompt Injection 藏在 PDF 裡，騙 Agent 把 Jira Token 貼到白名單內的 GitHub Issue，為什麼密鑰還是不會外洩？"
                : "In the Open-Shell sandbox model, why can't a prompt-injected PDF exfiltrate your Jira token by making the agent post it to an allowlisted GitHub repo?",
              options: isZh
                ? [
                    "因為 Agent 無法讀取 PDF",
                    "因為 Agent 裡只有佔位符而非真密鑰，且 Supervisor Proxy 發現該佔位符被送往未綁定的目標網域時會直接回 403 攔截",
                    "因為 GitHub 會自動加密所有貼文",
                  ]
                : [
                    "Because agents cannot parse PDFs",
                    "Because the agent only holds a placeholder (never the real key), and the Supervisor Proxy rejects with 403 when a placeholder targets an unbound endpoint",
                    "Because GitHub blocks all POST requests",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "真正的憑證只存在於外部 Provider 並在出口代理層對綁定域名替換；送錯地方既沒有真 Key 可漏，還會立刻觸發 403 異常記錄。"
                : "Real credentials stay outside the sandbox and are only swapped for their bound destination; mismatched requests return 403 and trigger an audit alert.",
              xp_reward: 65,
            },
          ],
        },
        {
          id: "ibm-agent-arch",
          stageNumber: 2,
          title: isZh
            ? "AI Agent Architecture: Where Does Your Agent Actually Run?（4 大負載架構精華）"
            : "AI Agent Architecture: Where Does Your Agent Actually Run? (4 Workloads Distilled)",
          videoUrl: "https://www.youtube.com/watch?v=_iTbNy5aOR0",
          durationMins: 7,
          digestMins: 2,
          signalScore: 97,
          tldr: isZh
            ? "線上 AI Agent 不是單一服務，而是資源、擴展與安全特性完全不同的 4 種負載：Reasoning（GPU）、Agent Loop（便宜 CPU）、Action Plane（短命沙盒）、Persistent State（檢查點資料庫）。"
            : "A production AI agent is 4 distinct workloads with radically different scaling and security profiles: Reasoning Plane (GPU), Agent Loop (cheap CPU/HPA), Action Plane (ephemeral sandboxes), and Persistent Checkpoint State.",
          keyTakeaways: isZh
            ? [
                "1. Reasoning Plane（推論層）：GPU 與 KV Cache 記憶體密集（如 vLLM / API Provider），只負責前向推論產 Token。",
                "2. Agent Loop（編排迴圈）：本質是極輕量 `while` 迴圈，99% 時間在等網路回應 — 跑在便宜 CPU + HPA 水平擴展，**絕對不要跟 GPU 綁在一起白燒 GPU 錢！**",
                "3. Action Plane（工具執行層）：真正碰資料庫、Shell、HTTP 的高危區，必須用短命容器＋Default-Deny 網路＋最小權限 Service Account 隔離（絕不共用 Loop 憑證）。",
                "4. Persistent State（持久化狀態）：本機是記憶體陣列，上線必須在每次 Tool Call 前寫入 Checkpoint，重啟或失敗才接得回來。",
              ]
            : [
                "1. Reasoning Plane: GPU/VRAM-bound LLM inference (vLLM or API provider).",
                "2. Agent Loop: lightweight I/O-bound `while` loop sleeping 99% of the time — deploy statelessly on cheap CPU nodes with HPA, NEVER co-scheduled on expensive GPUs.",
                "3. Action Plane: security-critical tool execution in ephemeral sandboxes with egress allowlists and per-tool scoped service accounts.",
                "4. Persistent State: externalize conversation + task checkpoints before tool calls so restarts recover cleanly.",
              ],
          mentalModel: isZh
            ? "面試被問「怎麼部署 AI Agent」直接拆這 4 層：GPU 只做推論、CPU 跑迴圈、短命沙盒跑工具、DB 存 Checkpoint。"
            : "Interview answer for deploying AI agents: GPUs for inference, cheap CPUs for the loop, ephemeral sandboxes for tools, durable DB for checkpoints.",
          mermaidDiagram:
            "flowchart LR\n  Loop[2. Agent Loop: Cheap CPU + HPA] <--> GPU[1. Reasoning Plane: GPU / vLLM]\n  Loop <--> Action[3. Action Plane: Ephemeral Sandboxed Tools]\n  Loop <--> State[(4. Persistent Checkpoint DB)]",
          quizzes: [
            {
              id: "q-ibm-arch-1",
              prompt: isZh
                ? "為什麼 IBM 架構師強烈反對把「Agent Loop 程式碼」跟 LLM 模型一起部署在 GPU 節點上？"
                : "Why does IBM's production architecture warn against co-scheduling the Agent Loop on GPU nodes?",
              options: isZh
                ? [
                    "因為 GPU 不能執行 Python 或 TypeScript",
                    "因為 Agent Loop 99% 時間都在等網路 I/O 回應，放 GPU 節點等於用天價 GPU 算力在跑閒置的 while 迴圈",
                    "因為 GPU 節點不能連線到資料庫",
                  ]
                : [
                    "Because GPU nodes cannot execute Python",
                    "Because the Agent Loop spends ~99% of its time waiting on network I/O — co-scheduling wastes expensive GPU capacity on an idle while loop",
                    "Because GPU nodes lack database drivers",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "推論層是 GPU 密集，迴圈層是輕量網路等待；拆開部署讓迴圈層用廉價 CPU 彈性伸縮，成本與穩定度天差地遠。"
                : "Inference is GPU-bound while orchestration is I/O-bound; separating them lets cheap stateless CPU pods scale horizontally via HPA.",
              xp_reward: 60,
            },
          ],
        },
      ],
    },
    {
      id: "yt-cloudxberry",
      name: "Cloud X Berry",
      handle: "@TheCloudXBerry",
      channelUrl: "https://www.youtube.com/@TheCloudXBerry/videos",
      track: "software_dev",
      tags: ["System Design", "Go", "PostgreSQL"],
      tagline: isZh
        ? "你追蹤的 @TheCloudXBerry 硬核精華（已自動濾除工具盤點廢片）：Uber 等級系統設計、Go 後端生態與 4 小時 SQL 課"
        : "Your @TheCloudXBerry high-signal picks (tool listicles filtered out): Ride-Hailing System Design, Go Ecosystem & 4h SQL",
      avgSignal: 93,
      blockedCount: 1,
      stages: [
        {
          id: "cxb-system-design-ride",
          stageNumber: 1,
          title: isZh
            ? "System Design: 從零設計叫車系統（冪等性、Redis/PG 分層與 Outbox，23 分鐘精華）"
            : "System Design: Ride-Hailing Architecture from Scratch (23m Distilled)",
          videoUrl: "https://www.youtube.com/watch?v=lN-q_CaIWXc",
          durationMins: 23,
          digestMins: 3,
          signalScore: 94,
          tldr: isZh
            ? "不背名詞，用週五晚間叫車實例串起系統設計核心：API Gateway 重試與 Idempotency、行程狀態機、PostgreSQL 存帳務 vs Redis 存即時定位、行鎖解搶單競態、與 Transactional Outbox。"
            : "Walks through a busy Friday ride-hailing flow: API Gateway + idempotent retries, trip state machine, PostgreSQL (durable) vs Redis (ephemeral driver locations), row locking for race conditions, and Transactional Outbox.",
          keyTakeaways: isZh
            ? [
                "按資料生命週期選資料庫：訂單與帳務要強一致永久留存 → **PostgreSQL**；每 3 秒刷新一次的司機座標 → **Redis Geospatial**。",
                "網路會掉封包、用戶會連點：付款與建單 API 一定要有 **Idempotency Key** 確保重試不會重複扣款。",
                "兩位乘客同時搶同一位司機（Race Condition）：搜尋附近司機 ≠ 確認接單；用短交易＋DB Row Lock 鎖定狀態機，別只靠單純 Redis 鎖就以為萬無一失。",
                "雙寫難題（Dual-Write）：更新 DB 成功但推 Message Broker 失敗會資料錯亂 — 用 **Transactional Outbox Pattern** 在同一個 ACID 交易寫入事件表。",
              ]
            : [
                "Split storage by data lifetime: durable trips/payments in PostgreSQL; fast-changing driver GPS coordinates in Redis.",
                "Mobile networks drop responses: protect booking and payment endpoints with Idempotency Keys so client retries are safe.",
                "Solve driver double-booking race conditions by separating discovery from confirmation using short DB transactions + row locking (Redis locks alone aren't enough).",
                "Eliminate DB-vs-broker dual-write bugs using the Transactional Outbox Pattern + idempotent consumers.",
              ],
          mentalModel: isZh
            ? "系統設計不是堆砌元件清單，而是沿著「單一請求生命週期」逐一拆解：重試會不會重複扣款？兩個人同時搶怎麼辦？寫 DB 跟發事件會不會不一致？"
            : "Good system design traces one real request end-to-end and answers: safe retries? concurrent races? atomic state + events?",
          mermaidDiagram:
            "flowchart LR\n  App[Rider App + Idempotency Key] --> GW[API Gateway] --> Ride[Ride Service + State Machine]\n  Ride --> PG[(PostgreSQL: Row Lock + Outbox)]\n  Ride --> Redis[(Redis: Live Driver Radius)]\n  PG --> Broker[Message Broker]",
          quizzes: [
            {
              id: "q-cxb-sd-1",
              prompt: isZh
                ? "在叫車系統中，為什麼要將「訂單紀錄」與「司機每秒更新的 GPS 位置」拆開存放？"
                : "In a ride-hailing architecture, why separate trip records from real-time driver GPS coordinates?",
              options: isZh
                ? [
                    "因為 PostgreSQL 不能儲存經緯度數字",
                    "依資料生命週期與存取型態分層：訂單需要 ACID 持久保存（PostgreSQL），司機座標高頻覆寫且過期即廢（Redis 記憶體）",
                    "因為 Redis 的磁碟容量比 PostgreSQL 大",
                  ]
                : [
                    "Because PostgreSQL cannot store floating-point coordinates",
                    "Match storage to data lifetime: trips require ACID durability (PostgreSQL), while high-churn ephemeral GPS updates belong in in-memory Redis",
                    "Because Redis stores more disk data than PostgreSQL",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "把每秒百萬次變動的短命座標硬寫進硬碟關聯資料庫會直接打爆 I/O；分層儲存是所有高併發系統設計的第一課。"
                : "High-churn ephemeral GPS updates would overwhelm disk-backed ACID writes; separating durable state from ephemeral state keeps p99 latency low.",
              xp_reward: 55,
            },
          ],
        },
        {
          id: "cxb-go-ecosystem",
          stageNumber: 2,
          title: isZh
            ? "The Entire GO Ecosystem Explained（Go 後端全貌與並發實戰，22 分鐘精華）"
            : "The Entire GO Ecosystem Explained (22m Backend & Concurrency Distilled)",
          videoUrl: "https://www.youtube.com/watch?v=BixeBItsR6U",
          durationMins: 22,
          digestMins: 3,
          signalScore: 92,
          tldr: isZh
            ? "一次串起 Go 現代後端技術棧（對應你的 Boot.dev / CodingGopher 學習線）：標準庫 `net/http` & `context`、Gin/Chi/gRPC、Goroutines/Channels/Mutex、與內建 `pprof` 效能剖析。"
            : "Full map of the modern Go backend ecosystem: stdlib `net/http` + `context`, Gin/Chi/gRPC, goroutines/channels/mutexes, testing, and production profiling with `pprof`.",
          keyTakeaways: isZh
            ? [
                "Go 的殺手鐧不是框架，而是超強標準庫（`net/http`、`context.Context` 逾時/取消傳遞、單一靜態執行檔部署）。",
                "顯式錯誤處理（`if err != nil`）搭配 Interface 隱式實作，讓大型團隊程式碼極度好讀、不藏隱性例外。",
                "並發模型：輕量 Goroutines + Channels（傳遞所有權/管線）＋ Mutex（保護共享記憶體狀態），跑高併發 API 與雲端基礎設施極省記憶體。",
                "內建 `pprof` 剖析 CPU / Heap 記憶體與 Goroutine 洩漏，搭配結構化日誌與 OpenTelemetry 直接上生產。",
              ]
            : [
                "Go's superpower is its standard library (`net/http`, `context` cancellation/timeouts, single static binary deploys).",
                "Explicit `err != nil` handling + implicit interfaces keep large backend services predictable and easy to review.",
                "Concurrency: cheap goroutines + channels for orchestration/pipelines and mutexes for shared-state guards.",
                "Built-in `pprof` profiling for CPU, heap, and goroutine leaks makes production observability first-class.",
              ],
          mentalModel: isZh
            ? "Go 最適合雲端基礎設施、高併發微服務、CLI 與代理伺服器；不適合硬寫複雜前端 UI 或重度 PyTorch 模型訓練。"
            : "Choose Go for cloud infra, high-concurrency APIs, CLIs, and network proxies; keep Python for ML training and TypeScript for rich UIs.",
          mermaidDiagram:
            "flowchart LR\n  Req[HTTP / gRPC Request] --> Ctx[context.Context Timeout]\n  Ctx --> Go[Goroutines + Channels / Mutex]\n  Go --> DB[Postgres / Redis / Broker]\n  Go --> Obs[pprof + OpenTelemetry]",
          quizzes: [
            {
              id: "q-cxb-go-1",
              prompt: isZh
                ? "在 Go 後端 API 開發中，`context.Context` 沿著函式鏈往下傳遞的最核心用途是什麼？"
                : "In Go backend services, what is the primary purpose of propagating `context.Context` down the call stack?",
              options: isZh
                ? [
                    "用來取代資料庫 SQL 語法",
                    "統一傳遞請求取消訊號（Cancellation）與逾時截止時間（Deadlines），避免用戶斷線後後端 Goroutine 繼續空轉洩漏",
                    "用來自動產生前端 React 元件",
                  ]
                : [
                    "Replacing SQL queries",
                    "Propagating request cancellation and deadlines across goroutines and DB/HTTP calls to prevent leaked work after clients disconnect",
                    "Generating frontend React components",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "沒有 `context` 逾時與取消傳遞，下游慢查詢會把 Goroutine 與資料庫連線池全部卡死，引發雪崩。"
                : "Without context deadlines and cancellation, slow downstream calls leak goroutines and exhaust connection pools under load.",
              xp_reward: 55,
            },
          ],
        },
      ],
    },
    {
      id: "yt-coding-gopher",
      name: "The Coding Gopher",
      handle: "@TheCodingGopher",
      channelUrl: "https://www.youtube.com/@TheCodingGopher/videos",
      track: "software_dev",
      tags: ["Polyglot", "Go / Rust", "Architecture"],
      tagline: isZh
        ? "你追蹤的 @TheCodingGopher（已自動幫你濾掉 3 部標題黨短評，只留下真正有價值的架構觀念片）"
        : "Your @TheCodingGopher feed (3 clickbait hot-takes auto-filtered out — keeping only genuine engineering takeaways)",
      avgSignal: 84,
      blockedCount: 3,
      stages: [
        {
          id: "gopher-multilang",
          stageNumber: 1,
          title: isZh
            ? "Why Some Projects Use Multiple Programming Languages（多語言架構取捨，9 分鐘精華）"
            : "Why Some Projects Use Multiple Programming Languages (9m Distilled)",
          videoUrl: "https://www.youtube.com/watch?v=PNvNU3zQwWQ",
          durationMins: 9,
          digestMins: 2,
          signalScore: 84,
          tldr: isZh
            ? "為什麼真實產品（包含你的 LearnForge：Rust + TypeScript + Python）常採多語言混搭？關鍵是用邊界清晰的 IPC / API 換取各層最佳生態，而不是為了炫技。"
            : "Why real systems mix languages (like LearnForge: Rust core + TypeScript UI + Python data/evals): pay the boundary cost only when each runtime unlocks a major ecosystem or performance win.",
          keyTakeaways: isZh
            ? [
                "單一語言最省心（部署、招募、共用型別）；只有當瓶頸或生態差距夠大時（如系統熱路徑用 Rust/Go、UI 用 TypeScript、AI/ML 用 Python）才引入第二種語言。",
                "跨語言邊界越薄越穩：透過明確契約（JSON-RPC / HTTP / Tauri IPC / Protobuf）解耦，絕不在內部緊耦合。",
                "面試加分點：能清楚說出自己專案「為什麼這裡用 Rust、那裡用 TypeScript、為什麼不全部寫在同一邊」，展現架構判斷力。",
              ]
            : [
                "Default to one language for simplicity; introduce a second only when performance or ecosystem leverage clearly outweighs operational overhead.",
                "Keep cross-language boundaries thin and explicit (JSON-RPC, HTTP/gRPC, Tauri IPC) rather than tightly coupled FFI everywhere.",
                "In interviews, articulating why each boundary exists (e.g., Rust for macOS telemetry/SQLite, TypeScript for React UI) signals senior judgment.",
              ],
          mentalModel: isZh
            ? "選語言像選工具箱：一把瑞士刀能解決 80% 任務，只有熱路徑效能或生態無可取代時才加專用工具並用清晰介面隔離。"
            : "Start with one primary language; add a second only behind a clean contract when runtime performance or ecosystem wins clearly pay for the boundary.",
          mermaidDiagram:
            "flowchart LR\n  UI[TypeScript / React UI] -->|Typed IPC / HTTP| Core[Rust / Go Systems Core]\n  Core -->|JSON / Queue| AI[Python ML / Evals]",
          quizzes: [
            {
              id: "q-gopher-1",
              prompt: isZh
                ? "在決定專案要不要引入第二種程式語言時，最務實的工程判斷標準是什麼？"
                : "What is the most pragmatic criterion for introducing a second programming language into a project?",
              options: isZh
                ? [
                    "網路上哪個語言最近最紅就加進去",
                    "當某個子系統有明確效能瓶頸或無可取代的生態系優勢，且能用清晰薄介面（HTTP/RPC/IPC）隔離維護成本時",
                    "每個微服務都應該故意用不同語言寫",
                  ]
                : [
                    "Whichever language is trending on YouTube this week",
                    "When a clear performance or ecosystem advantage outweighs the operational cost AND sits behind a clean thin contract (HTTP/RPC/IPC)",
                    "Using a different language for every microservice by default",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "多語言會增加建置、除錯與 CI 成本；只有在邊界清楚且收益大於成本時才是好架構。"
                : "Every extra language adds build, CI, and hiring overhead; only pay that tax when the boundary is clean and the payoff is real.",
              xp_reward: 50,
            },
          ],
        },
      ],
    },
    {
      id: "yt-networking-it",
      name: "Computerphile & Hussein Nasser",
      handle: "@Computerphile · @hnasr",
      channelUrl: "https://www.youtube.com/@Computerphile/videos",
      track: "networking_it",
      tags: ["TCP/QUIC", "TLS 1.3", "DNS & BGP"],
      tagline: isZh
        ? "網路底層、資安與 IT 基礎建設硬核解析：TCP/IP、TLS 1.3、QUIC、DNS、BGP 與 Load Balancing"
        : "Deep networking & IT internals: TCP/IP, TLS 1.3, HTTP/3 QUIC, DNS, BGP, and L4/L7 load balancing",
      avgSignal: 95,
      blockedCount: 1,
      stages: [
        {
          id: "net-tls-quic-deep",
          stageNumber: 1,
          title: isZh
            ? "TCP/IP, TLS 1.3 Handshake & HTTP/3 QUIC 底層運作（1h 12m 精華）"
            : "TCP/IP, TLS 1.3 Handshake & HTTP/3 QUIC Internals (1h 12m Distilled)",
          videoUrl: "https://www.youtube.com/@hnasr/videos",
          durationMins: 72,
          digestMins: 3,
          signalScore: 95,
          tldr: isZh
            ? "徹底搞懂為什麼 HTTP/2 還會被 TCP 隊頭阻塞（Head-of-Line Blocking）拖慢，以及 HTTP/3 如何改走 UDP + QUIC 達成 1-RTT 握手與切網不斷線。"
            : "Why HTTP/2 still stalls on TCP Head-of-Line blocking, and how HTTP/3 over UDP+QUIC achieves 1-RTT encrypted handshakes and seamless Wi-Fi/5G migration.",
          keyTakeaways: isZh
            ? [
                "TCP 保證整條連線的位元組順序，所以只要掉 1 個封包，HTTP/2 上面共用的所有多工 Stream 全都要停下來等重傳（TCP HoL Blocking）。",
                "TLS 1.3 把交握從 2-RTT 壓縮成 1-RTT（甚至 0-RTT 續傳），並全面強制前向保密（ECDHE Forward Secrecy）。",
                "QUIC 把加密與獨立 Stream 搬到 UDP 之上，掉包只影響單一 Stream，且用 Connection ID 取代 IP:Port，手機從 Wi-Fi 切 5G 不用重新握手。",
              ]
            : [
                "TCP enforces strict byte ordering across one socket, so a single lost packet stalls every multiplexed HTTP/2 stream (TCP Head-of-Line blocking).",
                "TLS 1.3 cuts handshake latency to 1-RTT and mandates ephemeral forward secrecy (ECDHE).",
                "QUIC runs independent encrypted streams over UDP with a Connection ID, isolating packet loss per stream and surviving Wi-Fi-to-5G IP changes.",
              ],
          mentalModel: isZh
            ? "TCP 像單線鐵軌（一節車廂卡住全線停擺）；QUIC over UDP 像多線高速公路（一條車道塞車，其他請求照常通行）。"
            : "TCP is a single-track railway where one stalled car blocks all trains; QUIC over UDP is a multi-lane highway with per-stream isolation.",
          mermaidDiagram:
            "flowchart LR\n  H2[HTTP/2 Streams] --> TCP[Single TCP Queue: 1 Lost Packet Blocks All]\n  H3[HTTP/3 Streams] --> QUIC[QUIC + TLS 1.3 over UDP: Independent Streams + Connection ID]",
          quizzes: [
            {
              id: "q-net-1",
              prompt: isZh
                ? "手機從家中 Wi-Fi 走到戶外切到 5G 時，為什麼 HTTP/3 (QUIC) 能避免整條連線重連？"
                : "Why does HTTP/3 (QUIC) keep a session alive when your phone switches from Wi-Fi to 5G?",
              options: isZh
                ? [
                    "因為 QUIC 不使用加密",
                    "因為 QUIC 使用獨立於 IP 的 Connection ID 識別連線，而非 TCP 的 (src IP, src Port, dst IP, dst Port) 四元組",
                    "因為 UDP 會把 IP 位址鎖死不變",
                  ]
                : [
                    "Because QUIC disables encryption",
                    "Because QUIC identifies sessions by a Connection ID rather than TCP's 4-tuple (IP/Port), enabling seamless connection migration",
                    "Because UDP prevents your phone's IP address from changing",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "TCP 連線綁死四元組，一換 IP 就必須重跑 3-way handshake + TLS；QUIC 的 Connection ID 讓伺服器認得出是同一個連線，直接續傳。"
                : "TCP ties connections to the 4-tuple so IP changes force a full reconnect; QUIC migrates cleanly using its Connection ID.",
              xp_reward: 60,
            },
          ],
        },
        {
          id: "net-dns-bgp-lb",
          stageNumber: 2,
          title: isZh
            ? "DNS 解析、BGP 路由與 L4/L7 Load Balancing 實戰（58 分鐘精華）"
            : "DNS Resolution, BGP Anycast & L4/L7 Load Balancing (58m Distilled)",
          videoUrl: "https://www.youtube.com/@Computerphile/videos",
          durationMins: 58,
          digestMins: 3,
          signalScore: 93,
          tldr: isZh
            ? "一次看懂從瀏覽器輸入網址到 Cloudflare 邊緣節點與後端微服務的封包旅程：DNS TTL、Anycast BGP 與 L4 vs L7 負載均衡取捨。"
            : "Follow a packet from browser URL to edge CDN and backend cluster: DNS recursive caching, BGP Anycast, and L4 vs L7 load-balancer trade-offs.",
          keyTakeaways: isZh
            ? [
                "DNS 解析靠多層快取（OS → Recursive Resolver → Root/TLD/Authoritative）；上線切流量前要提前調低 TTL，否則舊 IP 會卡快取。",
                "L4 Load Balancer 只看 TCP/UDP IP+Port（超快、低 CPU、適合 WebSocket/高吞吐）；L7 反向代理（Nginx/Envoy）會解開 HTTP/TLS，才能依 URL 路徑、Header 導流或做 Rate Limiting。",
                "Cloudflare 等 CDN 用 Anycast BGP 讓全球多個機房廣播同一個 IP，路由器自動把澳洲用戶導到雪梨/布里斯本最近節點。",
              ]
            : [
                "DNS relies on layered TTL caching (OS -> Resolver -> Authoritative); lower TTL ahead of migrations so clients don't hit stale IPs.",
                "L4 load balancers route packets by IP/Port with minimal overhead; L7 proxies (Nginx/Envoy) terminate TLS and inspect HTTP paths/headers for smart routing and rate limiting.",
                "Anycast BGP advertises the same IP from many global PoPs so BGP automatically routes Brisbane users to the nearest Australian edge node.",
              ],
          mentalModel: isZh
            ? "L4 是只看地址標籤就轉發的郵政分揀機（極速）；L7 是會拆開信封看內容再決定交給哪個部門的櫃檯（靈活但較耗 CPU）。"
            : "L4 forwards by envelope address (blazing fast); L7 opens the letter to inspect path/headers (smart routing, slightly higher CPU).",
          mermaidDiagram:
            "flowchart LR\n  User[Brisbane User] --> DNS[DNS Resolver + TTL]\n  DNS --> Edge[BGP Anycast Edge / L7 Proxy]\n  Edge -->|/api| API[API Pool]\n  Edge -->|/static| CDN[Cached Assets]",
          quizzes: [
            {
              id: "q-net-2",
              prompt: isZh
                ? "當你需要根據 HTTP URL 路徑（如 /api 導到 Node、/ml 導到 Python）並套用每用戶 Rate Limit，應該用哪一層負載均衡？"
                : "If you need to route by HTTP path (/api vs /ml) and enforce per-user rate limits, which load balancer layer do you need?",
              options: isZh
                ? ["L2 Switch", "L4 Load Balancer（僅看 TCP/IP）", "L7 Reverse Proxy / Load Balancer（解析 HTTP/TLS）"]
                : ["L2 Switch", "L4 Load Balancer (TCP/IP only)", "L7 Reverse Proxy / Load Balancer (HTTP/TLS-aware)"],
              correct_index: 2,
              explanation: isZh
                ? "只有終止 TLS 並解析應用層 HTTP Header 與路徑的 L7 Proxy 才能看到 /api、Authorization Header 與 Cookie。"
                : "Only an L7 proxy terminates TLS and inspects HTTP paths, headers, and cookies for application-aware routing and rate limiting.",
              xp_reward: 55,
            },
          ],
        },
      ],
    },
    {
      id: "yt-software-dev",
      name: "ByteByteGo",
      handle: "@ByteByteGo",
      channelUrl: "https://www.youtube.com/@ByteByteGo/videos",
      track: "software_dev",
      tags: ["B-Tree vs LSM", "Databases", "Storage"],
      tagline: isZh
        ? "後端架構與系統設計精華：Outbox Pattern、資料庫索引 B-Tree vs LSM-Tree、高可用分散式取捨"
        : "Backend architecture & System Design trade-offs: Outbox Pattern, B-Tree vs LSM-Tree, distributed reliability",
      avgSignal: 92,
      blockedCount: 1,
      stages: [
        {
          id: "sw-btree-lsm",
          stageNumber: 1,
          title: isZh
            ? "Database Internals: B-Tree vs LSM-Tree 與寫入放大取捨（48 分鐘精華）"
            : "Database Internals: B-Tree vs LSM-Tree Trade-offs (48m Distilled)",
          videoUrl: "https://www.youtube.com/@ByteByteGo/videos",
          durationMins: 48,
          digestMins: 3,
          signalScore: 92,
          tldr: isZh
            ? "為什麼 PostgreSQL 用 B-Tree（讀快、強一致），而 Cassandra/RocksDB/Discord 改用 LSM-Tree（抗超高寫入吞吐）？看懂背後的硬碟 I/O 取捨。"
            : "Why PostgreSQL chooses B-Trees (fast point/range reads) while write-heavy stores like RocksDB/Cassandra choose LSM-Trees (sequential append writes).",
          keyTakeaways: isZh
            ? [
                "B-Tree 直接原地更新固定大小的硬碟 Page（如 8KB），查詢只需 3–4 次 I/O，但高頻隨機寫入會造成寫入放大與 Page Split。",
                "LSM-Tree 把寫入先塞進記憶體 MemTable + 順序寫 WAL，滿了就整批 Flush 成不可變的 SSTable，把隨機寫變成極速順序寫。",
                "天下沒有免費午餐：LSM-Tree 讀取可能要查多個 SSTable（靠 Bloom Filter 加速），且背景 Compaction 會偶發搶佔 I/O 導致尾延遲（p99）抖動。",
              ]
            : [
                "B-Trees update fixed-size disk pages in place (fast 3–4 hop reads), but heavy random writes trigger page splits and write amplification.",
                "LSM-Trees buffer writes in an in-memory MemTable + sequential WAL and flush immutable SSTables, turning random I/O into fast sequential writes.",
                "Trade-off: LSM reads may probe multiple SSTables (mitigated with Bloom Filters) and background compaction can cause p99 latency spikes.",
              ],
          mentalModel: isZh
            ? "B-Tree 像整理完美的圖書館書架（找書超快，插新書麻煩）；LSM-Tree 像先全部記在筆記本最後頁、下班再統一歸檔（寫超快，找舊資料要翻幾本）。"
            : "B-Tree = neatly sorted bookshelf (fast lookup, slower inserts). LSM-Tree = append-only logbook compacted later (blazing writes, Bloom-filtered reads).",
          mermaidDiagram:
            "flowchart LR\n  Write[High Write Throughput] --> Mem[MemTable + WAL]\n  Mem --> SST[Immutable SSTables]\n  SST --> Comp[Background Compaction]\n  Read[Read Query] --> BF{Bloom Filter} --> SST",
          quizzes: [
            {
              id: "q-sw-1",
              prompt: isZh
                ? "在 LSM-Tree 引擎中，Bloom Filter 的核心作用是什麼？"
                : "What is the primary purpose of a Bloom Filter in an LSM-Tree storage engine?",
              options: isZh
                ? [
                    "加密磁碟上的資料",
                    "快速判斷某個 Key「絕對不在」某個 SSTable 裡，避免白費磁碟讀取",
                    "自動備份資料庫到 S3",
                  ]
                : [
                    "Encrypting rows on disk",
                    "Quickly proving a key is definitely NOT in an SSTable so reads skip unnecessary disk I/O",
                    "Compressing WAL logs",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "Bloom Filter 允許極少數偽陽性但絕無偽陰性，能讓不存在的 Key 直接跳過多數 SSTable，大幅壓低讀取延遲。"
                : "Bloom Filters have zero false negatives, allowing reads to skip SSTables that definitely don't hold the requested key.",
              xp_reward: 55,
            },
          ],
        },
      ],
    },
    {
      id: "yt-tech-jobs",
      name: "The Pragmatic Engineer",
      handle: "@pragmaticengineer",
      channelUrl: "https://www.youtube.com/@pragmaticengineer/videos",
      track: "tech_jobs",
      tags: ["AI-Era Hiring", "ATS", "Career Data"],
      tagline: isZh
        ? "工程師求職與面試真相：AI 時代 ATS 篩選、系統設計答題框架、如何用實戰作品拿 Offer"
        : "Engineering hiring & career realities in the AI era: screening pipelines, System Design framing, converting offers",
      avgSignal: 94,
      blockedCount: 2,
      stages: [
        {
          id: "jobs-ai-era-hiring",
          stageNumber: 1,
          title: isZh
            ? "How Tech Hiring Actually Works in the AI Era（1h 15m 求職精華）"
            : "How Tech Hiring Actually Works in the AI Era (1h 15m Distilled)",
          videoUrl: "https://www.youtube.com/@pragmaticengineer/videos",
          durationMins: 75,
          digestMins: 3,
          signalScore: 94,
          tldr: isZh
            ? "AI 讓海投履歷暴增 5 倍後，Recruiter 與 Hiring Manager 真正只看三件事：可驗證的上線作品、可量化的真實影響、以及你能不能解釋自己的工程取捨。"
            : "After AI multiplied resume spam 5x, hiring managers filter for three real signals: live shipped proof, concrete metrics, and the ability to explain trade-offs.",
          keyTakeaways: isZh
            ? [
                "面試官花在第一眼履歷不到 15 秒：先過機器關鍵字（ATS），接著看「有沒有活著的 Live Demo / GitHub 實證」。",
                "寫 10 個 Todo List 不如 2 個解決真實痛點、有測試、有 CI、有線上 Demo 影片的產品（面試官點開 45 秒就能看懂）。",
                "面試被問到 AI 輔助開發時，不要只說「我用 Claude/Copilot 寫的」，要講清楚你怎麼設計規格、怎麼寫自動化測試抓出 AI 的 Bug、怎麼做效能與安全驗證。",
              ]
            : [
                "Screening happens in two gates: literal ATS keyword/work-rights matching first, then a 15-second human scan for live proof.",
                "Two focused, tested, deployed products with 45-second demos crush ten half-finished tutorial clones.",
                "When asked about AI coding tools in interviews, emphasize verification: specs, automated tests, edge-case debugging, and security review.",
              ],
          mentalModel: isZh
            ? "AI 讓「產出程式碼」變便宜了，所以市場把高薪付給「驗證品質、承擔上線責任、懂系統取捨」的工程師。"
            : "AI made generating code cheap; employers now pay for engineers who verify quality, own production reliability, and reason about trade-offs.",
          mermaidDiagram:
            "flowchart LR\n  App[Targeted Application] --> ATS[Gate 1: ATS + Work Rights]\n  ATS --> HM[Gate 2: 15s Human Scan -> Live Demo & Tests]\n  HM --> Tech[Interview: Trade-offs + Debugging Evidence] --> Offer[AU / Remote Offer]",
          quizzes: [
            {
              id: "q-jobs-1",
              prompt: isZh
                ? "在 AI 時代面試中，聊到你用 AI 工具加速開發時，哪種回答最能讓澳洲資深工程師面試官加分？"
                : "When discussing AI coding tools in a technical interview, what framing gives the strongest signal to senior engineers?",
              options: isZh
                ? [
                    "「我完全不用 AI，全部手打」或「全部交給 AI 生成我沒細看」",
                    "「我用 AI 加速初稿，但先寫規格與驗收標準，並靠自動化測試、型別檢查與效能/安全審查驗證每一行改動」",
                    "「我買了最貴的 Prompt 課程」",
                  ]
                : [
                    "Claiming either zero AI usage or blindly merging AI output",
                    "Explaining how you use specs, automated tests, typechecks, and security/performance verification to validate every AI-assisted diff",
                    "Listing 20 AI buzzwords without code proof",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "工程團隊找的是能用 AI 提高產出、同時守住線上品質底線的工程師，驗證流程（Tests/CI/Review）才是核心差異化。"
                : "Teams want engineers who leverage AI velocity while owning correctness through specs, tests, and code review.",
              xp_reward: 55,
            },
          ],
        },
      ],
    },
    {
      id: "yt-3b1b-umar",
      name: "3Blue1Brown & Umar Jamil",
      handle: "@3blue1brown · @umarjamilai",
      channelUrl: "https://www.youtube.com/@3blue1brown/videos",
      track: "ai_engineering",
      tags: ["Transformers", "PyTorch", "KV Cache", "Math Intuition"],
      tagline: isZh
        ? "視覺化拆解 Attention / Backprop 數學直覺 + 從零 PyTorch 手刻論文（KV Cache、LoRA、GRPO），零炒作"
        : "Visual math intuition for Transformers/Attention + from-scratch PyTorch paper implementations (KV Cache, LoRA, GRPO)",
      avgSignal: 98,
      blockedCount: 0,
      stages: [
        {
          id: "3b1b-attention-kvcache",
          stageNumber: 1,
          title: isZh
            ? "Attention 視覺化原理 + PyTorch 手刻 KV Cache 與 LoRA（1h 40m 濃縮）"
            : "Visualizing Attention + Implementing KV Cache & LoRA from Scratch (1h 40m Distilled)",
          videoUrl: "https://www.youtube.com/@3blue1brown/videos",
          durationMins: 100,
          digestMins: 3,
          signalScore: 98,
          tldr: isZh
            ? "徹底看懂 Transformer 推論為何吃記憶體頻寬：KV Cache 用空間換時間避免 O(n^2) 重算，而 LoRA 只微調低秩矩陣（A·B）讓消費級顯卡也能微調大模型。"
            : "Understand why LLM inference is memory-bandwidth bound: KV Cache trades VRAM to skip O(n^2) recomputation, while LoRA updates tiny low-rank adapters instead of full weights.",
          keyTakeaways: isZh
            ? [
                "Attention 的幾何直覺：Query 向量在語意空間裡提出問題，Key 向量回答「我符合什麼特徵」，Value 向量把語意位移加回 Embedding，讓「bank（河岸 vs 銀行）」依上下文改變向量方向。",
                "KV Cache：自回歸生成每個新 Token 時，前面 Token 的 Key 與 Value 不會變；快取下來可把生成複雜度從重複算整句降到只算最新 Token，但長 Context 會迅速吃爆 VRAM。",
                "LoRA（Low-Rank Adaptation）：凍結原本幾百億參數，只在權重矩陣旁加兩個超瘦矩陣 A×B（rank r=8~32），訓練參數量砍 99% 且推論時可合併回原權重、零額外延遲。",
              ]
            : [
                "Geometric intuition of Attention: Q/K dot products align context so Values shift ambiguous token embeddings (e.g. 'bank') toward their contextual meaning.",
                "KV Cache: during autoregressive decoding, past tokens' K and V projections never change; caching them avoids recomputing history at the cost of VRAM growth with context length.",
                "LoRA freezes base weights and trains tiny low-rank A×B adapters, cutting trainable parameters by ~99% and merging cleanly at inference with zero latency penalty.",
              ],
          mentalModel: isZh
            ? "Prefill（讀 Prompt）吃 GPU 算力（Compute-Bound）；Decode（一個一個吐字）受限於每次從記憶體搬權重與 KV Cache 的頻寬（Memory-Bandwidth Bound）。"
            : "Prefill is compute-bound; token-by-token Decode is memory-bandwidth bound loading weights + KV Cache on every step.",
          mermaidDiagram:
            "flowchart LR\n  Prompt[Input Tokens] --> Prefill[Prefill: Compute-Bound] --> KV[(KV Cache in VRAM)]\n  KV --> Decode[Token-by-Token Decode: Memory-Bandwidth Bound]\n  LoRA[Merged Low-Rank Adapter A*B] --> Decode",
          quizzes: [
            {
              id: "q-3b1b-1",
              prompt: isZh
                ? "在 LLM 線上推論服務中，開啟 KV Cache 的核心權衡（Trade-off）是什麼？"
                : "What is the core engineering trade-off of KV Caching in LLM inference serving?",
              options: isZh
                ? [
                    "犧牲模型準確率換取更快速度",
                    "用 GPU 記憶體（VRAM）換取計算時間：避免每生成一個新 Token 都重算歷史 K/V，但長 Context 並發時 VRAM 會成為瓶頸",
                    "把模型轉成 CPU 推論",
                  ]
                : [
                    "Trading accuracy for shorter responses",
                    "Trading GPU VRAM to avoid recomputing past K/V projections on every token, making memory capacity/bandwidth the bottleneck at long contexts",
                    "Moving attention layers onto CPU",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "KV Cache 完全不損準確率，但每個並發請求的序列越長、佔用 VRAM 越大，這也是 vLLM 推出 PagedAttention 的根本原因。"
                : "KV Cache is lossless mathematically, but grows linearly with sequence length and batch size — motivating PagedAttention in vLLM.",
              xp_reward: 60,
            },
          ],
        },
      ],
    },
    {
      id: "yt-anthropic-stanford",
      name: "Anthropic, Stanford CS336 & Yannic",
      handle: "@anthropic-ai · @stanfordonline · @YannicKilcher",
      channelUrl: "https://www.youtube.com/@anthropic-ai/videos",
      track: "ai_engineering",
      tags: ["Evals", "Claude Code", "Stanford CS336", "Paper Critique"],
      tagline: isZh
        ? "官方工程團隊 + 史丹佛 LLM 系統課 + 論文實證拆解，幫你用數據戳破誇大 AI 行銷"
        : "Anthropic engineers + Stanford CS336 LLM systems + Yannic Kilcher paper critiques — zero marketing fluff",
      avgSignal: 97,
      blockedCount: 0,
      stages: [
        {
          id: "anthropic-evals-cs336",
          stageNumber: 1,
          title: isZh
            ? "LLM Evals 工程實戰 & 怎麼讀懂 AI 論文不被 Benchmark 騙（1h 15m 精華）"
            : "Production LLM Evals & Spotting Benchmark Hype in AI Papers (1h 15m Distilled)",
          videoUrl: "https://www.youtube.com/@anthropic-ai/videos",
          durationMins: 75,
          digestMins: 3,
          signalScore: 97,
          tldr: isZh
            ? "公開 Benchmark 很容易過擬合或資料外洩；真正能上線的 AI 工程團隊靠「自己業務的 Golden Eval Set + 確定性斷言 + 失敗分桶」驅動每次改動。"
            : "Public leaderboards saturate and leak. Real AI engineering teams ship reliably using domain-specific golden eval sets, deterministic assertions first, and failure-mode error buckets.",
          keyTakeaways: isZh
            ? [
                "先寫便宜、確定性的檢查（JSON Schema、SQL 語法、編譯測試、延遲上限），只有語意品質才用 LLM-as-a-Judge 搭配固定 Rubric。",
                "別相信只靠單一公開分數吹噓「超越人類」的論文：先檢查測試集是否外洩（Contamination）、樣本數、與成本/延遲對價。",
                "從真實線上錯誤建立回歸測試（Error Analysis → Golden Cases），每次改 Prompt 或換模型都必須過 CI 門檻才准上線。",
              ]
            : [
                "Layer cheap deterministic assertions (schema, compiler, tests, latency) before invoking rubric-graded LLM-as-a-Judge checks.",
                "Audit flashy paper benchmarks for data contamination, small sample sizes, and hidden inference-cost multipliers.",
                "Turn real production failures into permanent regression evals gated in CI before any prompt or model swap ships.",
              ],
          mentalModel: isZh
            ? "沒有 Eval 的 AI 系統開發就像「不寫測試盲改程式碼」— 換了新模型你根本不知道變好還是退步。"
            : "Iterating on prompts or models without an eval suite is refactoring production code without unit tests.",
          mermaidDiagram:
            "flowchart LR\n  Fail[Real User Failure] --> Gold[Golden Eval Dataset]\n  Gold --> Det[1. Deterministic Checks: Schema/Tests]\n  Det --> Judge[2. Rubric LLM Judge]\n  Judge --> Gate{CI Pass?}",
          quizzes: [
            {
              id: "q-evals-1",
              prompt: isZh
                ? "建立生產級 AI 系統的 Eval 管線時，為什麼建議「確定性檢查優先於 LLM-as-a-Judge」？"
                : "When building a production AI eval pipeline, why run deterministic checks before LLM-as-a-Judge?",
              options: isZh
                ? [
                    "因為 LLM 不能讀 JSON",
                    "確定性檢查零成本、零隨機性且毫秒級回報，能先攔截格式、語法與邊界錯誤，只把主觀語意留給成本較高的裁判模型",
                    "因為確定性檢查能自動重訓模型",
                  ]
                : [
                    "Because LLMs cannot read JSON",
                    "Deterministic checks are free, fast, and non-flaky for structure/correctness, reserving expensive LLM judges strictly for nuanced semantic rubrics",
                    "Because deterministic checks automatically fine-tune weights",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "把能用程式驗證的條件（型別、測試、引用原文存在性）用確定性程式碼鎖死，Eval 才穩定、跑得起 CI。"
                : "Code-based assertions catch objective failures reliably in milliseconds, keeping CI fast and judge costs low.",
              xp_reward: 60,
            },
          ],
        },
      ],
    },
    {
      id: "yt-kleppmann-jordan",
      name: "Martin Kleppmann & Jordan has no life",
      handle: "@martinkleppmann · @jordanhasnolife5163",
      channelUrl: "https://www.youtube.com/@martinkleppmann/videos",
      track: "software_dev",
      tags: ["DDIA", "Distributed Systems", "Consensus", "Replication"],
      tagline: isZh
        ? "神書 DDIA 作者本人 + 系統設計最硬核拆解：複製延遲、分片熱點、Raft 共識與分散式一致性的殘酷現實"
        : "DDIA author Martin Kleppmann + deep-cut System Design: replication lag, sharding hotspots, Raft consensus & isolation levels",
      avgSignal: 98,
      blockedCount: 0,
      stages: [
        {
          id: "ddia-replication-consensus",
          stageNumber: 1,
          title: isZh
            ? "DDIA 核心精華：Replication Lag、Quorum 與分散式共識取捨（1h 20m 濃縮）"
            : "DDIA Core: Replication Lag, Quorums & Distributed Consensus (1h 20m Distilled)",
          videoUrl: "https://www.youtube.com/@martinkleppmann/videos",
          durationMins: 80,
          digestMins: 3,
          signalScore: 98,
          tldr: isZh
            ? "一旦資料跨機器複製，就會遇上讀不到自己剛寫的資料、腦裂（Split-Brain）與網路分區；學會 Read-Your-Writes、Quorum (W+R>N) 與 Fencing Token 防護。"
            : "Once data replicates across nodes, stale reads, split-brain, and partitions become inevitable. Master Read-Your-Writes consistency, W+R>N quorums, and Fencing Tokens.",
          keyTakeaways: isZh
            ? [
                "Read-After-Write 異常：剛改完個人資料卻從落後的 Read Replica 讀到舊值 — 解法是「改完本人讀 Primary」或記錄最新寫入時間戳。",
                "網路延遲與 GC Pause 會讓分散式鎖過期卻不自知：單靠 Redis 鎖寫資料庫會發生腦裂覆寫，必須搭配單調遞增的 **Fencing Token** 由儲存層驗證。",
                "CAP 定理不是「三選二」口號，而是「網路分區（P）必然發生時，你要選擇回錯保一致（CP），還是允許讀到舊資料保可用（AP）」。",
              ]
            : [
                "Read-after-write anomaly: route a user's own recent writes to the leader or track write timestamps so stale read replicas don't confuse them.",
                "Distributed locks expire silently during GC pauses; protect storage writes with monotonically increasing Fencing Tokens checked by the DB.",
                "CAP in practice: network partitions (P) always happen, so each endpoint must choose between rejecting requests for consistency (CP) or serving stale data (AP).",
              ],
          mentalModel: isZh
            ? "分散式系統裡沒有「同步的全球時鐘」，也永遠會掉封包 — 每個關鍵寫入都要問「如果這個請求卡住 10 秒才到達會怎樣？」。"
            : "Distributed nodes have no synchronized global clock; always ask what happens if a stale request wakes up 10 seconds late.",
          mermaidDiagram:
            "flowchart LR\n  C1[Client 1: Token 33 - Paused] -.->|Rejected: 33 < 34| DB[(Storage Checks Fencing Token)]\n  C2[Client 2: Token 34 - Active] -->|Accepted| DB",
          quizzes: [
            {
              id: "q-ddia-1",
              prompt: isZh
                ? "Martin Kleppmann 指出，為什麼只靠「Redis 分散式鎖（含 TTL）」不足以保護關鍵資料庫寫入？"
                : "Why does Martin Kleppmann warn that a TTL-based Redis distributed lock alone cannot guarantee safe database writes?",
              options: isZh
                ? [
                    "因為 Redis 不支援字串型別",
                    "因為持有鎖的進程可能因 GC Pause 或網路卡頓超過 TTL，醒來時鎖已被別人拿走卻照樣送出舊寫入 — 需要儲存層驗證 Fencing Token",
                    "因為資料庫無法接受併發連線",
                  ]
                : [
                    "Because Redis lacks string keys",
                    "Because a paused process can wake up after its lock TTL expires and overwrite newer state unless storage enforces a monotonic Fencing Token",
                    "Because databases disallow concurrent connections",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "沒有 Fencing Token 檢查，過期但自以為還握著鎖的進程仍會把舊資料寫進 DB；單調遞增 Token 讓儲存層直接拒絕過期寫入。"
                : "Without storage-verified fencing tokens, a zombie client waking from a pause will clobber writes from the new lock holder.",
              xp_reward: 65,
            },
          ],
        },
      ],
    },
    {
      id: "yt-pocock-dreams",
      name: "Matt Pocock & Dreams of Code",
      handle: "@mattpocockuk · @dreamsofcode",
      channelUrl: "https://www.youtube.com/@mattpocockuk/videos",
      track: "software_dev",
      tags: ["TypeScript", "Go", "Docker", "Clean Architecture"],
      tagline: isZh
        ? "進階 TypeScript 型別安全（零 `any` 雷區）+ 務實 Go / Docker / CLI 實戰工程"
        : "Pragmatic TypeScript type safety (discriminated unions, strict boundaries) + real-world Go, Docker & CLI craft",
      avgSignal: 93,
      blockedCount: 0,
      stages: [
        {
          id: "pocock-ts-boundaries",
          stageNumber: 1,
          title: isZh
            ? "TypeScript 邊界驗證 + Discriminated Unions 消滅非法狀態（45 分鐘精華）"
            : "TypeScript Boundary Validation & Making Illegal States Unrepresentable (45m Distilled)",
          videoUrl: "https://www.youtube.com/@mattpocockuk/videos",
          durationMins: 45,
          digestMins: 3,
          signalScore: 93,
          tldr: isZh
            ? "TypeScript 型別在 Runtime 會消失！真正穩的系統只在外部邊界（API/Form/Env）用 Zod 驗證成 Discriminated Union，內部程式碼就能靠編譯器窮舉檢查零 Runtime Crash。"
            : "TypeScript types vanish at runtime: parse untrusted inputs at boundaries (API/env/forms) into Discriminated Unions so internal code gets exhaustive compile-time safety.",
          keyTakeaways: isZh
            ? [
                "不要用 `{ loading: boolean; data?: T; error?: string }`（會產生 `loading: true` 又同時有 `error` 的非法狀態），改用 Discriminated Union：`{ status: 'loading' } | { status: 'ok'; data: T } | { status: 'err'; error: string }`。",
                "`as MyType` 是對編譯器說謊；外部 JSON 一律先過 Schema Validation（如 Zod），把未知 `unknown` 縮窄成可信任型別。",
                "加上 `satisfies` 與 `never` 窮舉檢查，以後新增一種狀態時編譯器立刻幫你標出所有漏處理的檔案。",
              ]
            : [
                "Replace boolean soup (`loading`, `data?`, `error?`) with Discriminated Unions so impossible combinations cannot compile.",
                "Never silence API payloads with `as Type`; validate `unknown` boundary inputs with Zod/schema parsers once at the edge.",
                "Use `satisfies` and exhaustive `never` checks so adding a new union variant immediately surfaces every unhandled switch branch.",
              ],
          mentalModel: isZh
            ? "邊界嚴格解析（Parse, Don't Validate），核心全靠型別系統自動防呆 — AI 寫錯分支也會在 `tsc` 直接報紅。"
            : "Parse once at the edges into airtight union types so even AI-generated edits fail fast at `tsc` if a state is missed.",
          mermaidDiagram:
            "flowchart LR\n  Ext[Untrusted API JSON: unknown] --> Parse[Edge Schema Parse]\n  Parse --> Union[Discriminated Union State]\n  Union --> Exhaust[Exhaustive Switch + tsc Zero Errors]",
          quizzes: [
            {
              id: "q-ts-1",
              prompt: isZh
                ? "為什麼 Discriminated Union 比多個可選布林欄位（`isLoading`, `error?`, `data?`）更安全？"
                : "Why is a Discriminated Union safer than optional boolean flags (`isLoading`, `error?`, `data?`)?",
              options: isZh
                ? [
                    "因為它能縮減 CSS 檔案大小",
                    "它讓「同時 loading 又 error」等非法狀態在型別層根本無法表達，並讓編譯器強制檢查每個分支",
                    "因為它不需要安裝 TypeScript",
                  ]
                : [
                    "It shrinks CSS bundle size",
                    "It makes impossible combinations unrepresentable at compile time and enables exhaustive narrowing in every branch",
                    "It runs validation automatically without runtime code",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "型別系統直接幫你消滅一整類 UI 狀態機 Bug，面試講這個超加分！"
                : "Narrowing on a single `status` tag eliminates entire classes of UI state bugs before code ever runs.",
              xp_reward: 55,
            },
          ],
        },
      ],
    },
    {
      id: "yt-net-security-labs",
      name: "Practical Networking, Ben Eater & LiveOverflow",
      handle: "@PracticalNetworking · @BenEater · @LiveOverflow",
      channelUrl: "https://www.youtube.com/@PracticalNetworking/videos",
      track: "networking_it",
      tags: ["Subnetting", "NAT & Firewalls", "Hardware/Packets", "Security"],
      tagline: isZh
        ? "網路工程與資安硬底子三巨頭：Subnetting/NAT/VLAN + 示波器看真實封包 + 逆向漏洞第一性原理"
        : "Networking & security fundamentals trio: Subnetting/NAT/VLANs + physical wire packets + reverse-engineering security",
      avgSignal: 96,
      blockedCount: 0,
      stages: [
        {
          id: "net-nat-subnet-sec",
          stageNumber: 1,
          title: isZh
            ? "Subnetting, NAT, Stateful Firewalls & 漏洞防禦第一性原理（1h 05m 精華）"
            : "Subnetting, NAT, Stateful Firewalls & Security First Principles (1h 05m Distilled)",
          videoUrl: "https://www.youtube.com/@PracticalNetworking/videos",
          durationMins: 65,
          digestMins: 3,
          signalScore: 96,
          tldr: isZh
            ? "徹底打通雲端 VPC 與公司內網必考題：CIDR 子網切分、Private/Public Subnet 怎麼靠 NAT Gateway 出網、Stateful Firewall 狀態表與最小權限隔離。"
            : "Master real VPC & enterprise IT networking: CIDR subnetting, Private vs Public subnets with NAT Gateways, stateful firewall tables, and defense-in-depth isolation.",
          keyTakeaways: isZh
            ? [
                "CIDR（如 `/24` = 256 IP、`/26` = 64 IP）：網路遮罩切出 Network ID 與 Host ID，決定兩個封包是直接走 L2 ARP 區域網，還是必須交給 Default Gateway（L3 Router）。",
                "PAT / NAT Gateway 讓內網多台私網機器（`10.0.x.x`）共用一個公網 IP 出網，靠轉換 `(Private IP:Port <-> Public IP:TempPort)` 追蹤回程封包，外部卻無法主動直連內網 DB。",
                "Stateful Firewall（如 AWS Security Groups）記住主動發起的連線狀態，自動放行回程封包；Stateless NACL 則雙向都要明確開規則。",
              ]
            : [
                "CIDR masks split Network vs Host bits, deciding whether traffic stays local via L2 ARP or hops to the L3 Default Gateway.",
                "PAT/NAT maps many private hosts (`10.0.x.x`) behind one public IP using port translation tables so private DBs can pull updates without exposing inbound ports.",
                "Stateful firewalls (Security Groups) automatically permit return traffic for initiated flows, whereas stateless ACLs evaluate inbound and outbound independently.",
              ],
          mentalModel: isZh
            ? "同網段找 MAC（L2 Switch/ARP），跨網段找 Router（L3 IP）；資料庫永遠放 Private Subnet，只能透過應用層與 NAT 單向出網。"
            : "Same subnet -> L2 ARP/Switch; different subnet -> L3 Router. Keep databases in Private Subnets with zero direct public ingress.",
          mermaidDiagram:
            "flowchart LR\n  Pub[Public Subnet: ALB / NAT GW] -->|Allow Port 5432 Only| Priv[Private Subnet: App + Postgres DB]\n  Priv -->|Outbound Updates via NAT| Pub --> Net[Internet]",
          quizzes: [
            {
              id: "q-pnet-1",
              prompt: isZh
                ? "在雲端 VPC（如 AWS/GCP）架構裡，為什麼資料庫應該放在 Private Subnet 而不是 Public Subnet？"
                : "In a cloud VPC architecture, why should production databases live in a Private Subnet rather than a Public Subnet?",
              options: isZh
                ? [
                    "因為 Private Subnet 網速比較慢比較省電",
                    "沒有公網 IP 與直接 Internet Gateway 路由，從網路層直接阻斷外部掃描與暴力破解，只允許同 VPC 內的應用層透過 Security Group 存取",
                    "因為 PostgreSQL 不支援公網連線",
                  ]
                : [
                    "Private Subnets use less electricity",
                    "Eliminating public IPs and direct IGW routes blocks internet scans/attacks at the network layer, allowing access strictly from internal app Security Groups",
                    "PostgreSQL cannot bind to public interfaces",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "網路分層隔離（Defense in Depth）讓資料庫即使密碼設錯也不暴露在公網，是澳洲雲端與後端面試必考的基本功。"
                : "Defense-in-depth subnet isolation keeps databases unreachable from the public internet even before authentication is checked.",
              xp_reward: 60,
            },
          ],
        },
      ],
    },
    {
      id: "yt-jon-gjengset",
      name: "Jon Gjengset (Crust of Rust)",
      handle: "@jonhoo",
      channelUrl: "https://www.youtube.com/@jonhoo/videos",
      track: "rust_systems",
      tags: ["Rust", "Lifetimes", "Async / Tokio", "Concurrency"],
      tagline: isZh
        ? "頂級 Rust 工程師 2～4 小時深度實戰系列 — 濃縮成 3 分鐘搞懂 Ownership、Lifetimes 與 Tokio Async 底層"
        : "2h–4h Crust of Rust deep dives distilled into 3 mins: Ownership, Lifetimes, Smart Pointers & Tokio Async internals",
      avgSignal: 99,
      blockedCount: 0,
      stages: [
        {
          id: "jonhoo-lifetimes-async",
          stageNumber: 1,
          title: isZh
            ? "Crust of Rust: Lifetimes 與 Tokio Async Future 狀態機（2h 15m 精華）"
            : "Crust of Rust: Lifetimes & Tokio Async State Machines (2h 15m Distilled)",
          videoUrl: "https://www.youtube.com/@jonhoo/videos",
          durationMins: 135,
          digestMins: 3,
          signalScore: 99,
          tldr: isZh
            ? "Rust 沒有 GC 卻保證記憶體安全與無 Data Race 的核心秘密：編譯期 Aliasing XOR Mutability（共享不可變 OR 獨佔可變），以及 `async/await` 零成本編譯成 Poll 狀態機。"
            : "How Rust guarantees memory and thread safety without a GC: compile-time Aliasing XOR Mutability (`&T` shared OR `&mut T` exclusive) plus zero-cost `async/await` state machines.",
          keyTakeaways: isZh
            ? [
                "Lifetime (`'a`) 不是「延長變數壽命」，而是向編譯器描述「輸出借用的有效範圍不能超過輸入借用」，防止 Dangling Pointer。",
                "Aliasing XOR Mutability：同一時間要嘛多個唯讀借用（`&T`），要嘛單一可寫借用（`&mut T`），直接把多執行緒 Data Race 變成編譯錯誤！",
                "Rust `Future` 是惰性的（Lazy）：不 `.await` 或交給 Tokio Runtime `poll()` 什麼都不會跑；在 async 函式裡絕不能跑長時阻塞計算或同步鎖，否則會卡死整個 Worker Thread（要丟 `spawn_blocking`）。",
              ]
            : [
                "Lifetimes (`'a`) never extend a value's life; they constrain how long borrowed references remain valid to eliminate dangling pointers at compile time.",
                "Aliasing XOR Mutability (`&T` vs `&mut T`) turns data races into compile-time errors without needing a garbage collector.",
                "Rust Futures are lazy state machines driven by `poll()`; never block inside a Tokio async task — offload heavy CPU/sync I/O via `spawn_blocking`.",
              ],
          mentalModel: isZh
            ? "Rust Borrow Checker 像在編譯期就幫你做完最嚴格的讀寫鎖審查（RWLock at Compile Time），上線後零 Runtime 開銷。"
            : "The Rust Borrow Checker is a compile-time RWLock: pay the strictness upfront to get zero-GC speed and zero data races in production.",
          mermaidDiagram:
            "flowchart LR\n  Code[Rust Source + 'a Lifetimes] --> BC[Borrow Checker: Shared &T XOR Exclusive &mut T]\n  BC --> Async[Zero-Cost Future State Machine]\n  Async --> Tokio[Tokio Runtime: Non-Blocking Poll + spawn_blocking]",
          quizzes: [
            {
              id: "q-rust-1",
              prompt: isZh
                ? "在 Tokio `async fn` 裡直接呼叫耗時的同步檔案壓縮或 `std::thread::sleep` 會造成什麼問題？"
                : "What happens if you run a heavy blocking CPU loop or `std::thread::sleep` directly inside a Tokio `async fn`?",
              options: isZh
                ? [
                    "Rust 編譯器會自動幫它開新執行緒",
                    "它會霸佔 Tokio 的非同步 Worker Thread，讓排在同一個執行緒上的其他幾千個請求全部卡死延遲飆升 — 應改用 `tokio::task::spawn_blocking`",
                    "會自動轉成 JavaScript Promise",
                  ]
                : [
                    "Rust automatically spawns a dedicated OS thread",
                    "It starves the Tokio worker thread and stalls thousands of concurrent tasks sharing that thread — offload via `tokio::task::spawn_blocking`",
                    "It reduces memory usage",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "Tokio 靠少量執行緒協作式輪詢大量 Future；任何未讓出控制權的阻塞呼叫都會卡住整批任務。"
                : "Tokio multiplexes many tasks onto a small thread pool; blocking calls prevent polling other ready tasks until they finish.",
              xp_reward: 65,
            },
          ],
        },
      ],
    },
    {
      id: "yt-low-level",
      name: "Low Level",
      handle: "@LowLevelTV",
      channelUrl: "https://www.youtube.com/@LowLevelTV/videos",
      track: "rust_systems",
      tags: ["Memory Safety", "C / Rust", "CVE Breakdown", "OS Internals"],
      tagline: isZh
        ? "Low Level Academy 創辦人親講：Stack/Heap 記憶體佈局、Buffer Overflow 與真實重大資安 CVE 拆解"
        : "Low Level Academy founder breaking down Stack/Heap memory layouts, Use-After-Free bugs & real-world CVEs",
      avgSignal: 95,
      blockedCount: 0,
      stages: [
        {
          id: "lowlevel-memory-cve",
          stageNumber: 1,
          title: isZh
            ? "Memory Safety & Real CVE Breakdown: 為什麼 70% 高危漏洞都是記憶體錯誤（32 分鐘精華）"
            : "Memory Safety & Real CVE Breakdown: Why 70% of Severe CVEs Are Memory Bugs (32m Distilled)",
          videoUrl: "https://www.youtube.com/@LowLevelTV/videos",
          durationMins: 32,
          digestMins: 3,
          signalScore: 95,
          tldr: isZh
            ? "從 Stack Frame、Heap 分配器到真實高危 CVE，看懂 Buffer Overflow 與 Use-After-Free 如何把普通輸入變成遠端程式碼執行（RCE），以及為什麼業界全面推進記憶體安全語言與沙盒。"
            : "Trace how Stack frames and Heap allocators turn unchecked bounds or Use-After-Free bugs into Remote Code Execution (RCE), driving industry adoption of memory-safe languages and sandboxing.",
          keyTakeaways: isZh
            ? [
                "Stack 存函式局部變數與返回位址（極快、自動釋放）；Heap 存動態大小物件（需手動 `free` 或由 Ownership/GC 管理）。",
                "Buffer Overflow 寫穿邊界覆寫相鄰記憶體（甚至 Return Address）；Use-After-Free 讓舊指標操作已重新分配給別人的記憶體，造成權限提升或 RCE。",
                "實戰防禦三層：記憶體安全語言（Rust）＋ 邊界檢查與 Fuzzing ＋ 最小權限沙盒（就算底層函式庫爆 CVE 也關在籠子裡）。",
              ]
            : [
                "Stack stores fast, LIFO function frames and return addresses; Heap holds dynamic allocations managed via manual free, RAII/Ownership, or GC.",
                "Buffer Overflows overwrite adjacent memory/control data; Use-After-Free lets dangling pointers corrupt freshly reallocated objects into RCE.",
                "Defense in depth: memory-safe languages (Rust) + fuzzing/bounds checks + process sandboxing to contain native library CVEs.",
              ],
          mentalModel: isZh
            ? "寫上層 Web/AI 也要懂 Stack/Heap 與沙盒，因為你的 Python/Node 套件底層（影像、PDF、解析器）全是 C/C++ 原生碼。"
            : "Even high-level web/AI apps rely on native C/C++ parsers (PDF, image, ffmpeg) underneath — understanding memory safety explains why sandboxing matters.",
          mermaidDiagram:
            "flowchart LR\n  Input[Untrusted File / Packet] --> Parser[Native C/C++ Parser]\n  Parser -->|Unchecked Bounds| Bug[Buffer Overflow / UAF]\n  Bug --> Fix[Mitigate: Rust Bounds + Fuzzing + Sandbox]",
          quizzes: [
            {
              id: "q-ll-1",
              prompt: isZh
                ? "什麼是 Use-After-Free (UAF) 漏洞，為什麼在資安上極度危險？"
                : "What is a Use-After-Free (UAF) vulnerability and why is it critical in security?",
              options: isZh
                ? [
                    "忘記關閉免費試用帳號",
                    "一塊 Heap 記憶體已釋放並可能重新分配給其他物件，但程式仍保留舊指標繼續讀寫，攻擊者可藉此竄改物件結構或劫持控制流",
                    "CPU 溫度過高自動降頻",
                  ]
                : [
                    "Forgetting to cancel a free tier account",
                    "Memory on the heap is freed and potentially reallocated, yet a dangling pointer still reads/writes it, letting attackers corrupt objects or hijack execution",
                    "CPU thermal throttling under load",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "這正是 Rust 靠 Ownership 在編譯期直接根除的核心漏洞類型之一。"
                : "Dangling pointers accessing reallocated heap chunks are a top browser/kernel exploit vector — eliminated at compile time by Rust ownership.",
              xp_reward: 60,
            },
          ],
        },
      ],
    },
    {
      id: "yt-hello-interview",
      name: "Hello Interview & Continuous Delivery",
      handle: "@hello_interview · @ContinuousDelivery",
      channelUrl: "https://www.youtube.com/@hello_interview/videos",
      track: "tech_jobs",
      tags: ["System Design Interview", "Rubric", "TDD & CI/CD", "AU Offers"],
      tagline: isZh
        ? "澳洲與遠端大廠面試必刷：System Design 高分評分表 + Dave Farley 軟體工程紀律（CI/CD 與 TDD）"
        : "High-signal interview execution: System Design grading rubrics + Dave Farley's CI/CD & TDD engineering craft",
      avgSignal: 96,
      blockedCount: 0,
      stages: [
        {
          id: "hello-interview-sd-rubric",
          stageNumber: 1,
          title: isZh
            ? "System Design 面試高分模板：從需求界定到瓶頸深度拆解（55 分鐘精華）"
            : "System Design Interview Playbook: Requirements to Deep-Dive Bottlenecks (55m Distilled)",
          videoUrl: "https://www.youtube.com/@hello_interview/videos",
          durationMins: 55,
          digestMins: 3,
          signalScore: 96,
          tldr: isZh
            ? "面試官給「Strong Hire」看的不是你畫出多少個 AWS 圖示，而是 45 分鐘內能不能按節奏推進：需求界定 → 核心實體與 API → 基礎能跑架構 → 針對 2–3 個真實瓶頸做深度取捨。"
            : "Strong Hire in System Design isn't drawing 20 AWS boxes; it's pacing 45 minutes cleanly: clarify requirements -> core entities/API -> working high-level design -> deep dive on 2–3 real bottlenecks.",
          keyTakeaways: isZh
            ? [
                "前 5 分鐘鎖死範圍：只列 3–4 個核心功能需求 ＋ 關鍵非功能需求（CAP 取捨、延遲 p99、讀寫比），不要一開始就亂畫 Kafka。",
                "先畫出最簡能跑的 High-Level Design（Client → API → Service → DB），確認主流程跑得通再擴展。",
                "真正拉開分差的是最後 20 分鐘 Deep Dive：主動點出「熱點 Key 怎麼解？重試冪等怎麼做？高併發鎖怎麼避免死鎖？」，並講出方案 A vs B 的真實取捨。",
                "加上 Dave Farley 的 CI/CD 視角：主動提到「怎麼測、怎麼監控指標、怎麼安全灰度上線與回滾」，直接展現 Mid/Senior 工程成熟度。",
              ]
            : [
                "Spend the first 5 mins bounding scope: 3–4 core functional requirements + key non-functionals (consistency vs latency, read/write ratio).",
                "Ship a simple working end-to-end High-Level Design first before introducing queues, caches, or sharding.",
                "Win the Strong Hire in the final 20-min Deep Dive: proactively attack 2–3 real bottlenecks (hot keys, race conditions, idempotency) with clear Option A vs B trade-offs.",
                "Bonus seniority signal (Continuous Delivery): mention observability metrics, automated tests, and safe rollback strategy.",
              ],
          mentalModel: isZh
            ? "面試官想找的是「能一起解決線上問題的同事」，不是背架構圖的機器 — 每個多加的元件（Redis/Kafka）都要先講出「沒有它哪裡會爆」。"
            : "Never add Redis or Kafka without first proving where the simpler architecture breaks under load.",
          mermaidDiagram:
            "flowchart LR\n  Req[1. Bound Requirements 5m] --> API[2. Entities & API 5m] --> HLD[3. Simple Working HLD 15m] --> Deep[4. Deep-Dive 2-3 Bottlenecks + Trade-offs 20m]",
          quizzes: [
            {
              id: "q-hi-1",
              prompt: isZh
                ? "在 45 分鐘 System Design 面試中，什麼時候才應該引入 Redis 快取或 Kafka 訊息佇列？"
                : "During a 45-minute System Design interview, when should you introduce Redis caching or a Kafka queue?",
              options: isZh
                ? [
                    "一開始白板空白就先全部畫上去顯得專業",
                    "等最簡端對端架構畫完後，針對具體量化瓶頸（例如讀寫比 100:1 或尖峰寫入削峰）說明「沒有它哪裡會爆」再引入",
                    "永遠不要提快取或佇列",
                  ]
                : [
                    "Draw them immediately on a blank board to look senior",
                    "Only after the baseline end-to-end flow works, tying each component to a concrete bottleneck (e.g. 100:1 read load or spiky async fan-out)",
                    "Never mention caches or queues",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "無端引入分散式元件反而會被面試官追問「那快取失效跟訊息重複怎麼辦？」；先簡後繁、用瓶頸驅動演進才是最高分答法。"
                : "Prematurely adding distributed components invites unnecessary failure-mode traps; bottleneck-driven evolution demonstrates real engineering judgment.",
              xp_reward: 65,
            },
          ],
        },
      ],
    },
  ];
}

function inferTrack(domain: string): Exclude<ChannelTrack, "all"> {
  if (domain === "ai_workflow") return "ai_engineering";
  if (domain === "rust_systems") return "rust_systems";
  if (domain === "reverse_eng") return "networking_it";
  if (domain === "dsa_algorithms") return "tech_jobs";
  return "software_dev";
}

/**
 * Merges live YouTube concepts synced from `learnforge digest` (`snapshot.json`)
 * into the curated Channel Worlds so newly digested videos appear automatically.
 */
export function buildChannelWorlds(
  concepts: ConceptSummary[],
  quizzes: StoredQuiz[],
  lang: Lang,
): ChannelWorld[] {
  const worlds = getCuratedChannelWorlds(lang).map((w) => ({
    ...w,
    stages: [...w.stages],
  }));

  const ytConcepts = concepts.filter(
    (c) => c.source_url.includes("youtube.com") || c.source_url.includes("youtu.be"),
  );

  for (const c of ytConcepts) {
    const durationMins = c.duration_secs ? Math.max(1, Math.round(c.duration_secs / 60)) : 45;
    const relatedQuizzes: ChannelQuiz[] = quizzes
      .filter((q) => q.concept_slug === c.slug)
      .map((q) => ({
        id: q.id,
        prompt: q.prompt,
        options: q.options,
        correct_index: q.correct_index,
        explanation: q.explanation,
        xp_reward: q.xp_reward,
      }));

    const existing = worlds.find(
      (w) => w.name.toLowerCase() === c.source_name.toLowerCase(),
    );

    const stage: ChannelStage = {
      id: `live-${c.slug}`,
      stageNumber: existing ? existing.stages.length + 1 : 1,
      title: c.title,
      videoUrl: c.source_url,
      durationMins,
      digestMins: 3,
      signalScore: c.signal_score,
      tldr: c.tldr,
      keyTakeaways:
        c.key_takeaways && c.key_takeaways.length > 0
          ? c.key_takeaways
          : [c.tldr, c.mental_model],
      mentalModel: c.mental_model,
      mermaidDiagram: c.mermaid_diagram,
      quizzes: relatedQuizzes,
      isLiveIngested: true,
    };

    if (existing) {
      if (!existing.stages.some((s) => s.videoUrl === stage.videoUrl)) {
        existing.stages.unshift(stage);
        existing.stages.forEach((s, idx) => {
          s.stageNumber = idx + 1;
        });
      }
    } else {
      worlds.unshift({
        id: `live-ch-${c.source_name.toLowerCase().replace(/[^a-z0-9]+/g, "-")}`,
        name: c.source_name,
        handle: "YouTube",
        channelUrl: c.source_url,
        track: inferTrack(c.skill_domain),
        tagline:
          lang === "zh"
            ? "由 LearnForge 自動抓取並通過 Anti-Slop 品質濾網的訂閱頻道"
            : "Auto-ingested YouTube channel verified by LearnForge Anti-Slop Shield",
        avgSignal: c.signal_score,
        blockedCount: 0,
        stages: [stage],
      });
    }
  }

  return worlds;
}

export interface DailySpotlight {
  dateLabel: string;
  world: ChannelWorld;
  stage: ChannelStage;
  motivation: string;
  whatsNewTag: string;
}

/**
 * Deterministically picks one fresh high-signal stage per calendar day so
 * opening LearnForge each morning delivers a crisp "What's New & Worth Learning" nudge.
 */
export function getDailySpotlight(worlds: ChannelWorld[], lang: Lang): DailySpotlight | null {
  const allPairs: { world: ChannelWorld; stage: ChannelStage }[] = [];
  for (const w of worlds) {
    for (const s of w.stages) {
      allPairs.push({ world: w, stage: s });
    }
  }
  if (allPairs.length === 0) return null;

  const now = new Date();
  const dateLabel = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, "0")}-${String(now.getDate()).padStart(2, "0")}`;
  const daySeed = now.getFullYear() * 372 + (now.getMonth() + 1) * 31 + now.getDate();

  // Prioritize Hot & Emerging + high-signal picks cleanly across days.
  const pick = allPairs[daySeed % allPairs.length];
  const isZh = lang === "zh";
  const motivationsZh = [
    "只需 3 分鐘！今天吸收 1 個高訊噪概念，比滑 2 小時 AI 焦慮短片強十倍。",
    "每天通關 1 關，澳洲面試官聊到新名詞時你能直接講出底層取捨！",
    "拒絕 AI 灌水焦慮：只花 3 分鐘吃下真正值得學的硬核知識，馬上拿 XP 延續 Streak。",
  ];
  const motivationsEn = [
    "Just 3 minutes today: 1 high-signal concept beats 2 hours of AI hype doomscrolling.",
    "Clear 1 stage daily so you can explain real engineering trade-offs fluently in AU/Remote interviews.",
    "Zero hype, pure leverage: absorb today's distilled pick and keep your learning streak alive.",
  ];
  const list = isZh ? motivationsZh : motivationsEn;

  return {
    dateLabel,
    world: pick.world,
    stage: pick.stage,
    motivation: list[daySeed % list.length],
    whatsNewTag:
      pick.world.track === "hot_emerging"
        ? isZh
          ? "🔥 今日熱門新詞"
          : "🔥 Hot Term Today"
        : isZh
          ? "⚡ 今日最值得學"
          : "⚡ Worth Learning Today",
  };
}
