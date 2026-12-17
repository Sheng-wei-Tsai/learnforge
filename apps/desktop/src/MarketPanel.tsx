import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { toast as sonnerToast } from "sonner";
import { GENERATE_COPY, type Lang } from "./i18n";
import { MarketJobActions, type GeneratePhase, type RowLane } from "./marketGenerate";
import "./market-panel.css";

const LIST_CAP = 40;

type Focus = "AU" | "TW" | "US";
type MarketPref = "auto" | Focus;
type ModeFilter = "all" | "remote" | "hybrid" | "onsite" | "unknown";
type LevelFilter = "all" | "junior" | "intern";

type MarketJob = {
  region: string;
  mode: string;
  level: string;
  company: string;
  title: string;
  location: string;
  url: string;
  skills: string[];
  updated: string;
  can_open: boolean;
};

type GenerateResult = {
  out_dir: string;
  files: string[];
};

type GenRecord = { phase: GeneratePhase; outDir?: string };

type MarketBoard = {
  as_of: string;
  source_present: boolean;
  message: string | null;
  confirmed_count: number;
  unconfirmed_count: number;
  confirmed: MarketJob[];
  unconfirmed: MarketJob[];
  skills: { skill: string; count: number }[];
};

const US_ZONES = new Set([
  "America/New_York",
  "America/Detroit",
  "America/Indiana/Indianapolis",
  "America/Indiana/Knox",
  "America/Indiana/Marengo",
  "America/Indiana/Petersburg",
  "America/Indiana/Tell_City",
  "America/Indiana/Vevay",
  "America/Indiana/Vincennes",
  "America/Indiana/Winamac",
  "America/Kentucky/Louisville",
  "America/Kentucky/Monticello",
  "America/Chicago",
  "America/Menominee",
  "America/North_Dakota/Beulah",
  "America/North_Dakota/Center",
  "America/North_Dakota/New_Salem",
  "America/Denver",
  "America/Boise",
  "America/Phoenix",
  "America/Los_Angeles",
  "America/Anchorage",
  "America/Juneau",
  "America/Metlakatla",
  "America/Nome",
  "America/Sitka",
  "America/Yakutat",
  "America/Adak",
  "Pacific/Honolulu",
]);

function autoFocus(): Focus | null {
  const tz = Intl.DateTimeFormat().resolvedOptions().timeZone || "";
  if (tz.startsWith("Australia/") && tz.length > "Australia/".length) return "AU";
  if (tz === "Asia/Taipei") return "TW";
  if (US_ZONES.has(tz)) return "US";
  return null;
}

function parsePref(raw: string): MarketPref {
  if (raw === "AU" || raw === "TW" || raw === "US" || raw === "auto") return raw;
  return "auto";
}

function inTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

function emptyBoard(): MarketBoard {
  return {
    as_of: "",
    source_present: false,
    message: null,
    confirmed_count: 0,
    unconfirmed_count: 0,
    confirmed: [],
    unconfirmed: [],
    skills: [],
  };
}

