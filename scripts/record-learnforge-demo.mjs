#!/usr/bin/env node
/**
 * Records a real Computer-in-Use walkthrough demo of LearnForge using
 * local Google Chrome (CDP) + ffmpeg. Zero npm dependencies (Node 22+).
 */
import { spawn, spawnSync } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";

const REPO_ROOT = path.resolve(import.meta.dirname, "..");
const DIST_DIR = path.join(REPO_ROOT, "apps/desktop/dist");
const OUT_DOCS_MP4 = path.join(REPO_ROOT, "docs/demo/learnforge-demo.mp4");
const OUT_PUBLIC_MP4 = path.join(REPO_ROOT, "apps/desktop/public/demos/learnforge-demo.mp4");
const OUT_POSTER = path.join(REPO_ROOT, "docs/demo/learnforge-poster.png");
const CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const CDP_PORT = 9229;

const MIME = {
  ".html": "text/html; charset=utf-8",
  ".js": "application/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".webmanifest": "application/manifest+json",
};

function startStaticServer(rootDir) {
  return new Promise((resolve) => {
    const server = http.createServer((req, res) => {
      const urlPath = decodeURIComponent((req.url || "/").split("?")[0]);
      let filePath = path.join(rootDir, urlPath === "/" ? "index.html" : urlPath);
      if (!fs.existsSync(filePath) || fs.statSync(filePath).isDirectory()) {
        filePath = path.join(rootDir, "index.html");
      }
      const ext = path.extname(filePath);
      res.writeHead(200, { "Content-Type": MIME[ext] || "application/octet-stream" });
      fs.createReadStream(filePath).pipe(res);
    });
    server.listen(0, "127.0.0.1", () => {
      const { port } = server.address();
      resolve({ server, baseUrl: `http://127.0.0.1:${port}` });
    });
  });
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function connectCdp(port) {
  for (let i = 0; i < 40; i++) {
    try {
      const resp = await fetch(`http://127.0.0.1:${port}/json/list`);
      const targets = await resp.json();
      const page = targets.find((t) => t.type === "page" && t.webSocketDebuggerUrl);
      if (page) {
        const ws = new WebSocket(page.webSocketDebuggerUrl);
        await new Promise((res, rej) => {
          ws.addEventListener("open", res, { once: true });
          ws.addEventListener("error", rej, { once: true });
        });
        let seq = 1;
        const pending = new Map();
        ws.addEventListener("message", (ev) => {
          const msg = JSON.parse(ev.data.toString());
          if (msg.id && pending.has(msg.id)) {
            const { resolve, reject } = pending.get(msg.id);
            pending.delete(msg.id);
            if (msg.error) reject(new Error(msg.error.message));
            else resolve(msg.result);
          }
        });
        const send = (method, params = {}) =>
          new Promise((resolve, reject) => {
            const id = seq++;
            pending.set(id, { resolve, reject });
            ws.send(JSON.stringify({ id, method, params }));
          });
        return { ws, send };
      }
    } catch {
      // retry until Chrome boots
    }
    await sleep(250);
  }
  throw new Error("Timed out connecting to Chrome CDP");
}

async function main() {
  if (!fs.existsSync(DIST_DIR)) {
    throw new Error(`Missing built dist dir: ${DIST_DIR}`);
  }
  fs.mkdirSync(path.dirname(OUT_DOCS_MP4), { recursive: true });
  fs.mkdirSync(path.dirname(OUT_PUBLIC_MP4), { recursive: true });

  const framesDir = fs.mkdtempSync(path.join(os.tmpdir(), "lf-demo-frames-"));
  const profileDir = fs.mkdtempSync(path.join(os.tmpdir(), "lf-chrome-profile-"));
  const { server, baseUrl } = await startStaticServer(DIST_DIR);

  const chrome = spawn(
    CHROME,
    [
      "--headless=new",
      "--disable-gpu",
      "--no-sandbox",
      `--remote-debugging-port=${CDP_PORT}`,
      `--user-data-dir=${profileDir}`,
      "--window-size=1280,800",
      "about:blank",
    ],
    { stdio: "ignore" },
  );

  let frameIdx = 0;
  let cursorX = 640;
  let cursorY = 380;

  try {
    const { ws, send } = await connectCdp(CDP_PORT);
    await send("Page.enable");
    await send("Runtime.enable");
    await send("Emulation.setDeviceMetricsOverride", {
      width: 1280,
      height: 800,
      deviceScaleFactor: 1,
      mobile: false,
    });

    const evalJs = async (expression) => {
      const res = await send("Runtime.evaluate", {
        expression,
        awaitPromise: true,
        returnByValue: true,
      });
      return res?.result?.value;
    };

    const snap = async (count = 1) => {
      const { data } = await send("Page.captureScreenshot", { format: "png" });
      const buf = Buffer.from(data, "base64");
      for (let i = 0; i < count; i++) {
        const f = path.join(framesDir, `frame_${String(frameIdx++).padStart(4, "0")}.png`);
        fs.writeFileSync(f, buf);
      }
      return buf;
    };

    const installOverlay = async () => {
      await evalJs(`(() => {
        if (document.getElementById('demo-hud-cursor')) return;
        const c = document.createElement('div');
        c.id = 'demo-hud-cursor';
        c.style.cssText = 'position:fixed;left:640px;top:380px;width:20px;height:20px;border-radius:50%;background:rgba(56,189,248,0.88);border:2.5px solid #fff;box-shadow:0 0 14px rgba(56,189,248,0.95);pointer-events:none;z-index:99999;transform:translate(-50%,-50%);transition:transform 0.08s ease;';
        document.body.appendChild(c);

        const cap = document.createElement('div');
        cap.id = 'demo-hud-caption';
        cap.style.cssText = 'position:fixed;left:50%;bottom:18px;transform:translateX(-50%);padding:10px 18px;border-radius:999px;background:rgba(2,6,23,0.92);border:1px solid rgba(56,189,248,0.55);color:#f8fafc;font:600 14px -apple-system,BlinkMacSystemFont,sans-serif;box-shadow:0 12px 30px rgba(0,0,0,0.55);z-index:99998;pointer-events:none;white-space:nowrap;';
        document.body.appendChild(cap);
      })()`);
    };

    const setCaption = async (text) => {
      await evalJs(`(() => {
        const el = document.getElementById('demo-hud-caption');
        if (el) el.textContent = ${JSON.stringify(text)};
      })()`);
    };

    const moveCursor = async (tx, ty, steps = 8) => {
      const sx = cursorX;
      const sy = cursorY;
      for (let i = 1; i <= steps; i++) {
        const t = i / steps;
        const ease = t * (2 - t);
        const x = Math.round(sx + (tx - sx) * ease);
        const y = Math.round(sy + (ty - sy) * ease);
        cursorX = x;
        cursorY = y;
        await evalJs(`(() => {
          const c = document.getElementById('demo-hud-cursor');
          if (c) { c.style.left = '${x}px'; c.style.top = '${y}px'; }
        })()`);
        await snap(1);
      }
    };

    const clickByText = async (selector, textMatch, holdFrames = 14) => {
      const box = await evalJs(`(() => {
        const els = Array.from(document.querySelectorAll(${JSON.stringify(selector)}));
        const target = els.find(el => (el.textContent || '').includes(${JSON.stringify(textMatch)}));
        if (!target) return null;
        target.scrollIntoView({ behavior: 'instant', block: 'center' });
        const r = target.getBoundingClientRect();
        return { x: Math.round(r.left + r.width / 2), y: Math.round(r.top + r.height / 2) };
      })()`);
      if (!box) {
        console.warn("Could not locate element:", selector, textMatch);
        return false;
      }
      await moveCursor(box.x, box.y, 7);
      await evalJs(`(() => {
        const c = document.getElementById('demo-hud-cursor');
        if (c) c.style.transform = 'translate(-50%,-50%) scale(1.45)';
      })()`);
      await send("Input.dispatchMouseEvent", { type: "mousePressed", x: box.x, y: box.y, button: "left", clickCount: 1 });
      await send("Input.dispatchMouseEvent", { type: "mouseReleased", x: box.x, y: box.y, button: "left", clickCount: 1 });
      await snap(2);
      await evalJs(`(() => {
        const c = document.getElementById('demo-hud-cursor');
        if (c) c.style.transform = 'translate(-50%,-50%) scale(1)';
      })()`);
      await sleep(300);
      await snap(holdFrames);
      return true;
    };

    const smoothScroll = async (deltaY, steps = 10, holdAfter = 10) => {
      const stepY = Math.round(deltaY / steps);
      for (let i = 0; i < steps; i++) {
        await evalJs(`window.scrollBy(0, ${stepY})`);
        await snap(1);
      }
      await snap(holdAfter);
    };

    // Navigate to Recruiter Showcase English view
    await send("Page.navigate", { url: `${baseUrl}/?lang=en&mode=showcase` });
    await sleep(1600);
    await installOverlay();

    // Scene 1: Recruiter Showcase Hero + Objective Ship Checks
    await setCaption("1/5 · LearnForge Showcase — Rust + Tauri v2 + MCP + React 19");
    const posterBuf = await snap(18);
    fs.writeFileSync(OUT_POSTER, posterBuf);

    await setCaption("1/5 · Objective 6-Check Ship-Readiness Scan (Zero Over-Engineering)");
    await clickByText("button", "Inspect 6 Checks", 16);

    // Scene 2: Bilingual Toggle (EN -> 繁中 -> EN)
    await setCaption("2/5 · One-Click Bilingual Toggle (English ↔ 繁體中文)");
    await evalJs("window.scrollTo(0, 0)");
    await snap(4);
    await clickByText("button.lang-toggle", "繁中", 14);
    await clickByText("button.lang-toggle", "EN", 10);

    // Scene 3: YouTube Channel Worlds + Anti-Slop Shield + Hot Terms
    await setCaption("3/5 · YouTube Channel Worlds — 2h Lectures Distilled to 3 Mins");
    await clickByText("nav.tabs button", "Channel Worlds", 16);

    await setCaption("3/5 · Two-Stage Anti-Slop Shield: Transparent Clickbait Rejection Log");
    await clickByText("button", "Blocked", 18);
    await clickByText("button", "Hide Blocked Log", 6);

    await setCaption("4/5 · Hot & Emerging Terms (Agent-Native, Software Factory, RLVR)");
    await clickByText("button.tag-pill", "Hot & Emerging", 12);
    await smoothScroll(460, 10, 14);
    await smoothScroll(380, 10, 14);

    // Scene 4: Interactive Boss Quiz -> XP + Stage Cleared!
    await setCaption("4/5 · Playable Boss Quiz — Active Recall + Instant XP & Streak");
    await clickByText("button.opt", "Exposing structured CLI/MCP contracts", 22);

    // Scene 5: Andrej Karpathy 3.5h Distilled + macOS Resource Guard
    await evalJs("window.scrollTo(0, 0)");
    await snap(4);
    await setCaption("5/5 · Andrej Karpathy (3h 31m → 3m) & macOS M3 Pro Thermal Guard");
    await clickByText("button.tag-pill", "AI Engineering", 10);
    await clickByText("button.channel-card", "Andrej Karpathy", 14);
    await clickByText("nav.tabs button", "macOS Guard", 20);

    ws.close();

    console.log(`Captured ${frameIdx} real Chrome frames -> encoding MP4...`);
    const ff = spawnSync(
      "ffmpeg",
      [
        "-y",
        "-framerate",
        "8",
        "-i",
        path.join(framesDir, "frame_%04d.png"),
        "-vf",
        "fps=24,scale=1280:800:flags=lanczos",
        "-c:v",
        "libx264",
        "-preset",
        "medium",
        "-crf",
        "24",
        "-pix_fmt",
        "yuv420p",
        "-movflags",
        "+faststart",
        OUT_DOCS_MP4,
      ],
      { stdio: "inherit" },
    );
    if (ff.status !== 0) {
      throw new Error(`ffmpeg failed with exit code ${ff.status}`);
    }
    fs.copyFileSync(OUT_DOCS_MP4, OUT_PUBLIC_MP4);
    const sizeKb = Math.round(fs.statSync(OUT_DOCS_MP4).size / 1024);
    console.log(`Saved demo MP4 (${sizeKb} KB): ${OUT_DOCS_MP4}`);
    console.log(`Copied for live web player: ${OUT_PUBLIC_MP4}`);
  } finally {
    chrome.kill("SIGKILL");
    server.close();
    fs.rmSync(framesDir, { recursive: true, force: true });
    fs.rmSync(profileDir, { recursive: true, force: true });
  }
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
