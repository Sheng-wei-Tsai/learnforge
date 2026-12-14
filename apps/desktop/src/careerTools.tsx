import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import "./career-tools.css";

type Lang = "zh" | "en";

type ApplicationRow = {
  file_name: string;
  company: string;
  role: string;
  applied?: string | null;
  status: string;
  bucket: string;
  next?: string | null;
};

type Contact = {
  id: string;
  company: string;
  role: string;
  name: string;
  last_contact: string;
  notes: string;
  next_action: string;
};

type WeekMetric = {
  week_start: string;
  impressions: number | null;
  views: number | null;
  searches: number | null;
  connections: number | null;
  source: "manual" | "sync";
  observed_on: string | null;
  recorded_at: string | null;
  status: "manual" | "partial" | "complete";
};

type WeekTrend = {
  week_start: string;
  impressions_delta: number | null;
  views_delta: number | null;
  searches_delta: number | null;
  connections_delta: number | null;
};

type ReminderItem = {
  file_name: string;
  company: string;
  role: string;
  milestone: number;
  due_on: string;
  kind: string;
};

type PremiumView = {
  id: string;
  kind: string;
  start: string;
  end: string;
  cost_aud: number;
  replies: number;
  interviews: number;
  cost_per_reply: number | null;
  cost_per_interview: number | null;
};

type RadarRepo = {
  repo: {
    name: string;
    description: string;
    html_url: string;
    language: string;
    pushed_at: string;
  };
  draft: string;
};

type CareerView = {
  contacts: Contact[];
  weeks: WeekMetric[];
  trends: WeekTrend[];
  reminders: { overdue: ReminderItem[]; next: ReminderItem[]; assumptions: string[] };
  premium: PremiumView[];
  radar: RadarRepo[];
  radar_fetched_at: string | null;
  radar_error: string | null;
  sync_error: string | null;
};

const emptyContact = {
  id: "",
  company: "",
  role: "",
  name: "",
  last_contact: "",
  notes: "",
  next_action: "",
};

