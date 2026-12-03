# Native macOS AI Learning Agent — PRD & Architecture Blueprint

> **Working Name**: `learnforge`（可依喜好改名，例如 `brainquest`、`devforge`、`knowledged`）
> **Target Repo Location**: `~/workspace/github.com/Sheng-wei-Tsai/projects/<repo-name>`（遵照 `WORKSPACE.md` 規範）
> **Core Integration**: 直接寫入並擴充既有 Obsidian Vault（`~/workspace/brain/`），索引 `courses/`、`resources/`，並監聽 `projects/`，完全相容 `graphify`。

---

## 1. 產品目標與 MVP 邊界

### 解決的核心痛點
1. **資訊過載與囤積焦慮**：YouTube（IBM Technology、Cloud X Berry、AI Engineer 等）、GitHub 熱門專案（Software Factory、Pstack、Matt Pocock workflow、REA）、System Design、AI 論文，加上本地 `courses/` 的課程越來越多，看過就忘或囤著沒讀。
2. **缺乏持續學習的正回饋**：長文閱讀門檻高，缺乏像遊戲闖關般的短期多巴胺激勵與清楚的進度感。
3. **學與用脫節**：寫專案時想不起來「其實 5 天前才學過某個剛好能套用的架構模式或 workflow」。

### MVP 核心範圍（Phase 1 + Phase 2）
- 每天自動從設定好的來源（YouTube RSS + 字幕、GitHub/主題雷達、本地 `courses/` 抽樣、`brain/raw/`）產出 **2–3 則精選知識卡 + 1 則本地課程活化卡**，整理成含 **Mermaid 圖表**與 **60–90 秒 YouTube 精華片段** 的 Obsidian Wiki。
- 透過 **Tauri v2 原生 macOS Menu Bar + 輕量視窗** 提供 **每日 3 階段闖關（5–15 分鐘）**、XP/Streak/技能樹，以及 **FSRS 3 天 / 7 天複習預習排程**。

### Explicit Non-Goals（明確不做，避免過度設計）
- ❌ 不重新造一個獨立的筆記編輯器（長文編輯交給既有 Obsidian `~/workspace/brain/`）。
- ❌ 不做跨平台（Windows/Linux）相容抽象，專注把 **Apple Silicon macOS 原生體驗**（`launchd`、FSEvents、Keychain、Notification Center、MLX/Ollama）做到極致。
- ❌ 不在 MVP 階段串接昂貴的生成式 AI 影片 API（如 Sora/Veo）；短片改採「YouTube 精華剪輯 → 進階 TTS + 圖表投影片合成」。
- ❌ 不做即時監控每次按鍵的侵入式追蹤；專案提示僅在 git/檔案有意義的邊界事件才低頻觸發。

---

## 2. 本機環境現況（已驗證）

本機工具鏈已高度就緒，幾乎不需重裝底層依賴：

| 工具 | 本機狀態 | 用途 |
| --- | --- | --- |
| `rustc` / `cargo` | ✅ `1.100.1`（Homebrew） | 核心 Daemon、CLI、MCP Server、Tauri Backend |
| `yt-dlp` | ✅ `/opt/homebrew/bin/yt-dlp` | YouTube 字幕擷取與 60–90s 精華片段下載 |
| `ffmpeg` | ✅ `/opt/homebrew/bin/ffmpeg` | 精華短片裁切與 Phase 4 圖解短影音合成 |
| `ollama` | ✅ `/usr/local/bin/ollama` | 本地 Embeddings、標籤分類、專案 diff 快速比對 |
| `sqlite3` | ✅ `/usr/bin/sqlite3` | 單一本地資料庫驗證與除錯 |
| `pnpm` + `node` | ⚠️ 預設 shell 為 Node `16.13.1` | 開發 Tauri v2 前端前需切換至已安裝的 **Node 22.12.0** |

---

## 3. 系統架構與資料流

### 3.1 高階元件架構

