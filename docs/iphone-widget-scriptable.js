// LearnForge iPhone Home Screen Widget (for the free Scriptable iOS app)
// 1. Install "Scriptable" from the iOS App Store (free)
// 2. Tap "+" -> paste this entire file -> name it "LearnForge Job Hunt"
// 3. Long-press your iPhone Home Screen -> "+" -> Scriptable (Medium or Small) -> Select this script!

const SNAPSHOT_URL = "https://learnforge-alpha.vercel.app/snapshot.json";
const APP_URL = "https://learnforge-alpha.vercel.app";

async function loadSnapshot() {
  const req = new Request(SNAPSHOT_URL);
  req.timeoutInterval = 10;
  return await req.loadJSON();
}

function makeGradient() {
  const g = new LinearGradient();
  g.locations = [0, 1];
  g.colors = [new Color("#0b1120"), new Color("#1e1b4b")];
  return g;
}

async function createWidget() {
  const w = new ListWidget();
  w.backgroundGradient = makeGradient();
  w.setPadding(12, 14, 12, 14);
  w.url = APP_URL;

  let data;
  try {
    data = await loadSnapshot();
  } catch (err) {
    const t = w.addText("LearnForge offline");
    t.textColor = new Color("#f87171");
    t.font = Font.boldSystemFont(13);
    return w;
  }

  const jh = data.job_hunt || {};
  const projects = data.projects || [];
  const nextDeploy = projects.find((p) => p.ready_to_deploy && !p.live_url);

  // Header row
  const header = w.addStack();
  header.layoutHorizontally();
  header.centerAlignContent();

  const title = header.addText("🎯 BRISBANE JOB HUNT");
  title.textColor = new Color("#38bdf8");
  title.font = Font.boldSystemFont(11);

  header.addSpacer();

  const weekly = header.addText(
    `本週 ${jh.applied_this_week ?? 0}/${jh.weekly_target ?? 10}`
  );
  weekly.textColor =
    (jh.applied_this_week ?? 0) >= (jh.weekly_target ?? 10)
      ? new Color("#34d399")
      : new Color("#fbbf24");
  weekly.font = Font.boldSystemFont(11);

  w.addSpacer(6);

  // Scores strip
  const scoreRow = w.addStack();
  scoreRow.layoutHorizontally();
  const scoresText = scoreRow.addText(
    `Resume ${jh.resume_score ?? "-"}  ·  LI ${jh.linkedin_score ?? "-"}  ·  GH ${jh.github_score ?? "-"}`
  );
  scoresText.textColor = new Color("#f8fafc");
  scoresText.font = Font.boldSystemFont(15);

  w.addSpacer(5);

  // Follow-up & next action
  const action = w.addText(
    jh.followups_due > 0
      ? `📩 到期 Follow-up: ${jh.followups_due} 筆`
      : `📌 ${jh.next_action || "精準投遞 2 份職缺並更新 funnel.csv"}`
  );
  action.textColor = jh.followups_due > 0 ? new Color("#fbbf24") : new Color("#cbd5e1");
  action.font = Font.systemFont(11);
  action.lineLimit = 2;

  if (config.widgetFamily !== "small") {
    w.addSpacer(5);
    const shipLine = w.addText(
      nextDeploy
        ? `🚀 待部署: ${nextDeploy.name} (${nextDeploy.completeness_pct}%)`
        : `⚡ Streak ${data.status?.current_streak ?? 0}d · XP ${data.status?.total_xp ?? 0}`
    );
    shipLine.textColor = new Color("#34d399");
    shipLine.font = Font.mediumSystemFont(11);
    shipLine.lineLimit = 1;
  }

  return w;
}

const widget = await createWidget();
if (config.runsInWidget) {
  Script.setWidget(widget);
} else {
  await widget.presentMedium();
}
Script.complete();