function nativeApp(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

function money(value: number | null, zh: boolean): string {
  if (value === null) return zh ? "尚無結果" : "no result yet";
  return `A$${value.toFixed(2)}`;
}

function signed(value: number | null): string {
  if (value === null) return "—";
  return value > 0 ? `+${value}` : `${value}`;
}

function metricText(value: number | null): string {
  return value === null ? "—" : String(value);
}

function countField(value: number | null): string {
  return value === null ? "" : String(value);
}

function countText(raw: string): string {
  return raw.replace(/\D/g, "").slice(0, 6);
}

function costText(raw: string): string {
  return raw.replace(/[^\d.]/g, "").match(/^\d{0,6}(\.\d{0,2})?/)?.[0] ?? "";
}

function parseCount(text: string): number | null {
  if (!/^\d+$/.test(text)) return null;
  const value = Number(text);
  return Number.isSafeInteger(value) ? value : null;
}

function parseCost(text: string): number | null {
  if (!/^\d+(\.\d{1,2})?$/.test(text)) return null;
  const value = Number(text);
  return Number.isFinite(value) ? value : null;
}

export function CareerTools({
  lang,
  applications,
  onRefresh,
}: {
  lang: Lang;
  applications: ApplicationRow[];
  onRefresh?: () => void;
}) {
  const zh = lang === "zh";
  const native = nativeApp();
  const [view, setView] = useState<CareerView | null>(null);
  const [error, setError] = useState("");
  const [contact, setContact] = useState(emptyContact);
  const [week, setWeek] = useState({
    week_start: "",
    impressions: "0",
    views: "0",
    searches: "0",
    connections: "0",
  });
  const [premium, setPremium] = useState({
    id: "",
    kind: "trial",
    start: "",
    end: "",
    cost_aud: "0",
    replies: "0",
    interviews: "0",
  });
  const [drafts, setDrafts] = useState<Record<string, string>>({});
  const [notice, setNotice] = useState("");

  const sources = applications
    .filter((row) => !(row.next ?? "").trim())
    .map((row) => ({
      file_name: row.file_name,
      company: row.company,
      role: row.role,
      applied: row.applied ?? null,
      status: row.status,
      bucket: row.bucket,
    }));
  const applicationKey = applications
    .map((row) => `${row.file_name}:${row.status}:${row.applied ?? ""}:${row.next ?? ""}`)
    .join("|");

  async function run(op: Record<string, unknown>): Promise<boolean> {
    setError("");
    const kind = String(op.op ?? "");
    try {
      const next = await invoke<CareerView>("career_tools", {
        op: { ...op, applications: sources },
      });
      setView(next);
      if (kind === "load" || kind === "refresh_radar" || kind === "save_draft") {
        const savedRepo = kind === "save_draft" ? String(op.repo ?? "") : "";
        const previous = view?.radar ?? [];
        setDrafts((current) => {
          const merged: Record<string, string> = {};
          for (const item of next.radar) {
            const local = current[item.repo.name];
            const saved = previous.find((row) => row.repo.name === item.repo.name)?.draft;
            const edited = local !== undefined && local !== (saved ?? local);
            merged[item.repo.name] =
              item.repo.name === savedRepo || !edited ? item.draft : local;
          }
          return merged;
        });
      }
      if (kind === "ack_reminder") onRefresh?.();
      if (kind === "save_draft") setNotice(zh ? "草稿已儲存" : "Draft saved");
      else if (kind.startsWith("upsert_") || kind.startsWith("delete_")) setNotice(zh ? "已儲存" : "Saved");
      return true;
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
      return false;
    }
  }

  useEffect(() => {
    if (!native) return;
    void run({ op: "load" });
    // Reload when the application list identity changes.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [native, applicationKey]);

  const t = zh
    ? {
        title: "求職工具",
        native: "這些工具只存在這台 Mac 的 LearnForge 選單列 app。",
        crm: "招募聯絡人",
        metrics: "LinkedIn 每週數字",
        follow: "跟進提醒",
        roi: "Premium 報酬",
        radar: "作品雷達",
        save: "儲存",
        del: "刪除",
        ack: "知道了",
        refresh: "重新整理公開專案",
        copy: "複製草稿",
        company: "公司",
        role: "職稱",
        name: "姓名",
        last: "上次聯絡",
        notes: "備註",
        next: "下一步",
        week: "週一日期",
        impressions: "曝光",
        views: "瀏覽",
        searches: "搜尋",
        connections: "連結",
        overdue: "已到期",
        upcoming: "下一次",
        none: "目前沒有。",
        assumptions: "假設",
        metricOrder: "順序：曝光 / 瀏覽 / 搜尋 / 連結。差額只算相鄰週、且兩邊都有數字。缺值顯示 —。",
        reloadSync: "重新讀取同步",
        sourceManual: "手動",
        sourceSync: "每週同步",
        statusPartial: "部分",
        statusComplete: "完整",
        syncHint: "曝光、瀏覽、搜尋是 7 日合計。連結是當下快照。同一週手動數字優先。",
        manual: "跟進要自己記。國定假日照算工作日，不會自動跳過。",
        dated: "已指定日期的提醒由流程處理。",
        copied: "已複製",
        invalidNumber: "請輸入有效數字。",
        kind: "方案",
        start: "開始",
        end: "結束",
        cost: "實際費用 AUD",
        replies: "回覆數",
        interviews: "面試數",
        perReply: "每次回覆",
        perInterview: "每次面試",
        cached: "上次整理",
        edit: "編輯",
      }
    : {
        title: "Career tools",
        native: "These tools live only in the LearnForge menu-bar app on this Mac.",
        crm: "Recruiter CRM",
        metrics: "Weekly LinkedIn metrics",
        follow: "Follow-up reminders",
        roi: "Premium ROI",
        radar: "Portfolio radar",
        save: "Save",
        del: "Delete",
        ack: "Acknowledge",
        refresh: "Refresh public repos",
        copy: "Copy draft",
        company: "Company",
        role: "Role",
        name: "Name",
        last: "Last contact",
        notes: "Notes",
        next: "Next action",
        week: "Week of",
        impressions: "Impressions",
        views: "Views",
        searches: "Searches",
        connections: "Connections",
        overdue: "Overdue",
        upcoming: "Next",
        none: "None right now.",
        assumptions: "Assumptions",
        metricOrder: "Order: impressions / views / searches / connections. Deltas use only the next week when both numbers exist. Missing stays —.",
        reloadSync: "Reload sync",
        sourceManual: "Manual",
        sourceSync: "Weekly sync",
        statusPartial: "Partial",
        statusComplete: "Complete",
        syncHint: "Impressions, views, and searches are 7-day totals. Connections are a snapshot. A manual row wins that week.",
        manual: "Follow-ups are manual. Public holidays still count as business days.",
        dated: "Explicitly dated reminders are handled by the pipeline.",
        copied: "Copied",
        invalidNumber: "Enter a valid number.",
        kind: "Plan",
        start: "Start",
        end: "End",
        cost: "Actual cost AUD",
        replies: "Replies",
        interviews: "Interviews",
        perReply: "Per reply",
        perInterview: "Per interview",
        cached: "Last refresh",
        edit: "Edit",
      };

  return (
    <div className="career-tools">
      <strong>{t.title}</strong>
      {!native && <p className="muted">{t.native}</p>}
      {notice && <p className="muted">{notice}</p>}
      {error && <p className="muted">{error}</p>}

      <details>
        <summary>{t.crm} ({view?.contacts.length ?? 0})</summary>
        {native && (
          <>
            <div className="career-grid">
              <label>{t.company}<input value={contact.company} onChange={(e) => setContact({ ...contact, company: e.target.value })} /></label>
              <label>{t.role}<input value={contact.role} onChange={(e) => setContact({ ...contact, role: e.target.value })} /></label>
              <label>{t.name}<input value={contact.name} onChange={(e) => setContact({ ...contact, name: e.target.value })} /></label>
              <label>{t.last}<input type="date" value={contact.last_contact} onChange={(e) => setContact({ ...contact, last_contact: e.target.value })} /></label>
              <label className="career-note">{t.notes}<textarea value={contact.notes} onChange={(e) => setContact({ ...contact, notes: e.target.value })} /></label>
              <label>{t.next}<input value={contact.next_action} onChange={(e) => setContact({ ...contact, next_action: e.target.value })} /></label>
            </div>
            <div className="career-actions">
              <button
                className="btn-ghost"
                onClick={() =>
                  void run({
                    op: "upsert_contact",
                    contact: { ...contact, id: contact.id || null },
                  }).then((ok) => {
                    if (ok) setContact(emptyContact);
                  })
                }
              >
                {t.save}
              </button>
            </div>
            {(view?.contacts ?? []).map((row) => (
              <div className="career-row" key={row.id}>
                <div>
                  <strong>{row.name}</strong> · {row.company} {row.role}
                  <div className="muted">{row.last_contact} · {row.next_action}</div>
                  <div>{row.notes}</div>
                </div>
                <div className="career-actions">
                  <button className="btn-ghost" onClick={() => setContact(row)}>{t.edit}</button>
                  <button className="btn-ghost" onClick={() => void run({ op: "delete_contact", id: row.id })}>{t.del}</button>
                </div>
              </div>
            ))}
          </>
        )}
      </details>

      <details>
        <summary>{t.metrics} ({view?.weeks.length ?? 0})</summary>
        {native && (
          <>
            <div className="career-grid">
              <label>{t.week}<input type="date" value={week.week_start} onChange={(e) => setWeek({ ...week, week_start: e.target.value })} /></label>
              <label>{t.impressions}<input type="text" inputMode="numeric" pattern="[0-9]*" value={week.impressions} onChange={(e) => setWeek({ ...week, impressions: countText(e.target.value) })} /></label>
              <label>{t.views}<input type="text" inputMode="numeric" pattern="[0-9]*" value={week.views} onChange={(e) => setWeek({ ...week, views: countText(e.target.value) })} /></label>
              <label>{t.searches}<input type="text" inputMode="numeric" pattern="[0-9]*" value={week.searches} onChange={(e) => setWeek({ ...week, searches: countText(e.target.value) })} /></label>
              <label>{t.connections}<input type="text" inputMode="numeric" pattern="[0-9]*" value={week.connections} onChange={(e) => setWeek({ ...week, connections: countText(e.target.value) })} /></label>
            </div>
            <div className="career-actions">
              <button
                className="btn-ghost"
                onClick={() => {
                  const impressions = parseCount(week.impressions);
                  const views = parseCount(week.views);
                  const searches = parseCount(week.searches);
                  const connections = parseCount(week.connections);
                  if (impressions === null || views === null || searches === null || connections === null) {
                    setError(t.invalidNumber);
                    return;
                  }
                  void run({
                    op: "upsert_week",
                    week: { week_start: week.week_start, impressions, views, searches, connections },
                  });
                }}
              >
                {t.save}
              </button>
            </div>
            <div className="career-actions">
              <button className="btn-ghost" onClick={() => void run({ op: "load" })}>{t.reloadSync}</button>
            </div>
            <p className="muted">{t.syncHint}</p>
            <p className="muted">{t.metricOrder}</p>
            {view?.sync_error && <p className="muted">{view.sync_error}</p>}
            {(view?.weeks ?? []).map((row) => {
              const trend = view?.trends.find((item) => item.week_start === row.week_start);
              const status = row.status === "manual"
                ? t.sourceManual
                : row.status === "complete"
                  ? t.statusComplete
                  : t.statusPartial;
              const when = row.recorded_at || row.observed_on || "";
              return (
                <div className="career-row" key={row.week_start}>
                  <div>
                    <strong>{row.week_start}</strong>
                    <div className="muted">
                      {metricText(row.impressions)} / {metricText(row.views)} / {metricText(row.searches)} / {metricText(row.connections)}
                    </div>
                    <div className="muted">
                      {row.source === "manual" ? t.sourceManual : t.sourceSync}
                      {when ? ` · ${when}` : ""} · {status}
                    </div>
                    {trend && (
                      <div className="career-delta">
                        {signed(trend.impressions_delta)} / {signed(trend.views_delta)} / {signed(trend.searches_delta)} / {signed(trend.connections_delta)}
                      </div>
                    )}
                  </div>
                  <button
                    className="btn-ghost"
                    onClick={() =>
                      setWeek({
                        week_start: row.week_start,
                        impressions: countField(row.impressions),
                        views: countField(row.views),
                        searches: countField(row.searches),
                        connections: countField(row.connections),
                      })
                    }
                  >
                    {t.edit}
                  </button>
                </div>
              );
            })}
          </>
        )}
      </details>

      <details>
        <summary>
          {t.follow} ({view?.reminders.overdue.length ?? 0}/{view?.reminders.next.length ?? 0})
        </summary>
        {native && view && (
          <>
            <p className="muted">{t.overdue}</p>
            {view.reminders.overdue.length === 0 && <p className="muted">{t.none}</p>}
            {view.reminders.overdue.map((item) => (
              <div className="career-row" key={`${item.file_name}-${item.milestone}`}>
                <div>
                  <strong>{item.company}</strong> · {item.role}
                  <div className="muted">{item.milestone}d · {item.due_on}</div>
                </div>
                <button className="btn-ghost" onClick={() => void run({ op: "ack_reminder", file_name: item.file_name, milestone: item.milestone })}>
                  {t.ack}
                </button>
              </div>
            ))}
            <p className="muted">{t.upcoming}</p>
            {view.reminders.next.length === 0 && <p className="muted">{t.none}</p>}
            {view.reminders.next.map((item) => (
              <div className="career-row" key={`${item.file_name}-${item.milestone}`}>
                <div>
                  <strong>{item.company}</strong> · {item.role}
                  <div className="muted">{item.milestone}d · {item.due_on}</div>
                </div>
              </div>
            ))}
            <p className="muted">{t.manual}</p>
            <p className="muted">{t.dated}</p>
            <p className="muted">{t.assumptions}</p>
            {(zh
              ? [
                  "日期使用澳洲布里斯本（UTC+10，無日光節約）。",
                  "工作日為週一至週五。不跳過國定假日。",
                  "第 0 天是投遞日。提醒落在之後第 5 與第 10 個工作日。",
                  "只包含有投遞日、仍在等待回覆的申請。",
                  "已結束、被拒、無回應、面試與 Offer 視為已回覆或已完成。",
                  "已確認的提醒會隱藏。不會修改申請筆記。",
                ]
              : view.reminders.assumptions
            ).map((line) => (
              <p className="muted" key={line}>{line}</p>
            ))}
          </>
        )}
      </details>

      <details>
        <summary>{t.roi} ({view?.premium.length ?? 0})</summary>
        {native && (
          <>
            <div className="career-grid">
              <label>
                {t.kind}
                <select value={premium.kind} onChange={(e) => setPremium({ ...premium, kind: e.target.value })}>
                  <option value="trial">trial</option>
                  <option value="paid">paid</option>
                </select>
              </label>
              <label>{t.start}<input type="date" value={premium.start} onChange={(e) => setPremium({ ...premium, start: e.target.value })} /></label>
              <label>{t.end}<input type="date" value={premium.end} onChange={(e) => setPremium({ ...premium, end: e.target.value })} /></label>
              <label>{t.cost}<input type="text" inputMode="decimal" value={premium.cost_aud} onChange={(e) => setPremium({ ...premium, cost_aud: costText(e.target.value) })} /></label>
              <label>{t.replies}<input type="text" inputMode="numeric" pattern="[0-9]*" value={premium.replies} onChange={(e) => setPremium({ ...premium, replies: countText(e.target.value) })} /></label>
              <label>{t.interviews}<input type="text" inputMode="numeric" pattern="[0-9]*" value={premium.interviews} onChange={(e) => setPremium({ ...premium, interviews: countText(e.target.value) })} /></label>
            </div>
            <div className="career-actions">
              <button
                className="btn-ghost"
                onClick={() => {
                  const cost = parseCost(premium.cost_aud);
                  const replies = parseCount(premium.replies);
                  const interviews = parseCount(premium.interviews);
                  if (cost === null || replies === null || interviews === null) {
                    setError(t.invalidNumber);
                    return;
                  }
                  void run({
                    op: "upsert_premium",
                    period: {
                      id: premium.id || null,
                      kind: premium.kind,
                      start: premium.start,
                      end: premium.end,
                      cost_aud: cost,
                      replies,
                      interviews,
                    },
                  }).then((ok) => {
                    if (ok) {
                      setPremium({ id: "", kind: "trial", start: "", end: "", cost_aud: "0", replies: "0", interviews: "0" });
                    }
                  });
                }}
              >
                {t.save}
              </button>
            </div>
            {(view?.premium ?? []).map((row) => (
              <div className="career-row" key={row.id}>
                <div>
                  <strong>{row.kind}</strong> · {row.start} → {row.end} · A${row.cost_aud.toFixed(2)}
                  <div className="muted">
                    {t.perReply}: {money(row.cost_per_reply, zh)} · {t.perInterview}: {money(row.cost_per_interview, zh)}
                  </div>
                </div>
                <div className="career-actions">
                  <button
                    className="btn-ghost"
                    onClick={() =>
                      setPremium({
                        id: row.id,
                        kind: row.kind,
                        start: row.start,
                        end: row.end,
                        cost_aud: String(row.cost_aud),
                        replies: String(row.replies),
                        interviews: String(row.interviews),
                      })
                    }
                  >
                    {t.edit}
                  </button>
                  <button className="btn-ghost" onClick={() => void run({ op: "delete_premium", id: row.id })}>{t.del}</button>
                </div>
              </div>
            ))}
          </>
        )}
      </details>

      <details>
        <summary>{t.radar} ({view?.radar.length ?? 0})</summary>
        {native && (
          <>
            <div className="career-actions">
              <button className="btn-ghost" onClick={() => void run({ op: "refresh_radar" })}>{t.refresh}</button>
            </div>
            {view?.radar_fetched_at && <p className="muted">{t.cached}: {view.radar_fetched_at}</p>}
            {view?.radar_error && <p className="muted">{view.radar_error}</p>}
            {(view?.radar ?? []).map((item) => (
              <div className="career-row" key={item.repo.name}>
                <div>
                  <strong>{item.repo.name}</strong>
                  <div className="muted">{item.repo.language} · {item.repo.html_url}</div>
                  <label className="career-note career-draft">
                    {zh ? "草稿" : "draft"}
                    <textarea
                      value={drafts[item.repo.name] ?? item.draft}
                      onChange={(e) => {
                        const value = e.target.value;
                        setDrafts((current) => ({ ...current, [item.repo.name]: value }));
                      }}
                    />
                  </label>
                  <div className="career-actions">
                    <button
                      className="btn-ghost"
                      onClick={() =>
                        void run({
                          op: "save_draft",
                          repo: item.repo.name,
                          draft: drafts[item.repo.name] ?? item.draft,
                        })
                      }
                    >
                      {t.save}
                    </button>
                    <button
                      className="btn-ghost"
                      onClick={() =>
                        void navigator.clipboard
                          .writeText(drafts[item.repo.name] ?? item.draft)
                          .then(() => setNotice(t.copied))
                          .catch((err) => setError(String(err)))
                      }
                    >
                      {t.copy}
                    </button>
                  </div>
                </div>
              </div>
            ))}
          </>
        )}
      </details>
    </div>
  );
}