```mermaid
flowchart TD
    subgraph Sources["輸入來源 (Sources)"]
        YT["YouTube RSS + yt-dlp 字幕"]
        GH["GitHub / arXiv / HN 主題雷達"]
        LOCAL["本地 courses/ & resources/"]
        RAW["brain/raw/ 投遞箱"]
    end

    subgraph Daemon["Rust Background Daemon (launchd)"]
        SCHED["排程器 (每日 Digest / 3 & 7 天複習)"]
        INGEST["Ingestion Pipeline"]
        ROUTER["Hybrid AI Router"]
        SYNTH["Wiki & Quiz 合成器"]
        CLIP["Media Clipper (yt-dlp + ffmpeg)"]
        FSRS["FSRS 複習 + 遊戲化引擎"]
        WATCH["Project Radar (macOS FSEvents)"]
        MCP["Local MCP Server (stdio / HTTP)"]
    end

    subgraph Models["Hybrid AI 推理層"]
        OLLAMA["本地 Ollama / MLX (Embeddings + 專案比對)"]
        CLOUD["雲端 Claude / Gemini API (Wiki 統整 + 出題)"]
    end

    subgraph Storage["本地儲存"]
        DB["SQLite (FTS5 + sqlite-vec + FSRS + XP)"]
        VAULT["~/workspace/brain/ (Obsidian + graphify)"]
    end

    subgraph UI["原生 macOS 體驗"]
        TAURI["Tauri v2 App (Menu Bar + 闖關/Wiki/短片視窗)"]
        NOTIF["macOS Notification Center"]
        AGENTS["Claude Code / Cursor / Antigravity"]
    end

    Sources --> INGEST
    SCHED --> INGEST
    INGEST --> ROUTER
    ROUTER --> OLLAMA
    ROUTER --> CLOUD
    ROUTER --> SYNTH
    SYNTH --> CLIP
    SYNTH --> VAULT
    SYNTH --> DB
    DB --> FSRS
    FSRS --> TAURI
    FSRS --> NOTIF
    WATCH --> OLLAMA
    WATCH --> DB
    WATCH --> NOTIF
    DB --> MCP
    MCP --> AGENTS
    TAURI --> DB
    TAURI --> VAULT
```

### 3.2 寫專案時「概念主動提示」流程

```mermaid
sequenceDiagram
    participant Dev as 你在 projects/ 開發
    participant FS as macOS FSEvents (notify)
    participant LocalAI as 本地 Ollama (Embeddings)
    participant DB as SQLite (FTS5 + vec)
    participant OS as macOS 通知 / Menu Bar
    participant AI as Claude / Antigravity (via MCP)

    Dev->>FS: 切 branch / 新增模組 / 存檔暫停 2 分鐘
    FS->>LocalAI: 擷取檔名、imports、git diff 摘要 (零程式碼外傳)
    LocalAI->>DB: 混合檢索已學概念與課程筆記
    alt 相似度 > 門檻 且 未達每日提示上限 (<= 3/天)
        DB->>OS: 推送非侵入式提示卡片 (附帶概念連結與 +30 XP 確認按鈕)
        Dev->>OS: 點擊「這招有用」
        OS->>DB: 強化 FSRS 記憶分數 + 獎勵 XP
    end
    Dev->>AI: 在 IDE 規劃功能或 debug
    AI->>DB: 透過 MCP 呼叫 recall_learned_concepts(context)
    DB-->>AI: 回傳相關 Wiki 概念、圖表與過往課程筆記
```

---

## 4. Rust Cargo Workspace 結構設計

將核心邏輯與 Tauri UI 解耦，這樣 CLI、背景 Daemon、MCP Server 與桌面介面都能共享同一套 Rust crates：

