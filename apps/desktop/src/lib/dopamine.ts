import confetti from "canvas-confetti";

const MUTE_KEY = "learnforge_sound_muted";

let audioCtx: AudioContext | null = null;

function getAudioContext(): AudioContext | null {
  if (typeof window === "undefined") return null;
  if (!audioCtx) {
    const Ctor =
      window.AudioContext ||
      (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
    if (!Ctor) return null;
    audioCtx = new Ctor();
  }
  if (audioCtx.state === "suspended") {
    void audioCtx.resume().catch(() => {});
  }
  return audioCtx;
}

export function prefersReducedMotion(): boolean {
  if (typeof window === "undefined" || !window.matchMedia) return false;
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

export function isSoundMuted(): boolean {
  try {
    return window.localStorage.getItem(MUTE_KEY) === "1";
  } catch {
    return false;
  }
}

export function setSoundMuted(muted: boolean): void {
  try {
    window.localStorage.setItem(MUTE_KEY, muted ? "1" : "0");
  } catch {
    // ignore storage quota errors
  }
}

function playTone(
  freq: number,
  durationSec: number,
  options: {
    type?: OscillatorType;
    gain?: number;
    delaySec?: number;
    endFreq?: number;
  } = {},
) {
  if (isSoundMuted()) return;
  const ctx = getAudioContext();
  if (!ctx) return;

  const now = ctx.currentTime + (options.delaySec ?? 0);
  const osc = ctx.createOscillator();
  const gain = ctx.createGain();

  osc.type = options.type ?? "sine";
  osc.frequency.setValueAtTime(freq, now);
  if (options.endFreq) {
    osc.frequency.exponentialRampToValueAtTime(Math.max(40, options.endFreq), now + durationSec);
  }

  const peak = options.gain ?? 0.08;
  gain.gain.setValueAtTime(0.0001, now);
  gain.gain.exponentialRampToValueAtTime(peak, now + 0.012);
  gain.gain.exponentialRampToValueAtTime(0.0001, now + durationSec);

  osc.connect(gain);
  gain.connect(ctx.destination);

  osc.start(now);
  osc.stop(now + durationSec + 0.02);
}

/** Crisp 18ms tactile click for buttons & tab switches. */
export function playClick(): void {
  playTone(780, 0.028, { type: "triangle", gain: 0.035, endFreq: 380 });
}

/** Duolingo-style ascending chime that climbs subtly with combo streaks. */
export function playSuccess(combo = 1): void {
  const semitoneBoost = Math.pow(2, Math.min(combo - 1, 5) / 12);
  const root = 523.25 * semitoneBoost; // C5 upward
  playTone(root, 0.14, { type: "triangle", gain: 0.075, delaySec: 0 });
  playTone(root * 1.25, 0.16, { type: "triangle", gain: 0.08, delaySec: 0.065 });
  playTone(root * 1.5, 0.24, { type: "sine", gain: 0.085, delaySec: 0.13 });
}

/** Distinct mechanical double-chime for "Applied in code -> +40 Builder XP". */
export function playBuilderApply(): void {
  playTone(440, 0.09, { type: "triangle", gain: 0.065, delaySec: 0 });
  playTone(659.25, 0.12, { type: "triangle", gain: 0.075, delaySec: 0.055 });
  playTone(880, 0.22, { type: "sine", gain: 0.08, delaySec: 0.115 });
}

/** Warm ignition sweep + bright sparkle chord for first daily flame or 7d milestone. */
export function playFlameIgnite(): void {
  playTone(220, 0.22, { type: "sawtooth", gain: 0.035, endFreq: 520, delaySec: 0 });
  playTone(587.33, 0.18, { type: "triangle", gain: 0.085, delaySec: 0.08 });
  playTone(880, 0.24, { type: "sine", gain: 0.09, delaySec: 0.16 });
  playTone(1174.66, 0.34, { type: "sine", gain: 0.075, delaySec: 0.24 });
}

/** Soft low thud on wrong answer — never harsh, always unmistakable. */
export function playError(): void {
  playTone(195, 0.16, { type: "sawtooth", gain: 0.045, endFreq: 115 });
}

function originFromElement(el?: HTMLElement | null): { x: number; y: number } {
  if (!el || typeof window === "undefined") return { x: 0.5, y: 0.35 };
  const rect = el.getBoundingClientRect();
  return {
    x: Math.min(0.95, Math.max(0.05, (rect.left + rect.width / 2) / window.innerWidth)),
    y: Math.min(0.92, Math.max(0.08, (rect.top + rect.height / 2) / window.innerHeight)),
  };
}

/** Ember/gold sparks when lighting today's Daily Learning Flame. */
export function burstFlameIgnite(originEl?: HTMLElement | null): void {
  if (prefersReducedMotion()) return;
  const origin = originFromElement(originEl);
  void confetti({
    particleCount: 42,
    spread: 68,
    startVelocity: 32,
    scalar: 0.85,
    ticks: 110,
    origin,
    colors: ["#ff7a1a", "#fbbf24", "#fde68a", "#f97316", "#ffffff"],
    disableForReducedMotion: true,
  });
}

/** Crisp engineering sparks when checking off "Applied in code -> +40 Builder XP". */
export function burstBuilderReward(originEl?: HTMLElement | null): void {
  if (prefersReducedMotion()) return;
  const origin = originFromElement(originEl);
  void confetti({
    particleCount: 28,
    spread: 56,
    startVelocity: 26,
    scalar: 0.78,
    ticks: 95,
    origin,
    colors: ["#3dd68c", "#5e6ad2", "#7dd3fc", "#fbbf24"],
    disableForReducedMotion: true,
  });
}

/** Dual-side celebration for Boss stage clears & 7-day Streak Freeze milestones. */
export function burstMilestone(): void {
  if (prefersReducedMotion()) return;
  const base = {
    particleCount: 36,
    spread: 62,
    startVelocity: 38,
    scalar: 0.9,
    colors: ["#ff7a1a", "#fbbf24", "#3dd68c", "#5e6ad2", "#7dd3fc"],
    disableForReducedMotion: true,
  };
  void confetti({ ...base, angle: 60, origin: { x: 0.12, y: 0.65 } });
  void confetti({ ...base, angle: 120, origin: { x: 0.88, y: 0.65 } });
}

export type FloatTone = "xp" | "flame" | "builder" | "combo";

/** GPU-composited floating +XP tag spawned right above the clicked control. */
export function spawnFloatingXp(
  text: string,
  originEl?: HTMLElement | null,
  tone: FloatTone = "xp",
): void {
  if (typeof document === "undefined" || prefersReducedMotion()) return;
  const node = document.createElement("span");
  node.className = `floating-xp floating-xp--${tone}`;
  node.textContent = text;
  node.setAttribute("aria-hidden", "true");

  let x = window.innerWidth * 0.5;
  let y = window.innerHeight * 0.28;
  if (originEl) {
    const rect = originEl.getBoundingClientRect();
    x = rect.left + rect.width / 2;
    y = rect.top - 4;
  }

  node.style.left = `${x}px`;
  node.style.top = `${y}px`;
  document.body.appendChild(node);

  const anim = node.animate(
    [
      { transform: "translate(-50%, 6px) scale(0.92)", opacity: 0 },
      { transform: "translate(-50%, -14px) scale(1.04)", opacity: 1, offset: 0.22 },
      { transform: "translate(-50%, -44px) scale(1)", opacity: 0 },
    ],
    {
      duration: 820,
      easing: "cubic-bezier(0.23, 1, 0.32, 1)",
      fill: "forwards",
    },
  );
  anim.onfinish = () => node.remove();
}
