# 0056: One interface: Raul's commands, window and MCP server over one set of jobs

- Status: Accepted
- Date: 2026-12-14
- Plan: sections 8.2 (rule 4, layer words), 8.3, 8.5, 14; decision 72
- Related: [ADR 0044](0044-every-crate-has-a-role.md), [ADR 0052](0052-raul-desktop-app-with-a-shared-web-front-end.md),
  [ADR 0055](0055-agent-projections-are-committed.md)

## Context

The repository builds several programs a user can run: `nvmod`, `loot-rs`, `ttwright`,
`lodwright`, `raul`, `raul-legacy`, and a developer server `nvdev-mcp`. Each has its own
argument parsing, help text, exit codes, output forms and tests. The same action exists in
more than one of them, and they drift: the feature pages found commands whose help named
options that do not exist and messages that were wrong in one program only. A user has to
know which program holds which action.

## Decision

1. **One program for users: `raul`.** Everything a player or a mod author does is a `raul`
   command, an action in Raul's window, or a tool of Raul's MCP server. The three are faces of
   the same jobs.
2. **One job registry.** Every action is a job with a request, progress, a way to cancel and
   an outcome, defined once in the `-api` crate of its family and listed in one registry in
   `raul`. The command line, the window's service and the MCP tools are derived from the
   registry: one name, one set of parameters, one help text, one outcome form, one mapping to
   exit codes. A job that is in the registry is reachable from all three faces.
3. **The family programs are removed.** `nvmod`, `loot-rs`, `ttwright` and `lodwright` stop
   being programs: their `-cli` crates are deleted when `raul` carries their commands. The
   families keep their libraries, `-api` and `-contract` crates. Command shape: `raul mods …`,
   `raul profile …`, `raul sort`, `raul picks …`, `raul lod …`, `raul ttw …`, `raul saves …`,
   `raul backup …`, `raul doctor`, `raul play`, `raul game …`, `raul engine …`,
   `raul inspect …` (the data inspector).
4. **One MCP server: `raul mcp`.** Player tools are always present. The development lab's
   tools are a second tool set that exists only in a build with the feature `lab`, which no
   release build turns on; the lab crates stay `nvdev-*` and unpublished. This is the one
   allowed dependency of `raul` on `nvdev-*`, behind that feature, checked by
   `cargo xtask deps`. `nvdev-mcp` as a separate server is removed.
5. **`raul-legacy` is retired by area.** Areas move one at a time: mods, profiles, sorting,
   picks, LOD, TTW, setup, engines, the rest. Each move adds the jobs to the registry, moves
   the program tests to `raul`, and deletes that part of `raul-legacy` and of the family
   program in the same change. No area exists in two programs after its move.
6. **`cargo xtask` is the entry point of the repository.** What only makes sense inside a
   checkout (checks, guard, ledger, synthetic worlds, the real-file lane, feature catalogues)
   is `cargo xtask`. `tally` and the lab's command line become `xtask` subcommands.
7. **Wire contracts stay.** Raul still drives engines as programs through `nvplay-contract`.
   Contracts between the removed programs and Raul (`*-contract` result and event schemas)
   become in-process types where both sides are now one program; a schema is kept only where
   a file or another program reads it.

## Consequences

- One help text, one set of exit codes, one set of program tests, one place for feature pages.
- Parsing and printing are pure functions over the registry's descriptions, unit tested once.
- Scripts that call `nvmod` or the other programs break; nothing is published yet, so there
  is no deprecation period.
- The old rule "every GUI action is a CLI command" becomes a property of the registry, not a
  thing to remember.
- Program tests in `nvdev-systest` are rewritten against `raul` as areas move.
- The feature pages name `raul` commands only once an area has moved; until then a page names
  the program that has the command.

## Alternatives

- **Keep the family programs for developers.** Less work, but two surfaces stay and drift.
- **Thin aliases.** Keeps names for scripts nobody has yet.
- **Rename `raul-legacy` to `raul`.** One program at once, but it links family crates
  directly, which plan section 8.2 rule 4 forbids, and the work remains.

## Amendment of 2026-12-24: adding and removing are separate changes

Point 5 has each move add the jobs and delete the old commands in the same change. The old programs
share a few large files, so the areas could only have moved one after another. The owner decided:

- A change adds the jobs of an area to `raul`, with their tests. A second change removes the old
  commands and moves what is left of their program tests. Both have their Task before the first
  one starts, and the second follows as soon as the first is in.
- In between, an area exists in two programs. The feature page names the `raul` command.
- Nothing is removed that `raul` cannot do yet. Asset groups and picks, which had no step, move as
  `raul picks`.
