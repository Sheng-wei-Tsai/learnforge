import { useMemo, useState } from "react";
import {
  buildChannelWorlds,
  formatDuration,
  getDailySpotlight,
  getSeedSlopLog,
  TRACK_TAG_META,
  type ChannelQuiz,
  type ChannelTrack,
  type ChannelWorld,
} from "../channelWorlds";
import type { Lang } from "../i18n";
import type { ConceptSummary, SlopBlockedRecord, StoredQuiz } from "../types";
import { MermaidDiagram } from "./MermaidDiagram";

interface ChannelWorldsProps {
  lang: Lang;
  concepts: ConceptSummary[];
  quizzes: StoredQuiz[];
  slopLog: SlopBlockedRecord[];
  onStageCleared: (xp: number, stageTitle: string) => void;
}

const STORAGE_KEY = "learnforge_cleared_stages_v1";

function loadClearedStages(): string[] {
  if (typeof window === "undefined") return [];
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed.filter((x): x is string => typeof x === "string") : [];
  } catch {
    return [];
  }
}

export function ChannelWorlds({
  lang,
  concepts,
  quizzes,
  slopLog,
  onStageCleared,
}: ChannelWorldsProps) {
  const isZh = lang === "zh";
  const [track, setTrack] = useState<ChannelTrack>("all");
  const [showSlopLog, setShowSlopLog] = useState(false);
  const [clearedStages, setClearedStages] = useState<string[]>(loadClearedStages);
  const [selectedChannelId, setSelectedChannelId] = useState<string>("yt-hot-emerging-terms");
  const [selectedStageId, setSelectedStageId] = useState<string | null>(null);
  const [answers, setAnswers] = useState<Record<string, number>>({});
  const [notifyStatus, setNotifyStatus] = useState<string | null>(null);

  const worlds = useMemo(
    () => buildChannelWorlds(concepts, quizzes, lang),
    [concepts, quizzes, lang],
  );

  const dailySpotlight = useMemo(() => getDailySpotlight(worlds, lang), [worlds, lang]);

  const visibleWorlds = useMemo(
    () => (track === "all" ? worlds : worlds.filter((w) => w.track === track)),
    [worlds, track],
  );

  const activeWorld: ChannelWorld | undefined =
    visibleWorlds.find((w) => w.id === selectedChannelId) ?? visibleWorlds[0];

  const activeStage = useMemo(() => {
    if (!activeWorld) return undefined;
    return (
      activeWorld.stages.find((s) => s.id === selectedStageId) ?? activeWorld.stages[0]
    );
  }, [activeWorld, selectedStageId]);

  const effectiveSlopLog = slopLog.length > 0 ? slopLog : getSeedSlopLog(lang);

  const stats = useMemo(() => {
    const totalStages = worlds.reduce((acc, w) => acc + w.stages.length, 0);
    const totalMins = worlds.reduce(
      (acc, w) => acc + w.stages.reduce((sAcc, st) => sAcc + Math.max(0, st.durationMins - st.digestMins), 0),
      0,
    );
    const clearedCount = worlds.reduce(
      (acc, w) => acc + w.stages.filter((s) => clearedStages.includes(s.id)).length,
      0,
    );
    return {
      totalStages,
      savedHours: (totalMins / 60).toFixed(1),
      clearedCount,
      blockedTotal: effectiveSlopLog.length,
    };
  }, [worlds, clearedStages, effectiveSlopLog.length]);

  const markStageCleared = (stageId: string, stageTitle: string, xp: number) => {
    if (clearedStages.includes(stageId)) return;
    const next = [...clearedStages, stageId];
    setClearedStages(next);
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(next));
    onStageCleared(xp, stageTitle);
  };

  const handleAnswer = (stageId: string, stageTitle: string, stageQuizzes: ChannelQuiz[], q: ChannelQuiz, optIdx: number) => {
    if (answers[q.id] !== undefined) return;
    const nextAnswers = { ...answers, [q.id]: optIdx };
    setAnswers(nextAnswers);

    const allCorrect = stageQuizzes.every(
      (sq) => nextAnswers[sq.id] === sq.correct_index,
    );
    if (allCorrect) {
      const totalXp = stageQuizzes.reduce((acc, sq) => acc + sq.xp_reward, 0);
      markStageCleared(stageId, stageTitle, totalXp);
    }
  };

  const trackCounts = useMemo(() => {
    const counts: Record<ChannelTrack, number> = {
      all: worlds.length,
      hot_emerging: 0,
      ai_engineering: 0,
      software_dev: 0,
      networking_it: 0,
      rust_systems: 0,
      tech_jobs: 0,
    };
    for (const w of worlds) {
      counts[w.track] += 1;
    }
    return counts;
  }, [worlds]);

  const handleTestDailyNotification = async () => {
    if (!dailySpotlight) return;
    const title = isZh
      ? `LearnForge 今日新知 (${dailySpotlight.dateLabel})`
      : `LearnForge Daily Pick (${dailySpotlight.dateLabel})`;
    const body = `${dailySpotlight.whatsNewTag}: ${dailySpotlight.stage.title} — ${dailySpotlight.motivation}`;

    if (typeof window !== "undefined" && "Notification" in window) {
      try {
        const perm =
          Notification.permission === "granted"
            ? "granted"
            : await Notification.requestPermission();
        if (perm === "granted") {
          new Notification(title, { body });
          setNotifyStatus(
            isZh
              ? "✅ 已送出瀏覽器通知！Mac / iPhone 每日 08:30 & 19:30 自動推播請用下方 launchd 指令開啟。"
              : "✅ Browser notification sent! Enable automatic 08:30 & 19:30 Mac/iPhone pushes with `install-notify-launchd.sh`.",
          );
          return;
        }
      } catch {
        // Fallback to inline preview below.
      }
    }
    setNotifyStatus(`${title} · ${body}`);
  };

  const trackButtons: { key: ChannelTrack; label: string; cssClass: string }[] = [
    {
      key: "all",
      label: isZh ? `全部頻道 (${trackCounts.all})` : `All Channels (${trackCounts.all})`,
      cssClass: "track-tag-all",
    },
    ...(Object.values(TRACK_TAG_META).map((meta) => ({
      key: meta.key as ChannelTrack,
      label: `${isZh ? meta.labelZh : meta.labelEn} (${trackCounts[meta.key]})`,
      cssClass: meta.cssClass,
    }))),
  ];

  return (
    <section className="stack">
      {/* Daily What's New & Worth Learning Spotlight */}
      {dailySpotlight && (
        <div className="card daily-spotlight-card">
          <div className="card-head">
            <div className="badge-group">
              <span className="track-badge track-tag-hot">{dailySpotlight.whatsNewTag}</span>
              <span className="diff-badge">📅 {dailySpotlight.dateLabel}</span>
              <span className="signal-badge">Signal {dailySpotlight.stage.signalScore}/100</span>
            </div>
            <button
              type="button"
              className="btn-ghost"
              onClick={() => void handleTestDailyNotification()}
            >
              {isZh ? "🔔 測試今日推播通知" : "🔔 Test Daily Push"}
            </button>
          </div>
          <h3 className="spotlight-title">{dailySpotlight.stage.title}</h3>
          <p className="muted">{dailySpotlight.motivation}</p>
          <div className="hint-actions" style={{ marginTop: 10 }}>
            <button
              type="button"
              className="btn-primary"
              onClick={() => {
                setTrack("all");
                setSelectedChannelId(dailySpotlight.world.id);
                setSelectedStageId(dailySpotlight.stage.id);
              }}
            >
              {isZh
                ? `🚀 開始今日 ${dailySpotlight.stage.digestMins} 分鐘挑戰`
                : `🚀 Start Today's ${dailySpotlight.stage.digestMins}-Min Pick`}
            </button>
            <button
              type="button"
              className="btn-ghost"
              onClick={() => {
                setTrack("hot_emerging");
                setSelectedChannelId("yt-hot-emerging-terms");
                setSelectedStageId(null);
              }}
            >
              {isZh ? "🔥 逛全部熱門新詞 (Agent-Native / Software Factory)" : "🔥 Browse Hot Terms (Agent-Native / Software Factory)"}
            </button>
          </div>
          {notifyStatus && <p className="notify-preview-msg">{notifyStatus}</p>}
        </div>
      )}

      {/* Anti-Slop Shield Banner */}
      <div className="card slop-shield-card">
        <div className="card-head">
          <div className="badge-group">
            <span className="verdict-badge verdict-ready">
              {isZh ? "🛡️ Anti-Slop 品質濾網已啟動 (≥70分)" : "🛡️ Anti-Slop Shield Active (≥70/100)"}
            </span>
            <span className="diff-badge">
              {isZh
                ? `已濃縮 ${stats.totalStages} 部長片 · 省下 ${stats.savedHours} 小時`
                : `${stats.totalStages} long videos distilled · Saved ${stats.savedHours} hrs`}
            </span>
          </div>
          <button
            type="button"
            className="btn-ghost"
            onClick={() => setShowSlopLog((v) => !v)}
          >
            {showSlopLog
              ? isZh
                ? "收合攔截清單"
                : "Hide Blocked Log"
              : isZh
                ? `已攔截 ${stats.blockedTotal} 部 AI 垃圾片`
                : `Blocked ${stats.blockedTotal} AI-Slop Videos`}
          </button>
        </div>
        <p className="muted">
          {isZh
            ? "把你追蹤的 1～3.5 小時長影片（如 Andrej Karpathy、AI Engineer、Computerphile）先經過兩階段 Anti-Slop 濾網剔除標題黨與套殼廢片，再變成「一個頻道一個世界」的 3 分鐘重點＋闖關測驗。"
            : "Distills 1h–3.5h YouTube lectures (Andrej Karpathy, AI Engineer, Computerphile, etc.) through a two-stage Anti-Slop filter into channel-by-channel 3-minute Key Takeaways + Boss Quizzes."}
        </p>

        <div className="score-strip" style={{ marginTop: 10 }}>
          <div className="score-tile">
            <span>{isZh ? "已追蹤高訊噪頻道" : "High-Signal Channels"}</span>
            <strong>{worlds.length}</strong>
          </div>
          <div className="score-tile">
            <span>{isZh ? "已通關影片關卡" : "Stages Cleared"}</span>
            <strong>
              {stats.clearedCount} / {stats.totalStages}
            </strong>
          </div>
          <div className="score-tile">
            <span>{isZh ? "濃縮省下時間" : "Hours Saved"}</span>
            <strong>{stats.savedHours}h</strong>
          </div>
          <div className="score-tile">
            <span>{isZh ? "攔截 AI 垃圾片" : "Slop Blocked"}</span>
            <strong>{stats.blockedTotal}</strong>
          </div>
        </div>

        {showSlopLog && (
          <div className="slop-log-box">
            <h4>
              {isZh
                ? "🚫 Anti-Slop 攔截紀錄（絕不推播低品質標題黨）"
                : "🚫 Anti-Slop Rejection Log (Clickbait & Hype Filtered Out)"}
            </h4>
            {effectiveSlopLog.map((item) => (
              <div key={item.id} className="slop-row">
                <div className="card-head">
                  <span className="slop-score-pill">Signal {item.signal_score}/100</span>
                  <span className="muted">{item.source_name}</span>
                </div>
                <strong className="slop-title">{item.title}</strong>
                <div className="muted">{item.reasons.join(" · ")}</div>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Track Filter Pills (5 Color-Coded Category Tags) */}
      <div className="tag-bar">
        {trackButtons.map((tb) => (
          <button
            key={tb.key}
            type="button"
            className={`tag-pill ${tb.cssClass} ${track === tb.key ? "active" : ""}`}
            onClick={() => {
              setTrack(tb.key);
              setSelectedStageId(null);
            }}
          >
            {tb.label}
          </button>
        ))}
      </div>

      {/* Channel Worlds Selector Grid */}
      <div className="channel-grid">
        {visibleWorlds.map((w) => {
          const clearedInWorld = w.stages.filter((s) => clearedStages.includes(s.id)).length;
          const pct = Math.round((clearedInWorld / Math.max(1, w.stages.length)) * 100);
          const isSelected = activeWorld?.id === w.id;
          const totalMins = w.stages.reduce((acc, s) => acc + s.durationMins, 0);
          const trackMeta = TRACK_TAG_META[w.track];

          return (
            <button
              key={w.id}
              type="button"
              className={`channel-card ${isSelected ? "selected" : ""}`}
              onClick={() => {
                setSelectedChannelId(w.id);
                setSelectedStageId(w.stages[0]?.id ?? null);
              }}
            >
              <div className="card-head">
                <span className={`track-badge ${trackMeta.cssClass}`}>
                  {isZh ? trackMeta.labelZh : trackMeta.labelEn}
                </span>
                <span className="signal-badge">Signal {w.avgSignal}</span>
              </div>
              <h3>{w.name}</h3>
              <div className="muted channel-handle">
                {w.handle} · {formatDuration(totalMins, lang)}
              </div>
              {w.tags && w.tags.length > 0 && (
                <div className="inline-tags" style={{ marginBottom: 6 }}>
                  {w.tags.slice(0, 3).map((tg) => (
                    <span key={tg} className="mini-tag static-tag">
                      #{tg}
                    </span>
                  ))}
                </div>
              )}
              <div className="bar">
                <div className="fill fill-ready" style={{ width: `${pct}%` }} />
              </div>
              <div className="card-head">
                <small className="muted">
                  {isZh
                    ? `關卡進度 ${clearedInWorld}/${w.stages.length}`
                    : `Cleared ${clearedInWorld}/${w.stages.length}`}
                </small>
                <small className="muted">{pct}%</small>
              </div>
            </button>
          );
        })}
      </div>

      {/* Active Channel Stage Playground */}
      {activeWorld && activeStage && (
        <article className="card stage-arena">
          <div className="card-head">
            <div className="badge-group">
              <span className={`track-badge ${TRACK_TAG_META[activeWorld.track].cssClass}`}>
                {isZh
                  ? TRACK_TAG_META[activeWorld.track].labelZh
                  : TRACK_TAG_META[activeWorld.track].labelEn}
              </span>
              <span className="badge">{activeWorld.name}</span>
              <span className="signal-badge">Signal {activeStage.signalScore}/100</span>
              <span className="time-saved-pill">
                ⏱ {formatDuration(activeStage.durationMins, lang)} → {activeStage.digestMins}{" "}
                {isZh ? "分鐘精華" : "min digest"}
              </span>
            </div>
            <a
              className="btn-ghost link-btn"
              href={activeStage.videoUrl}
              target="_blank"
              rel="noreferrer"
            >
              {isZh ? "↗ 看原片 (YouTube)" : "↗ Watch Original"}
            </a>
          </div>

          <p className="muted">{activeWorld.tagline}</p>

          {/* Stage Selector Pills (1 -> 2 -> 3) */}
          <div className="stage-pill-row">
            {activeWorld.stages.map((st) => {
              const cleared = clearedStages.includes(st.id);
              const isCurrent = st.id === activeStage.id;
              return (
                <button
                  key={st.id}
                  type="button"
                  className={`stage-pill ${isCurrent ? "current" : ""} ${cleared ? "cleared" : ""}`}
                  onClick={() => setSelectedStageId(st.id)}
                >
                  {cleared ? "✅" : "▶"} {isZh ? `關卡 ${st.stageNumber}` : `Stage ${st.stageNumber}`}
                  <span className="muted"> ({formatDuration(st.durationMins, lang)})</span>
                </button>
              );
            })}
          </div>

          <h2 className="stage-title">{activeStage.title}</h2>
          <p className="tldr">{activeStage.tldr}</p>

          {/* Key Takeaways */}
          <div className="takeaways-box">
            <h4>
              {isZh
                ? "🎯 Key Takeaways（不用看 2 小時，3 分鐘吸收核心）"
                : "🎯 Key Takeaways (Skip the 2h Watch, Master in 3 Mins)"}
            </h4>
            <ol className="takeaways-list">
              {activeStage.keyTakeaways.map((point, idx) => (
                <li key={idx}>{point}</li>
              ))}
            </ol>
          </div>

          <p className="muted">
            <strong>{isZh ? "🧠 心智模型：" : "🧠 Mental Model:"}</strong> {activeStage.mentalModel}
          </p>

          {activeStage.mermaidDiagram && (
            <MermaidDiagram chart={activeStage.mermaidDiagram} />
          )}

          {/* Playable Boss Quiz */}
          {activeStage.quizzes.length > 0 ? (
            <div className="stage-quiz-box">
              <h4>
                {clearedStages.includes(activeStage.id)
                  ? isZh
                    ? "🏆 本關已通關！（可複習解析或挑戰下一關）"
                    : "🏆 Stage Cleared! (Review or advance to the next stage)"
                  : isZh
                    ? "⚔️ 關卡測驗（全部答對即可通關領 XP）"
                    : "⚔️ Stage Boss Quiz (Pass all questions to clear & earn XP)"}
              </h4>

              {activeStage.quizzes.map((q, qIdx) => {
                const chosen = answers[q.id];
                const isCorrect = chosen === q.correct_index;
                return (
                  <div key={q.id} className="stage-quiz-item">
                    <div className="card-head">
                      <strong>
                        Q{qIdx + 1}. {q.prompt}
                      </strong>
                      <span className="xp-badge">+{q.xp_reward} XP</span>
                    </div>
                    <div className="options">
                      {q.options.map((opt, oIdx) => {
                        let cls = "opt";
                        if (chosen !== undefined) {
                          if (oIdx === q.correct_index) cls += " correct";
                          else if (oIdx === chosen) cls += " wrong";
                        }
                        return (
                          <button
                            key={opt}
                            type="button"
                            className={cls}
                            disabled={chosen !== undefined}
                            onClick={() =>
                              handleAnswer(
                                activeStage.id,
                                activeStage.title,
                                activeStage.quizzes,
                                q,
                                oIdx,
                              )
                            }
                          >
                            {String.fromCharCode(65 + oIdx)}. {opt}
                          </button>
                        );
                      })}
                    </div>
                    {chosen !== undefined && (
                      <div className={`feedback ${isCorrect ? "ok" : "err"}`}>
                        <strong>{isZh ? "解析：" : "Explanation:"}</strong> {q.explanation}
                      </div>
                    )}
                  </div>
                );
              })}
            </div>
          ) : (
            <div className="hint-actions" style={{ marginTop: 12 }}>
              <button
                type="button"
                className="btn-primary"
                onClick={() => markStageCleared(activeStage.id, activeStage.title, 50)}
              >
                {clearedStages.includes(activeStage.id)
                  ? isZh
                    ? "✅ 已通關"
                    : "✅ Cleared"
                  : isZh
                    ? "✅ 吸收完成，標記本關通關 (+50 XP)"
                    : "✅ Mark Stage Cleared (+50 XP)"}
              </button>
            </div>
          )}

          {/* Next Stage CTA */}
          {activeWorld.stages.length > 1 && (
            <div className="card-footer" style={{ marginTop: 14 }}>
              <span className="muted">
                {isZh
                  ? `本頻道進度：${activeWorld.stages.filter((s) => clearedStages.includes(s.id)).length}/${activeWorld.stages.length} 關`
                  : `Channel Mastery: ${activeWorld.stages.filter((s) => clearedStages.includes(s.id)).length}/${activeWorld.stages.length}`}
              </span>
              <button
                type="button"
                className="btn-primary"
                onClick={() => {
                  const idx = activeWorld.stages.findIndex((s) => s.id === activeStage.id);
                  const next = activeWorld.stages[(idx + 1) % activeWorld.stages.length];
                  setSelectedStageId(next.id);
                }}
              >
                {isZh ? "下一關影片 →" : "Next Video Stage →"}
              </button>
            </div>
          )}
        </article>
      )}

      {/* CLI Sync Guide */}
      <div className="card">
        <h3>
          {isZh
            ? "⚡ 一鍵匯入你自己追蹤的全部 YouTube 頻道"
            : "⚡ Sync Your Own YouTube Subscriptions (Anti-Slop Auto-Filter)"}
        </h3>
        <p className="muted">
          {isZh
            ? "在 Mac 終端機執行下面任一指令，系統就會自動用 yt-dlp 抓長片字幕、用兩階段 Anti-Slop 過濾掉廢片，再濃縮成新的關卡同步到這個 App："
            : "Run either command on your Mac to pull long-video transcripts, filter out AI slop automatically, and sync new playable stages to this web/iPhone app:"}
        </p>
        <div className="cli-snippet-stack">
          <code>
            learnforge add-channel https://www.youtube.com/@AndrejKarpathy/videos --name &quot;Andrej Karpathy&quot; --domain ai_workflow
          </code>
          <code>
            learnforge import-youtube ~/Downloads/subscriptions.csv &amp;&amp; learnforge digest &amp;&amp; learnforge export-web
          </code>
        </div>
      </div>
    </section>
  );
}