export function MarketPanel({ lang }: { lang: Lang }) {
  const zh = lang === "zh";
  const detected = useMemo(autoFocus, []);
  const [pref, setPref] = useState<MarketPref>("auto");
  const [mode, setMode] = useState<ModeFilter>("all");
  const [level, setLevel] = useState<LevelFilter>("all");
  const [query, setQuery] = useState("");
  const [board, setBoard] = useState<MarketBoard>(emptyBoard);
  const [gen, setGen] = useState<Record<string, GenRecord>>({});
  const searchGen = useRef(0);
  const focus: Focus | null = pref === "auto" ? detected : pref;

  const pullPref = useCallback(async () => {
    if (!inTauri()) return;
    try {
      const raw = await invoke<string>("read_market_region");
      setPref(parsePref(raw));
    } catch {
      /* keep the last preference */
    }
  }, []);

  const load = useCallback(async () => {
    if (!focus || !inTauri()) return;
    const gen = ++searchGen.current;
    try {
      const next = await invoke<MarketBoard>("market_review", { focus, mode, level, query });
      if (gen !== searchGen.current) return;
      setBoard(next);
    } catch (err) {
      if (gen !== searchGen.current) return;
      setBoard({ ...emptyBoard(), message: String(err) });
    }
  }, [focus, mode, level, query]);

  useEffect(() => {
    void pullPref();
    const onFocus = () => {
      void pullPref();
    };
    window.addEventListener("focus", onFocus);
    return () => window.removeEventListener("focus", onFocus);
  }, [pullPref]);

  useEffect(() => {
    void load();
  }, [load]);

  async function choose(next: string) {
    if (next !== "auto" && next !== "AU" && next !== "TW" && next !== "US") return;
    setPref(next);
    try {
      await invoke("write_market_region", { value: next });
    } catch (err) {
      sonnerToast.error(String(err));
    }
  }

  async function refresh() {
    await pullPref();
    await load();
  }

  async function openUrl(job: MarketJob) {
    if (!job.can_open) {
      await copyUrl(job.url);
      return;
    }
    try {
      await invoke("open_market_url", { url: job.url });
    } catch (err) {
      sonnerToast.error(String(err));
    }
  }

  async function copyUrl(url: string) {
    try {
      await navigator.clipboard.writeText(url);
      sonnerToast.success(zh ? "已複製連結" : "Copied link");
    } catch (err) {
      sonnerToast.error(String(err));
    }
  }

  async function generate(job: MarketJob) {
    setGen((prev) => ({ ...prev, [job.url]: { phase: { kind: "running" } } }));
    try {
      const result = await invoke<GenerateResult>("generate_application", { jobUrl: job.url });
      const folder = result.out_dir.split(/[\\/]/).filter(Boolean).pop();
      setGen((prev) => ({
        ...prev,
        [job.url]: { phase: { kind: "done", files: result.files, folder }, outDir: result.out_dir },
      }));
    } catch (err) {
      setGen((prev) => ({
        ...prev,
        [job.url]: { phase: { kind: "error", message: String(err) } },
      }));
    }
  }

  async function reveal(url: string) {
    const outDir = gen[url]?.outDir;
    if (!outDir) return;
    try {
      await invoke("reveal_path", { path: outDir });
    } catch (err) {
      setGen((prev) => ({
        ...prev,
        [url]: { phase: { kind: "error", message: String(err) }, outDir },
      }));
    }
  }

  async function openIndex() {
    if (!focus) return;
    try {
      await invoke("open_market_index", { focus });
    } catch (err) {
      sonnerToast.error(String(err));
    }
  }

  const summary = !focus
    ? zh
      ? "請選擇 AU / TW / US"
      : "Choose AU / TW / US"
    : board.source_present
      ? `${board.as_of} · ${focus} ${board.confirmed_count}${zh ? " 則" : ""} · ${zh ? "未確認" : "unconfirmed"} ${board.unconfirmed_count}`
      : board.message || (zh ? "尚無市場檔" : "No market file");

  if (!inTauri()) return null;

  return (
    <details className="market-panel">
      <summary>
        <span className="market-panel-title">{zh ? "市場與遠端職缺" : "Market & remote roles"}</span>
        <span className="market-panel-meta">{summary}</span>
      </summary>
      <div className="market-panel-body">
        <p className="market-note">
          {zh
            ? "時區只是市場代理：Australia/* 視為 AU，Asia/Taipei 視為 TW，已知的美國時區視為 US。其他時區必須手動選。選擇寫入共用的 market-region.txt（auto、AU、TW、US），可改回 auto。這不代表居留或工作權。"
            : "Timezone is only a market proxy: Australia/* maps to AU, Asia/Taipei to TW, and a fixed US timezone list to US. Any other zone must be chosen. The choice is saved in the shared market-region.txt as auto, AU, TW, or US, and can return to auto. It is not residence or work rights."}
        </p>
        <p className="market-note">
          {zh
            ? "全球遠端可能限制工時、時區或工作權。請自行查證。這份清單不保證可以申請或錄取。UNKNOWN 分開列出，不算已確認。其他國家限定的職缺不會混進來。"
            : "Global remote roles may restrict hours, timezone, or work rights. Verify them yourself. This list does not promise you can apply or be hired. UNKNOWN stays separate and is not confirmed. Roles locked to another country stay out."}
        </p>
        <div className="market-controls">
          <select aria-label={zh ? "市場" : "Market"} value={pref} onChange={(e) => void choose(e.target.value)}>
            <option value="auto">{zh ? "自動" : "Auto"}{detected ? ` (${detected})` : ""}</option>
            <option value="AU">AU</option>
            <option value="TW">TW</option>
            <option value="US">US</option>
          </select>
          <select aria-label={zh ? "工作型態" : "Work mode"} value={mode} onChange={(e) => setMode(e.target.value as ModeFilter)}>
            <option value="remote">{zh ? "只看遠端" : "Remote only"}</option>
            <option value="all">{zh ? "全部型態" : "All modes"}</option>
            <option value="hybrid">{zh ? "混合" : "Hybrid"}</option>
            <option value="onsite">{zh ? "到辦公室" : "Onsite"}</option>
            <option value="unknown">{zh ? "型態不明" : "Mode unknown"}</option>
          </select>
          <select aria-label={zh ? "層級" : "Level"} value={level} onChange={(e) => setLevel(e.target.value as LevelFilter)}>
            <option value="all">{zh ? "全部層級" : "All levels"}</option>
            <option value="junior">{zh ? "初級" : "Junior"}</option>
            <option value="intern">{zh ? "實習" : "Intern"}</option>
          </select>
          <input
            value={query}
            placeholder={zh ? "搜尋公司、職稱、技能" : "Search company, title, skills"}
            onChange={(e) => setQuery(e.target.value)}
          />
          <button type="button" className="btn-ghost" onClick={() => void refresh()}>
            {zh ? "重新讀取" : "Refresh"}
          </button>
          <button type="button" className="btn-ghost" onClick={() => void openIndex()}>
            {zh ? "開啟市場頁" : "Open market page"}
          </button>
        </div>
        {board.skills.length > 0 && (
          <div className="market-skills">
            {board.skills.map((skill) => (
              <span key={skill.skill} className="market-skill">
                {skill.skill} {skill.count}
              </span>
            ))}
          </div>
        )}
        {!focus && <p className="market-note">{zh ? "這個時區無法自動對應，請先選 AU、TW 或 US。" : "This timezone cannot be mapped. Choose AU, TW, or US."}</p>}
        {board.message && <p className="market-note">{board.message}</p>}
        <JobList
          zh={zh}
          lang={lang}
          lane="confirmed"
          title={zh ? `已對上 ${focus ?? "—"} 或全球遠端` : `Matched ${focus ?? "—"} or global remote`}
          total={board.confirmed_count}
          jobs={board.confirmed}
          gen={gen}
          onOpen={openUrl}
          onCopy={copyUrl}
          onGenerate={generate}
          onReveal={reveal}
        />
        <p className="market-kicker">{zh ? "未確認地區（UNKNOWN）" : "Unconfirmed region (UNKNOWN)"}</p>
        <JobList
          zh={zh}
          lang={lang}
          lane="review"
          title=""
          total={board.unconfirmed_count}
          jobs={board.unconfirmed}
          gen={gen}
          onOpen={openUrl}
          onCopy={copyUrl}
          onGenerate={generate}
          onReveal={reveal}
        />
      </div>
    </details>
  );
}

