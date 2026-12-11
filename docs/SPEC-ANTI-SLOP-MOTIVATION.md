# LearnForge Spec — High-Signal Motivation & Anti-Slop Transparency (Orca Ticket)

> **Goal**: Make LearnForge genuinely addictive to open every day while guaranteeing **zero AI slop / empty hype** — every card proves *why* top engineers care about it and links directly to Henry's active repos (`health-tracking`, `au-safety-net`, `au-microsaas-studio`, `agent-dotfiles`).

---

## 1. Anti-Slop Gatekeeper Transparency (Prove What Was Filtered Out!)
- **Signal Badge on Every Learning Card**: Show `Signal 92/100 · Verified Engineering` (using `SlopAssessment.signal_score` from `crates/ai/src/slop.rs`) plus matched concrete evidence tags (e.g., `benchmark`, `unhobbling`, `progressive disclosure`, `latency`).
- **"Slop Shield" Daily Counter Pill**: Display a compact pill on the Home / Radar header: `🛡️ Blocked N hype/slop items today` — clicking opens a lightweight drawer listing rejected clickbait titles and exact rejection reasons (`slop.rs` reasons) so the user visibly trusts the curation filter.
- **Frontier Workflow Digests Integration**: Surface `agent-dotfiles/digests/YYYY-WXX.md` directly inside the **AI Engineering & Workflows** track so Sunday's curated frontier evolution proposals appear alongside daily lessons.

## 2. Motivation Loop (Inspired by ApexGym's Duolingo Engine)
Build on `crates/game/src/lib.rs` (`FsrsState`, `compute_xp`, `skill_level_from_xp`):
1. **Daily Learning Flame Streak + Streak Freeze**:
   - Lighting the daily flame requires **one concrete 5-minute action** (1 FSRS active-recall card OR 1 Frontier Concept Quiz OR 1 "Applied to Repo" check-off).
   - Grant 1 Streak Freeze per 7-day milestone (max 2) so busy hospitality shifts at Dopo Eatery never unfairly break motivation.
2. **"5-Min Shift-Break Sprint" Mode**:
   - A 1-tap compact sprint card showing **only 1 high-signal concept + 1 recall question + 1 concrete repo hook** (zero overwhelming backlog wall).
3. **"Apply to My Repo" Builder XP (`+40 XP`)**:
   - Each concept highlights a 1-line hook for Henry's active projects (from `config/learnforge.toml` `[projects_focus]`) with a check-off button (`Applied in code → +40 Builder XP`).

## 3. Acceptance Criteria (Verification-First)
- `cargo test --workspace` passes with `0` failures (including new unit tests for streak/freeze & slop-shield stats).
- Frontend builds cleanly with Node 22 (`pnpm build`) and renders with `0` console errors.
- Live UI clearly displays Signal Score badge, Slop Shield counter, Daily Learning Flame, and 5-Min Sprint card.
