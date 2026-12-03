# ADR 003: Single-File SQLite + Rust Workspace + Tauri v2 Over Electron & Docker

## Context
Personal developer background agents fail in practice when they require Docker Compose, external vector databases, or 300MB+ Electron runtimes.

## Decision
- Package all core engines (`core`, `guard`, `storage`, `game`, `ai`, `ingest`, `media`, `wiki`, `radar`, `mcp`) as a shared **Rust Cargo workspace** backed by a single **bundled SQLite + FTS5** database file.
- Use **Tauri v2** (system WKWebView + native macOS Menu Bar Tray) for the desktop UI, while keeping the React frontend deployable as a standalone **Vercel interactive demo** for hiring managers without macOS setup.
- Expose a standard **JSON-RPC 2.0 MCP Server** (`learnforge mcp`) so Claude Code, Cursor, and Antigravity share the same learning graph.

## Consequences
- Ultra-low idle memory footprint, zero external database daemons, instant CLI & MCP startup.
- Semantic search starts with zero-ops FTS5 + camelCase/snake_case code tokenization, leaving an incremental upgrade path to local `sqlite-vec` embeddings.
