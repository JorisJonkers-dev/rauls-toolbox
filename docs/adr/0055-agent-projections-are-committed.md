# 0055: Agent projections are committed

- Status: Accepted
- Date: 2026-12-14
- Plan: section 17.1; decision 71
- Supersedes: [ADR 0032](0032-projections-only-where-a-tool-needs-one.md) (decision 48)

## Context

`.agents/` is the one source of agent configuration: skills, subagents, hooks, profiles and
the list of MCP servers. Each agent tool reads its own place (`.claude/`, `.mcp.json`,
`.codex/`, `.gemini/`), and `cargo xtask agents sync` writes those places from the source.
ADR 0032 kept the written files out of git, so a fresh clone had no skills and no hooks in any
tool until somebody ran the sync. A contributor who opens the repository in an agent tool
without the setup step works without the rules the hooks keep and without the skills.

## Decision

1. The projections are committed: `.claude/skills/`, `.claude/agents/`, `.claude/settings.json`,
   `.mcp.json`, `.codex/config.toml` and `.gemini/settings.json`.
2. `.agents/` stays the only source. Nobody edits a projection; the sync writes it. Each
   written file carries the mark of the sync.
3. The committed projections are those of the profile `build`. Another profile is projected
   locally for a session that needs it and is not committed.
4. `cargo xtask agents sync --check` fails when a committed projection is missing, differs from
   what the source projects, or has no source any more. It runs with the other checks of a
   pull request.
5. Personal settings stay out of git: `.claude/settings.local.json`.
6. No projection holds a secret or a path of a machine. A token is named by its environment
   variable.

## Consequences

- A fresh clone works in every agent tool the sync covers, with the hooks and deny rules of
  the `build` profile, without a setup step.
- A change under `.agents/` comes with the regenerated projections in the same change. The
  check names what is stale.
- Skills and subagents exist twice in the tree. The projections join `CODEOWNERS` and the
  `workspace-hack` crate as committed generated files.
- A session under another profile shows changed projection files in its working tree. It
  does not commit them.

## Alternatives

- **Keep them ignored (ADR 0032).** No duplicate files, but every clone needs the sync before
  an agent tool has the rules.
- **Symbolic links from the tools' places to `.agents/`.** No duplicates, but links break on
  Windows checkouts without developer mode, and the settings files are not copies.