```text
<repo-name>/
├── Cargo.toml                      # Rust workspace root
├── AGENTS.md / CLAUDE.md / PRD.md  # 專案 AI 工作流規範
├── config/
│   └── sources.toml                # 追蹤的 YouTube 頻道、GitHub 關鍵字、本地課程路徑
├── crates/
│   ├── core/                       # 資料模型、設定載入、錯誤型別
│   ├── storage/                    # SQLite (sqlx / rusqlite) + FTS5 + sqlite-vec + migrations
│   ├── ai/                         # Hybrid LLM Router (Ollama + Claude/Gemini) + 每日預算上限
│   ├── ingest/                     # YouTube RSS/yt-dlp、GitHub/arXiv、courses/ 與 brain/raw/ 掃描
│   ├── wiki/                       # Markdown + Mermaid 產出器（寫入 ~/workspace/brain/）
│   ├── media/                      # yt-dlp + ffmpeg 精華剪輯（Phase 4 擴充圖解短片）
│   ├── game/                       # FSRS 複習排程 (fsrs crate)、每日三關卡、XP/Streak/技能樹
│   ├── radar/                      # macOS FSEvents 監聽 projects/ + 去抖動/冷卻 + 語意比對
│   ├── mcp/                        # 本地 MCP Server（給 Claude Code / Cursor / Antigravity 用）
│   └── daemon/                     # 常駐背景服務 binary（launchd LaunchAgent + 本地 IPC API）
├── apps/
│   ├── cli/                        # CLI 工具（forge digest / review / hint / status）
│   └── desktop/                    # Tauri v2 原生 macOS App（Menu Bar + React/Vite/Tailwind UI）
└── scripts/
    └── install-launchd.sh          # 安裝 ~/Library/LaunchAgents/com.shengwei.learnforge.plist
```

### 關鍵 Rust Crates 選型
- **Async / HTTP**: `tokio`, `reqwest`, `axum`（本機 daemon IPC / webhook）
- **Database**: `rusqlite`（bundled SQLite + FTS5）+ `sqlite-vec`（單檔向量檢索，無需額外跑 Qdrant/Docker）
- **Spaced Repetition**: `fsrs`（Rust 官方 FSRS 演算法實作）
- **File Watching**: `notify` + `notify-debouncer-mini`（macOS 原生 FSEvents 後端）
- **Desktop**: `tauri` v2 + `tauri-plugin-notification` + `tauri-plugin-autostart` + Menu Bar Tray
- **MCP**: `rmcp`（或標準 JSON-RPC stdio/SSE 輕量實作）
- **Secrets**: `keyring`（直接讀寫 macOS Keychain，API Key 絕不落明文進 repo）

---

## 5. 核心資料模型（SQLite Schema 設計）

```mermaid
erDiagram
    SOURCES ||--o{ ITEMS : produces
    ITEMS ||--o{ CONCEPTS : synthesizes
    CONCEPTS ||--|| FSRS_CARDS : schedules
    CONCEPTS ||--o{ QUIZZES : has
    CONCEPTS ||--o{ PROJECT_HINTS : triggers
    DAILY_QUESTS ||--o{ QUEST_STEPS : contains

    SOURCES {
        text id PK
        text kind "youtube_rss | github | arxiv | local_course | brain_raw"
        text name
        text url_or_path
        text skill_domain "ai_workflow | system_design | reverse_eng | rust | frontend"
        int enabled
    }

    ITEMS {
        text id PK
        text source_id FK
        text title
        text external_url
        text content_hash UK
        text transcript_path
        text clip_path
        text status "fetched | processed | skipped"
        datetime created_at
    }

    CONCEPTS {
        text id PK
        text item_id FK
        text slug UK
        text title
        text summary
        text skill_domain
        text wiki_path "relative to ~/workspace/brain/"
        text mermaid_diagram
        blob embedding "sqlite-vec vector"
        datetime learned_at
    }

    FSRS_CARDS {
        text concept_id PK
        real stability
        real difficulty
        int reps
        int lapses
        text state "new | learning | review | relearning"
        datetime due_at "calibrates Day 1 -> 3 -> 7 -> 21"
        datetime last_review_at
    }

    QUIZZES {
        text id PK
        text concept_id FK
        text question_type "mcq | scenario | spot_flaw | cross_link"
        text prompt
        text options_json
        text answer_explanation
        int xp_reward
    }

    DAILY_QUESTS {
        text date PK "YYYY-MM-DD"
        int xp_earned
        int streak_count
        int completed_stages "0..3"
    }

    PROJECT_HINTS {
        text id PK
        text project_name
        text file_context
        text concept_id FK
        real similarity_score
        text user_feedback "helpful | snoozed | dismissed"
        datetime shown_at
    }
```

