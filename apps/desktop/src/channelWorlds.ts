import type { Lang } from "./i18n";
import type { ConceptSummary, SlopBlockedRecord, StoredQuiz } from "./types";

export type ChannelTrack = "all" | "ai_engineering" | "software_dev" | "networking_it" | "tech_jobs";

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
        id: "slop-1",
        source_name: "AI Hype Daily (Blocked)",
        title: "RIP CODERS!!! THIS NEW AI JUST KILLED SOFTWARE ENGINEERING FOREVER!!!",
        url_or_path: "https://youtube.com",
        signal_score: 18,
        reasons: ["clickbait/hype title phrase: 'rip coders'", "excessive ALL-CAPS title formatting", "excessive punctuation spam"],
        blocked_at: "2026-12-04T08:15:00Z",
      },
      {
        id: "slop-2",
        source_name: "Prompt Guru Hacks (Blocked)",
        title: "You're Using AI Wrong! Secret Prompt to Quit Your Job with Zero Coding",
        url_or_path: "https://youtube.com",
        signal_score: 22,
        reasons: ["clickbait/hype title phrase: 'secret prompt'", "clickbait/hype title phrase: 'zero coding'", "no concrete technical signals"],
        blocked_at: "2026-12-04T07:40:00Z",
      },
      {
        id: "slop-3",
        source_name: "100x Dev Clips (Blocked)",
        title: "Make $10,000 Passive Income with AI Wrappers Overnight (Watch Before Deleted)",
        url_or_path: "https://youtube.com",
        signal_score: 14,
        reasons: ["clickbait/hype title phrase: 'passive income with ai'", "clickbait/hype title phrase: 'ai wrapper'"],
        blocked_at: "2026-12-03T22:10:00Z",
      },
    ];
  }
  return [
    {
      id: "slop-1",
      source_name: "AI Hype Daily（已攔截）",
      title: "RIP CODERS!!! THIS NEW AI JUST KILLED SOFTWARE ENGINEERING FOREVER!!!",
      url_or_path: "https://youtube.com",
      signal_score: 18,
      reasons: ["標題命中誇張恐嚇詞：'rip coders'", "過度全大寫聳動排版", "無實質架構或程式碼訊號"],
      blocked_at: "2026-12-04T08:15:00Z",
    },
    {
      id: "slop-2",
      source_name: "Prompt Guru Hacks（已攔截）",
      title: "You're Using AI Wrong! Secret Prompt to Quit Your Job with Zero Coding",
      url_or_path: "https://youtube.com",
      signal_score: 22,
      reasons: ["命中低訊噪比詞：'secret prompt'、'zero coding'", "缺乏實測基準、程式碼或工程取捨"],
      blocked_at: "2026-12-04T07:40:00Z",
    },
    {
      id: "slop-3",
      source_name: "100x Dev Clips（已攔截）",
      title: "Make $10,000 Passive Income with AI Wrappers Overnight (Watch Before Deleted)",
      url_or_path: "https://youtube.com",
      signal_score: 14,
      reasons: ["命中賣課/套殼話術：'passive income with ai'、'ai wrapper'", "低於品質門檻 70/100"],
      blocked_at: "2026-12-03T22:10:00Z",
    },
  ];
}

