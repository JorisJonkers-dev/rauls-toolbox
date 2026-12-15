# xtask

The developer entry point: `cargo xtask <task>`. Every check that a developer, a git hook or
CI runs against the repository lives here, so each has one implementation and unit tests.

| Task | Does |
| --- | --- |
| `guard` | Refuses game data, images off the allow-list, oversized files, unsigned commits |
| `lint` | File rules and crate rules: areas, SPDX headers, file size, banned central files, crate folders |
| `deps` | Dependency rules between crate families; Bevy stays in the engine |
| `sync-workspace --check` | The two workspaces agree on their shared settings |
| `areas --base <rev> --one` | A change stays inside one area |
| `codeowners` | Writes `.github/CODEOWNERS` from `areas.toml` |
| `features [--check]` | Writes `docs/features/INDEX.md` from the feature pages; `--check` fails when it is stale or a page lacks its title or summary |
| `affected --base <rev>` | Which crates a change can affect, as nextest filtersets |
| `title "<title>"` | A pull request title is a conventional commit with a crate or area scope |
| `lock-diff --base <rev>` | Lock files change only in a dependency change |

This crate is exempt from `#![forbid(unsafe_code)]` at the crate root only because the workspace
lint table already forbids unsafe code for every crate.