---

## 6. 與既有 Workspace 的無縫整合規格

### 6.1 Obsidian Wiki 輸出格式（`~/workspace/brain/`）
不破壞你原本在 `brain/knowledge/youtube/` 的筆記，新增清晰、可被 Obsidian 與 `graphify` 直接索引的輸出規範：
- **每日闖關日報**：`~/workspace/brain/daily/YYYY-MM-DD.md`
  - 今日 3 關卡清單、新學概念連結 `[[topics/...]]`、今日 3/7 天複習清單、XP 與連勝紀錄。
- **常青知識卡**：`~/workspace/brain/topics/<slug>.md`
  - YAML Frontmatter：`id`, `domain`, `source_url`, `clip_path`, `review_stage`, `related_projects`, `tags`
  - 結構固定包含：
    1. **30 秒核心重點（TL;DR）**
    2. **系統 / 流程圖解（Mermaid）**
    3. **精華片段（本地 `.mp4` 嵌入或 YouTube `#t=` 時間戳）**
    4. **實戰對照：你可以怎麼用在 `gradland` / `devfolio-advisor` / `atelier-system-lab`**
    5. **關聯概念（`[[...]]` 雙向連結）**
- **自動更新 `graphify`**：每次產出完每日 Wiki 後，背景自動觸發輕量索引更新，讓知識圖譜維持最新。

### 6.2 Hybrid AI Router 與 macOS Resource Guard（效能防過載保護）
- **主力合成引擎 — Google AI Studio（Gemini API）**：
  - 善用你既有的 Google AI Studio Pro 額度，負責所有公開內容（YouTube、GitHub、論文、公開技術文章）的深度 Wiki 統整、Mermaid 架構圖與情境出題（不佔本機 GPU/RAM）。
- **輕量 / 私有任務 — 本機 Ollama（M3 Pro 36GB）**：
  - 僅負責簡單分類、本地 Embeddings（`bge-m3`）、私有專案 diff 摘要與離線備援。
  - 批次任務完成後一律送出 `keep_alive: "0"`，立刻釋放記憶體歸還給 macOS（在你的 `Stats.app` 選單列上能直接看到 RAM 瞬間回落）。
- **macOS Resource & Thermal Guard（`crates/guard`，對應 `Stats.app` 指標）**：
  - 與你安裝的 `/Applications/Stats.app` 讀取同一套 macOS 底層核心指標（`vm_stat`、`memory_pressure`、`sysctl` CPU/Load/Swap、`pmset` 電源與散熱壓力、`ollama` 程序 RSS/CPU），零額外負擔。
  - **執行前自動閘門（Pre-flight Check）**：每次呼叫本地模型前先檢查：
    - Memory Pressure 必須為 `Normal`（若為 Warning/Critical 則攔截）
    - 記憶體使用率 `< 75%`、CPU 使用率 `< 70%`、非低電量省電模式
  - **過載降級策略**：一旦超過安全門檻，公開任務自動降級轉給 **Gemini API**，私有任務則延後至系統閒置時執行，絕不拖慢你的開發效能。
  - **可觀測遙測（`telemetry_runs` 表）**：每次本地推理皆記錄前後 RAM、Ollama 峰值 RSS、CPU%、耗時與決策原因，隨時可用 `learnforge health` 檢查本地模型是否曾造成系統過載。

