# Dispatch Brief — Ticket #<N> — <title>

- **Repo**: learnforge
- **Branch**: `orca/<slug>` (desk) or `t3/<slug>` (shift)
- **Owner agent**: <claude | codex | antigravity | grok>
- **Reviewer**: <different model family from owner>
- **Central board**: `docs/TICKETS.md`
- **Specs**: `AGENTS.md`, linked SPEC files

## Goal
<!-- 1–2 sentences -->

## Scope (allowed files)
-

## Forbidden
- Do not touch unrelated files
- Do not modify private `job_search_dir` paths in `config/learnforge.toml` or `crates/core/src/config.rs`
- Do not merge / push to `main` / deploy / spend money

## Acceptance criteria
- [ ]
- [ ] `cargo test --workspace`
- [ ] Frontend (if touched): Node 22 + `pnpm build` in `apps/desktop`
- [ ] Observable proof (CLI output / UI screenshot)

## Out of scope
-

## Handoff back to main
When done: leave commits on the ticket branch, update the ticket status in `docs/TICKETS.md`, and report verify command output + any residual risk.
