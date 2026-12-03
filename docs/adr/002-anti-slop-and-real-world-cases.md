# ADR 002: Two-Stage Anti-Slop Filter & Real-World Production Case Mandate

## Context
Modern AI/tech feeds on YouTube and social media contain high volumes of clickbait ("RIP CODERS", "100x Overnight") alongside deeply valuable engineering material. Meanwhile, abstract System Design and Data Structures / Algorithms (DSA) topics are hard to retain without concrete production anchors.

## Decision
1. **Two-Stage Anti-Slop Quality Gate (`crates/ai/src/slop.rs`)**:
   - Stage 1 runs a deterministic, zero-cost pre-filter that penalizes hype clickbait patterns, ALL-CAPS shouting, and low technical substance before any LLM tokens are spent.
   - Stage 2 asks the LLM editor to output an explicit `signal_score` (0–100), `slop_flags`, structured `category`, `difficulty`, and searchable `tags`, rejecting items below `min_signal_score` (default 65).
2. **Mandatory Real-World Cases (`RealWorldCase`)**:
   - Every synthesized concept card includes concrete production cases (company/system, bottleneck, solution, and a concise English interview pitch) rendered into both Obsidian Markdown and the Tauri/Web UI.

## Consequences
- Cuts daily reading noise dramatically and turns passive consumption into interview-ready mental models.
- Thresholds remain user-tunable in `config/learnforge.toml` (`[quality]`).