### 6.3 內建 MCP Server 工具契約
Daemon 提供本地 MCP Server，讓你的 Claude Code / Cursor / Antigravity 具備以下工具：
1. `recall_learned_concepts(query, current_files)`：依目前正在開發的程式碼/檔案，回傳最相關的已學概念與課程筆記。
2. `get_today_learning_brief()`：查詢今天學了什麼與待複習項目。
3. `mark_concept_applied(concept_id, project_name, note)`：當你在專案中實際用了某個概念，自動記錄到 Wiki 並給 **+50 XP** 實戰獎勵！
4. `drop_learning_seed(url_or_note)`：在跟 AI 聊天時隨時把好文章/repo 丟進隔天的學習排程。

---

## 7. 遊戲化與 3/7 天複習機制細則

### 每日 10 分鐘多巴胺迴圈
| 關卡 | 耗時 | 互動方式 | 獎勵 |
| --- | --- | --- | --- |
| **1. Scout（偵察）** | 2 分鐘 | 瀏覽 1 張今日圖解卡 + 看 60–90 秒精華短片 | `+20 XP` |
| **2. Boss Quiz（破關測驗）** | 3 分鐘 | 2–3 題實戰決策題（含連擊 Combo 倍率與音效回饋） | `+50 XP` |
| **3. Recall / Apply（複習或套用）** | 5 分鐘 | 完成今日到期的 3/7 天複習卡，或在專案中套用 1 個提示 | `+80~100 XP` |

### 五大技能樹（可自由增減）
1. **AI Engineering & Workflows**（Software Factory、Pstack、Matt Pocock workflow、MCP、Agent 架構）
2. **System Design & Distributed Systems**（IBM Technology、高併發、Queue、Cache、資料庫）
3. **Reverse Engineering & Deep Internals**（REA、底層原理、編譯與效能）
4. **Rust & Native Systems**（Rust、macOS 系統層、併發與記憶體模型）
5. **Frontend / UI & Craft**（FrontendMasters、設計系統、產品體驗）

### 3 天 / 7 天複習節奏（FSRS + 預習模式）
- **Day 0**：初學（Scout + Boss Quiz）。
- **Day 3（快速預習 / 圖表回想）**：只顯示 Mermaid 圖表（遮住關鍵節點），讓你花 30 秒回想核心機制。
- **Day 7（跨概念實戰題）**：AI 把 7 天前學的概念與這週其他主題（或你的某個課程/專案）結合出 1 題綜合應用題。
- **Day 21+**：由 FSRS 依你實際答題自信度（Again / Hard / Good / Easy）動態拉長間隔。

---

## 8. 分階段實施計畫（含每階段驗收標準）

### Phase 1：Rust 核心引擎 + 每日 Wiki 與精華剪輯（預計 1–2 週）
- **交付項目**：
  - 建立 Rust Cargo Workspace（`core`, `storage`, `ai`, `ingest`, `wiki`, `media`, `cli`, `daemon`）。
  - 實作 `sources.toml`（先預載你提到的 YouTube 頻道、AI workflow 主題與本地 `courses/` 路徑）。
  - 實作 YouTube RSS + `yt-dlp` 字幕抽取 + 精華 60–90 秒片段裁切（`ffmpeg`）。
  - 實作 Hybrid AI 合成器，產出含 Mermaid 圖表的 Wiki 至 `~/workspace/brain/`。
  - 設定 `launchd` 每日定時執行。
- **驗收標準（Verify）**：
  - 執行 `forge digest --dry-run` 與 `forge digest` 成功產出至少 1 篇外部 YouTube 知識卡 + 1 篇本地 `courses/` 知識卡。
  - 產出的 Markdown 在 Obsidian 正常渲染 Mermaid 圖表與影片片段，`sqlite3` 內有對應向量與 FTS5 索引。
  - `cargo test` 全綠。

