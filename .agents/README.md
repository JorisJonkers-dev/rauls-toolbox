<!-- SPDX-License-Identifier: GPL-3.0-only -->

# .agents

The single source of agent configuration for this repository. It works for every agent tool.
Nothing here is written twice: `AGENTS.md` at the root holds the instructions, and this folder
holds everything else.

| Path | Holds |
| --- | --- |
| `skills/<name>/SKILL.md` | Skills in the Agent Skills format, one folder per skill |
| `agents/<name>.md` | Specialist subagents |
| `hooks/` | Tool-agnostic hook shims and the git hooks. Their logic lives in `xtask`. |
| `profiles/` | What each kind of session may read, write and connect to |
| `mcp.toml` | Every MCP server, once |
| `plugin/` | The same skills packaged as a plugin for sessions in other repositories |

## Projections

Agent tools look for their configuration in their own places: `.claude/`, `.codex/`,
`.gemini/`, `.mcp.json`. Those files are **projections**. `cargo xtask agents sync` writes them
from this folder, and they are committed, so a fresh clone works in every tool
([ADR 0055](../docs/adr/0055-agent-projections-are-committed.md)). Do not edit a projection;
edit the source here, run the sync again and commit both.

The sync runs as part of `cargo xtask dev setup` and `cargo xtask agent new`, and as the first
step of agent workflows in CI. `cargo xtask agents sync --check` fails in CI when the source
cannot be projected or a committed projection is stale. The committed projections are those of
the profile `build`. A tool that reads `.agents/skills/` and `AGENTS.md` by itself needs no
projection.

| Projection | Written from |
| --- | --- |
| `.claude/skills/`, `.claude/agents/` | Copies of `skills/` and `agents/` |
| `.claude/settings.json` | Hook wiring to `hooks/`, and deny rules from the profile |
| `.mcp.json` | `mcp.toml`, without servers marked `available = false` |
| `.codex/config.toml` | The stdio servers of `mcp.toml` |
| `.gemini/settings.json` | `AGENTS.md` as the context file, and the servers of `mcp.toml` |

The profile is `--profile <name>`, else the environment variable `RAUL_PROFILE`, else `build`.
The sync marks each file it writes. It refuses to replace a file without that mark, so settings
somebody wrote by hand are never lost. Keep personal Claude Code settings in
`.claude/settings.local.json`.

<!-- Unverified: the exact formats of `.claude/settings.json`, `.mcp.json`, `.codex/config.toml`
and `.gemini/settings.json` were written from memory of each tool's documentation and are not
yet checked against the tools. They are verified when the repository is published. -->

## Enforcement

Hooks in an agent tool run on the client and can be absent. They are a convenience that stops a
mistake early. The real enforcement is the git hooks and CI, which run the same `xtask` checks.

## The two sides

The profiles here are for the build side. No analysis profile is in this repository, and none
may be added. Research follows the source ladder in
[docs/research-method.md](../docs/research-method.md): public documentation, the player's data
files, observation of the running game. The skills for it are `write-spec`,
`observe-behaviour` and `record-behaviour`. Static analysis is the last resort: the
`request-analysis` skill writes the request, only the owner approves it, and the work happens
in the private analysis repository with its own profile, hooks and MCP servers. The two sides
never share a session, and they share no persistent memory.
