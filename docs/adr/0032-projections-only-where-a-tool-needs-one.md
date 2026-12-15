# 0032: Agent projections are ignored by git and written only for tools that need one

- Status: Superseded by [ADR 0055](0055-agent-projections-are-committed.md)
- Date: 2026-12-13
- Plan: section 17.1

## Context

`.agents/` is the one source of agent configuration. `cargo xtask agents sync` writes copies
(projections) for each tool. It was open whether to commit them. Each tool's own documentation
was read on 2026-12-13 ([research note](../research/technical-decisions-2026-12-13.md), section 5):

| Tool | Reads `.agents/skills/` | Reads `AGENTS.md` |
| --- | --- | --- |
| Codex CLI | Yes, from the working directory up to the repository root | Yes |
| Gemini CLI | Yes, as an alias that takes precedence over `.gemini/skills/` | Only when configured (not confirmed in its own documentation) |
| OpenCode | Yes, listed as a project path next to `.opencode/skills/` | Yes (not confirmed in its own documentation) |
| GitHub Copilot coding agent | Yes, next to `.github/skills` and `.claude/skills` | Yes (not confirmed in its own documentation) |
| Claude Code | No: `.claude/skills/` | Yes, and `CLAUDE.md` imports it here |
| Cursor | Its page names `.cursor/skills/` only | Yes (not confirmed in its own documentation) |

## Decision

- Projections stay ignored by git. Nothing generated is committed.
- A skill projection is written only for tools that do not read `.agents/skills/`: Claude
  Code (`.claude/skills/`) and Cursor (`.cursor/skills/`).
- Hook wiring, deny rules and MCP servers have no shared standard, so each tool that supports
  them keeps its own projected settings file.
- A hosted agent that cannot run a setup step gets its projection written as the first step
  of its workflow, not from a committed copy.

## Consequences

- No generated file can drift from its source in a pull request.
- A contributor who skips `cargo xtask dev setup` still gets skills in four of six tools.
- Claude Code and Cursor users need the setup step once per worktree; `agent new` does it.

## Alternatives considered

- Commit projections with a regenerate-and-compare check: works without a setup step, but
  every skill edit changes several copies and conflicts with parallel work.

## What would reopen this

A tool the project relies on that reads neither `.agents/skills/` nor a projection written
by a setup step.