export function getCuratedChannelWorlds(lang: Lang): ChannelWorld[] {
  const isZh = lang === "zh";
  return [
    {
      id: "yt-andrej-karpathy",
      name: "Andrej Karpathy",
      handle: "@AndrejKarpathy",
      channelUrl: "https://www.youtube.com/@AndrejKarpathy/videos",
      track: "ai_engineering",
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
      tagline: isZh
        ? "一線工程團隊（Anthropic / OpenAI / Vercel）實戰分享：Agents、MCP、Evals，拒絕純炒作"
        : "Production talks from Anthropic, Vercel & AI builders on Agents, MCP, and Evals — zero hype",
      avgSignal: 93,
      blockedCount: 2,
      stages: [
        {
          id: "aie-effective-agents-mcp",
          stageNumber: 1,
          title: isZh
            ? "Building Effective AI Agents & MCP in Production（1h 08m 精華）"
            : "Building Effective AI Agents & MCP in Production (1h 08m Distilled)",
          videoUrl: "https://www.youtube.com/@aiDotEngineer/videos",
          durationMins: 68,
          digestMins: 3,
          signalScore: 94,
          tldr: isZh
            ? "為什麼 80% 線上 AI 系統應該用「可預測的 Workflow + 工具呼叫」，而不是失控的多重自主 Agent，以及如何用 MCP 統一工具介面。"
            : "Why 80% of production AI apps win with deterministic workflows + clean tool schemas rather than over-engineered multi-agent graphs, unified via MCP.",
          keyTakeaways: isZh
            ? [
                "先分清 Workflow（固定編排路徑，成本與延遲可預測）vs Agent（模型動態決定下一步，只用在開放式探索）。",
                "工具介面設計（Tool Ergonomics）比換模型更有效：參數少、錯誤訊息清楚、給範例，模型失誤率直接砍半。",
                "Model Context Protocol (MCP) 讓一個工具伺服器能同時接進 Claude Code、Cursor、Antigravity，避免 N×M 重複串接。",
              ]
            : [
                "Distinguish deterministic Workflows (predictable latency/cost) from open-ended Agents (dynamic tool loops); start simple before adding autonomy.",
                "Tool design (clear schemas, actionable error messages, minimal params) often improves reliability more than upgrading the base model.",
                "MCP turns N×M custom tool integrations into a single JSON-RPC contract reusable across Claude, Cursor, and Antigravity.",
              ],
          mentalModel: isZh
            ? "能用 50 行明確管線解決的事，不要塞 5 個互相聊天的 Agent；複雜度只有在 Eval 數據證明不夠用時才往上加。"
            : "Never deploy 5 chatting agents when a 50-line deterministic workflow passes your evals.",
          mermaidDiagram:
            "flowchart LR\n  Input --> Router{Task Predictable?}\n  Router -->|Yes| WF[Deterministic Workflow + Guardrails]\n  Router -->|Open-ended| Loop[Bounded Agent Loop + MCP Tools]\n  WF --> Eval[Golden Eval Suite]\n  Loop --> Eval",
          quizzes: [
            {
              id: "q-aie-1",
              prompt: isZh
                ? "什麼時候才應該從固定 Workflow 升級成自主 Agent Loop？"
                : "When should you upgrade from a deterministic Workflow to an autonomous Agent loop?",
              options: isZh
                ? [
                    "專案第一天就該塞滿 Multi-Agent 框架",
                    "當任務步驟無法事先寫死（例如除錯未知 repo），且已經有步驟上限與 Eval 驗證時",
                    "當你想增加 API 帳單時",
                  ]
                : [
                    "On Day 1 for every feature",
                    "Only when required steps cannot be hardcoded upfront AND you have iteration caps plus automated evals",
                    "Whenever latency does not matter",
                  ],
              correct_index: 1,
              explanation: isZh
                ? "多餘的自主循環會放大延遲、費用與出錯率；先用簡單 Workflow，僅在開放式問題加上有上限、有 Eval 的 Agent。"
                : "Unnecessary autonomy multiplies cost, latency, and failure modes; add bounded agency only when evals justify it.",
              xp_reward: 55,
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
      name: "IBM Technology & ByteByteGo",
      handle: "@IBMTechnology · @ByteByteGo",
      channelUrl: "https://www.youtube.com/@ByteByteGo/videos",
      track: "software_dev",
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
  ];
}

function inferTrack(domain: string): Exclude<ChannelTrack, "all"> {
  if (domain === "ai_workflow") return "ai_engineering";
  if (domain === "reverse_eng" || domain === "rust_systems") return "networking_it";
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
