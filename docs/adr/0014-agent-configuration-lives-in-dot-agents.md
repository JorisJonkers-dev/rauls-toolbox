# 0014: Agent configuration lives in `.agents/`; tool files are generated

- Status: Accepted, with an open part (whether any projection is committed)
- Date: 2026-12-13
- Plan: decision 23; section 17

## Context

Contributors use different agent tools. Each tool reads its own files: `.claude/`, `.codex/`,
`.gemini/` and others. The old repositories kept agent configuration in `.claude/` and the
rules in full in `CLAUDE.md`, which favours one tool and invites copies that drift.

## Decision

`.agents/` is the single source for every agent tool: skills in the Agent Skills format,
subagents, tool-agnostic hook scripts, profiles and the MCP server list. `AGENTS.md` is the
canonical instruction file. `CLAUDE.md` contains only an import of `AGENTS.md`.

`cargo xtask agents sync` writes each tool's projection from that source. Projections are
gitignored. They are written by `cargo xtask dev setup`, by `cargo xtask agent new`, and as
the first step of agent workflows in CI. `cargo xtask agents sync --check` runs in CI.

Hook scripts read one JSON event on stdin and exit non-zero to refuse. Hooks in an agent tool
are client-side and can be absent, so real enforcement is in git hooks and CI.

## Consequences

- Nothing is written twice, and no tool is privileged.
- A tool that reads `.agents/skills/` and `AGENTS.md` natively needs no projection.
- A fresh clone has no tool configuration until `cargo xtask dev setup` has run.
- A hosted agent that cannot run a setup step would find no projection. A projection is
  committed only for such a case; that is the open part.
- The exact file format per tool is verified when its projection is written.

## Alternatives considered

- **`.claude/` as the home** of agent configuration. Replaced: it serves one tool.
- **Commit every projection** with a regenerate-and-compare check. Not the default: generated
  files in git are a source of conflicts.
- **Hand-kept configuration per tool.** Rejected: the copies drift.