### Phase 2：遊戲化闖關 + FSRS 3/7 天複習 + Tauri v2 原生 macOS App（預計 2 週）
- **交付項目**：
  - 整合 `fsrs` crate 與 Day 1/3/7/21 複習排程。
  - 實作 XP、Streak、5 大技能樹、每日三關卡 API。
  - 建立 Tauri v2 原生 macOS 應用（使用 Node 22 + pnpm + React + Tailwind + Mermaid renderer）：
    - **Menu Bar Popover**：一眼看今日進度、連勝天數、快速進入闖關或複習。
    - **主視窗**：今日闖關介面、互動圖表卡、內嵌短片播放器、技能樹儀表板。
    - 原生 macOS 通知提醒每日闖關與 3/7 天複習。
- **驗收標準（Verify）**：
  - 完整跑完一次 3 階段每日闖關，XP、Streak、技能樹與 FSRS 下次複習時間（Day 3）正確寫入 SQLite。
  - App 打包為原生 macOS `.app`，常駐記憶體低、開機自動啟動正常。

### Phase 3：專案概念雷達（FSEvents）+ 內建 MCP Server（預計 1 週）
- **交付項目**：
  - `radar` crate：透過 macOS FSEvents 監聽 `~/workspace/github.com/Sheng-wei-Tsai/projects/`，僅在 branch 切換、新檔案建立或存檔靜止 2 分鐘後觸發本地 Ollama embedding 比對。
  - 冷卻防打擾機制（每日最多 3 次、單一概念 14 天不重複提示、支援一鍵 Snooze）。
  - macOS 通知互動按鈕（「查看卡片」、「這招有用 +30 XP」、「忽略」）。
  - `mcp` crate：實作標準 MCP Server，註冊進 Claude Code / Cursor / Antigravity 設定檔。
- **驗收標準（Verify）**：
  - 在測試專案新增相關程式碼（例如寫一個 retry queue 或 agent workflow）後，在防抖動時間後正確收到 1 則對應概念的系統通知，且連續存檔不會重複洗版。
  - 在 AI 開發工具中透過 MCP 成功呼叫 `recall_learned_concepts` 並查到 `brain/` 的知識卡。

### Phase 4：自動合成 60 秒圖解複習短片（預計 1 週）
- **交付項目**：
  - 針對沒有影片來源的文章、GitHub Repo、論文或本地文字課程，將知識卡拆解為 4–5 頁視覺卡片（SVG/Mermaid 轉高解析圖）+ 結構化口播稿。
  - 接上 TTS（macOS 原生語音 / Edge-TTS / OpenAI TTS 可選）+ `ffmpeg` 合成 45–60 秒帶字幕的 `.mp4` 短片，直接顯示在 Tauri 闖關介面中。
- **驗收標準（Verify）**：
  - 給定一篇純文字 GitHub README（如 Matt Pocock workflow 或 REA 概念），能在 30 秒內本地合成一支可播放、音畫與字幕同步的 60 秒 `.mp4` 複習短片。

---

## 9. 風險與防護設計

1. **YouTube 字幕缺失或反爬阻擋**：優先走免費無配額限制的 YouTube Atom RSS；若影片無字幕，可降級用標題+描述+留言摘要，或僅標記待處理，不讓整個每日管線中斷。
2. **專案提示變成干擾噪音**：嚴格執行三道閘門——高相似度門檻、時間去抖動（非即時打字觸發）、每日上限 3 則與點選「忽略」即自動調降該主題權重。
3. **隱私與安全**：專案程式碼內容**只經過本地 Ollama** 做摘要與向量檢索，絕不將你的私有專案原始碼送往外部雲端 API；雲端 API Key 全數存於 **macOS Keychain**。
4. **Node 版本陷阱**：本機預設 shell 的 Node 為 `16.13.1`，專案需附上 `.nvmrc`（`22.12.0`）並在 `AGENTS.md` 明確標註前端建置前置條件。