function capLabel(zh: boolean, total: number, shown: number): string {
  if (total > shown) {
    return zh ? `清單上限 ${LIST_CAP}，顯示 ${shown} / ${total}` : `list cap ${LIST_CAP}, showing ${shown} of ${total}`;
  }
  return String(shown);
}

function JobList({
  zh,
  lang,
  lane,
  title,
  total,
  jobs,
  gen,
  onOpen,
  onCopy,
  onGenerate,
  onReveal,
}: {
  zh: boolean;
  lang: Lang;
  lane: RowLane;
  title: string;
  total: number;
  jobs: MarketJob[];
  gen: Record<string, GenRecord>;
  onOpen: (job: MarketJob) => void;
  onCopy: (url: string) => void;
  onGenerate: (job: MarketJob) => void;
  onReveal: (url: string) => void;
}) {
  if (jobs.length === 0) {
    return title ? <p className="market-note">{title} · 0</p> : null;
  }
  return (
    <div className="market-list">
      {title && (
        <p className="market-note">
          {title} · {capLabel(zh, total, jobs.length)}
        </p>
      )}
      {!title && total > jobs.length && <p className="market-note">{capLabel(zh, total, jobs.length)}</p>}
      {jobs.map((job) => (
        <article key={`${job.company}-${job.title}-${job.updated}`} className="market-row">
          <div>
            <strong>
              {job.company} · {job.title}
            </strong>
            <div className="muted">
              {job.region} · {job.mode} · {job.level}
              {job.location ? ` · ${job.location}` : ""} · {job.updated}
            </div>
          </div>
          <div className="market-row-actions">
            <button type="button" className="btn-ghost" onClick={() => onOpen(job)}>
              {job.can_open ? (zh ? "開啟" : "Open") : zh ? "複製" : "Copy"}
            </button>
            {job.can_open && (
              <button type="button" className="btn-ghost" onClick={() => onCopy(job.url)}>
                {zh ? "複製" : "Copy"}
              </button>
            )}
          </div>
          <MarketJobActions
            lane={lane}
            copy={GENERATE_COPY[lang]}
            phase={gen[job.url]?.phase ?? { kind: "idle" }}
            onGenerate={() => onGenerate(job)}
            onReveal={() => onReveal(job.url)}
          />
        </article>
      ))}
    </div>
  );
}
