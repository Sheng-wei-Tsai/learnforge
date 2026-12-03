# ADR 001: Hybrid AI Routing with Native macOS Resource & Thermal Guard

## Context
Running daily knowledge synthesis and real-time project-context matching raises two competing constraints:
1. Cloud LLM APIs give superior synthesis quality for long-form architecture notes and scenario quizzes, but sending private local source code to third-party APIs violates developer privacy.
2. Local Apple Silicon models (Ollama/MLX) preserve privacy and cost $0, but unconstrained background inference can spike unified memory pressure and degrade IDE responsiveness.

## Decision
- Route **public content** (YouTube transcripts, public GitHub READMEs) primarily to **Google AI Studio (`gemini-2.5-flash`)** to keep local hardware cool and responsive.
- Route **private local context** (project diffs, private notes) strictly to **local Ollama** under a native macOS **Resource & Thermal Guard (`crates/guard`)** that reads the exact same kernel signals as `Stats.app` (`kern.memorystatus_vm_pressure_level`, Mach RAM/Swap, CPU load, `pmset` power/thermal state, and Ollama RSS).
- Enforce `keep_alive: "0"` on batch local runs so unified memory immediately returns to macOS.
- If the Mac is busy (RAM > 75%, CPU > 70%, or Memory Pressure != Normal), public tasks gracefully fall back to Gemini while private tasks defer until idle — **never** exfiltrating private code.

## Consequences
- Zero-lag developer experience verified via persistent `telemetry_runs` metrics (`learnforge health`).
- Requires a one-time `GEMINI_API_KEY` stored in macOS Keychain for cloud synthesis.
