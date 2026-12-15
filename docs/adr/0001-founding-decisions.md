# 0001: Founding decisions

- Status: Accepted
- Date: 2026-12-13

## Context

The project starts from a list of decisions the owner made on 2026-12-13, numbered in section 3
of [the plan](../PLAN.md). Some are hard to reverse and have their own ADR. The rest are small,
or follow from another decision, and are recorded here so that nothing is decided silently.

## Decision

Every row of section 3 is accepted as written there. This table gives each row in short and
points to its dedicated ADR where one exists. Where this table and the plan differ in wording,
the plan's row is the decision.

| # | Decision, in short | Status | ADR |
| --- | --- | --- | --- |
| 1 | Build the best combined project. NVForever's contributor rules do not bind this project. | Decided | here |
| 2 | Kim2091's New Vegas RTX (C++) may be adopted. C++ in the build is acceptable. | Decided | here |
| 3 | No submodules of other projects, not a fork of any. Work from other projects is taken daily. | Decided | [0003](0003-no-submodules-porter-scan-and-ledger.md) |
| 4 | Separate progress bars per kind of work and per source. | Decided | [0016](0016-progress-with-tally-rendered-to-pages.md) |
| 5 | Support for all old mods is kept. | Decided | [0012](0012-extender-interfaces-are-implemented-natively.md) |
| 6 | Everything is gathered under Raul. | Decided | [0009](0009-raul-is-the-only-launcher-we-ship.md) |
| 7 | NVForever's co-op work is wanted. | Decided | here |
| 8 | Zword for analysis and observation loops. The engine is organised by system. The original binary may be used for observation and analysis. | Decided | [0002](0002-clean-room-engine-with-two-sides.md) |
| 9 | Code must not infringe any copyright. | Decided | [0002](0002-clean-room-engine-with-two-sides.md) |
| 10 | Native on Windows, macOS and Linux. No reliance on Proton. Players manage everything through Raul. | Decided | [0005](0005-native-on-three-platforms-game-files-through-raul.md) |
| 11 | The engine and Raul are separate products in one monorepo, with CI only on what changed. | Decided; the monorepo is the default and `josh` keeps a split possible | [0007](0007-one-monorepo-two-workspaces-one-lock-policy.md) |
| 12 | Raul's tRusty Toolbox is rewritten for the new approach and integrates the other projects. | Decided | here |
| 13 | The game boots only when ownership is verified on Steam or GOG. | Decided; offline period open | [0006](0006-the-engine-starts-only-after-an-ownership-check.md) |
| 14 | Screenshots and frames rendered from game data are never published. | Decided 2026-12-13; replaces "may be shared" | [0004](0004-no-game-rendered-images-are-published.md) |
| 15 | Imports are not automated copying. A porter agent decides per piece. From nv-rs only original code. | Decided | [0003](0003-no-submodules-porter-scan-and-ledger.md) |
| 16 | Static analysis may use the Steam executable. | Decided; DRM risk noted; legal review required | [0002](0002-clean-room-engine-with-two-sides.md) |
| 17 | The documented interfaces of script extenders are implemented. | Decided | [0012](0012-extender-interfaces-are-implemented-natively.md) |
| 18 | Crate names are consistent and concerns are separated. | Decided | [0008](0008-crate-families-and-dependency-rules.md) |
| 19 | A custom development MCP server for the lab. | Decided; design in plan section 14 | here |
| 20 | Parallel local development with a shared build cache. | Decided; mbx after a bake-off | here |
| 21 | The new repository is `rauls-toolbox`. The old one is retired and archived when the rebuild covers it. | Decided; no freeze (60) | [0019](0019-local-bootstrap-and-deferred-freeze.md) |
| 22 | Avoid churn and conflicts; many parallel worktrees and developers. | Decided | here |
| 23 | Agent configuration works for all agents; `.agents/` is the source. | Decided | [0014](0014-agent-configuration-lives-in-dot-agents.md) |
| 24 | Agent attribution is relaxed. | Decided | [0015](0015-agent-attribution-is-allowed-and-optional.md) |
| 25 | All decisions and research are merged into one document. | Done: the plan | here |
| 26 | The code-mod SDK and its WIT interface are GPL-3.0. | Decided | [0013](0013-the-code-mod-sdk-is-gpl-3.md) |
| 27 | The naming review is accepted; old ADRs 0004, 0026 and 0033 are reconciled in writing. | Decided | [0008](0008-crate-families-and-dependency-rules.md), [0009](0009-raul-is-the-only-launcher-we-ship.md), [0010](0010-the-gui-joins-the-root-workspace.md), [0011](0011-tools-are-folded-in-under-family-folders.md) |
| 28 | Progress is tracked with tally, rendered in CI, deployed to GitHub Pages. | Decided | [0016](0016-progress-with-tally-rendered-to-pages.md) |
| 29 | The repository is built locally until phases 0 to 6 are written and locally green. | Decided 2026-12-13 | [0019](0019-local-bootstrap-and-deferred-freeze.md) |
| 30 | The old repository keeps working; the freeze is dropped by 60. | Decided 2026-12-13 | [0019](0019-local-bootstrap-and-deferred-freeze.md) |
| 31 | The engine's crate prefix is `nvengine`. | Decided 2026-12-13; the name is settled by 59 | [0017](0017-placeholder-engine-prefix-nvengine.md) |
| 32 | The engine workspace depends on Bevy 0.20 from the first skeleton. | Decided 2026-12-13; the framework is settled by 44 | [0018](0018-bevy-from-the-first-skeleton.md) |
| 33 | cargo-hakari's `workspace-hack` from day one. | Decided 2026-12-13 | [0007](0007-one-monorepo-two-workspaces-one-lock-policy.md) |
| 34 | Rust 1.100.1 with a 7-day registry cooldown, matched in Renovate. | Decided 2026-12-13 | here |
| 35 | ADRs are numbered in sequence while local, by issue number after publication. | Decided 2026-12-13 | [README](README.md) |
| 36 | "Tier" means a source tier only; tests have test levels; the issue field is the Lane. | Decided 2026-12-13 | [0020](0020-words-tier-test-level-lane.md) |
| 37 | Everyone claims a Task, people and agents alike. | Decided 2026-12-13; changed the same day | [0021](0021-light-path-for-people-claims-for-agents.md), [0024](0024-everyone-claims-a-task.md) |
| 38 | Guard logic lives in `cargo xtask guard`; the git hook is a shell shim. | Decided 2026-12-13 | [0022](0022-guard-logic-in-xtask-with-a-shell-shim.md) |
| 39 | mbx is the local build cache; no `build-dir` template. | Decided 2026-12-13 | [0023](0023-no-build-dir-template.md) |
| 40 | A ported file is marked per file with a `Ported-From` header line. | Decided 2026-12-13 | [0025](0025-ported-files-are-marked-per-file.md) |
| 41 | Data files spell the key `license`. | Decided 2026-12-13 | here |
| 42 | Test homes, standard test libraries, cheap gates. | Decided 2026-12-13 | [0026](0026-test-homes-and-cheap-gates.md) |
| 43 | The source ladder: documentation, then data, then observation, then clear upstream code; static analysis last. | Decided 2026-12-13 | [0027](0027-documentation-and-observation-before-analysis.md) |
| 44 | Bevy is the engine framework. | Decided 2026-12-13 | [0028](0028-bevy-is-the-engine-framework.md) |
| 45 | kira is the engine's audio library. | Decided 2026-12-13 | [0029](0029-kira-for-engine-audio.md) |
| 46 | Digests are SHA-256. | Decided 2026-12-13 | [0030](0030-sha-256-for-digests.md) |
| 47 | The test-control channel is the project's own protocol; the lab uses no MCP tasks. | Decided 2026-12-13 | [0031](0031-own-test-control-channel.md) |
| 48 | Agent projections are ignored by git and written only where a tool needs one. | Decided 2026-12-13 | [0032](0032-projections-only-where-a-tool-needs-one.md) |
| 49 | Typed tally ids come from the family testkit; items name their source with `ported_from`. | Decided 2026-12-13 | [0033](0033-tally-ids-from-the-family-testkit.md) |
| 50 | Smaller technical points: own walk for `affected`, two workspaces stand, CI cache, no dynamic linking, steamroom behind a trait, NUMOS as reference. | Decided 2026-12-13 | here; [research note](../research/technical-decisions-2026-12-13.md) |
| 51 | Oracle classes for original-game capture; the Mac first, provisional captures. | Decided 2026-12-13 | [0040](0040-oracle-classes-for-original-game-capture.md) |
| 52 | The ownership record is valid 30 days, with a silent refresh. | Decided 2026-12-13 | here; [research note](../research/product-decisions-2026-12-13.md), section 1 |
| 53 | Self-hosted runners never run pull request code. | Decided 2026-12-13 | [0041](0041-self-hosted-runners-never-run-pull-request-code.md) |
| 54 | The engine loads no Windows plugins. | Decided 2026-12-13 | [0042](0042-no-windows-plugin-loading-in-the-engine.md) |
| 55 | The repository may be public before the legal review. | Decided 2026-12-13 | [0043](0043-the-repository-may-be-public-before-the-legal-review.md) |
| 56 | What a parity diff may show an agent. | Decided 2026-12-13 | here; [research note](../research/product-decisions-2026-12-13.md), section 6 |
| 57 | `raul-engine-original` is Windows only. | Decided 2026-12-13 | here |
| 58 | Five groups of old toolbox features are dropped. | Decided 2026-12-13 | here; [acceptance list](../acceptance/old-toolbox-features.md) |
| 59 | Owner answers: the name `nvengine`, exposure per system and without expiry, the harness before the analysis workspace. | Decided 2026-12-13 | [0017](0017-placeholder-engine-prefix-nvengine.md), [0027](0027-documentation-and-observation-before-analysis.md) |
| 60 | No freeze of the old repositories; the porter takes their changes; archive by gate when the owner says so. | Decided 2026-12-13 | here |
| 61 | Every crate has a role, and roles depend inward. | Decided 2026-12-14 | [0044](0044-every-crate-has-a-role.md) |
| 62 | Components share one shape, and files keep their licence. | Decided 2026-12-14 | [0045](0045-components-share-one-shape.md) |
| 63 | One component for diagnostics; crate folders named by role. | Decided 2026-12-14 | [0046](0046-one-component-for-diagnostics.md), [0045](0045-components-share-one-shape.md) |
| 64 | Crates sit flat in one folder, named like their package. | Decided 2026-12-14 | [0047](0047-flat-crates-folder.md) |
| 65 | Third-party code is ported under its licence or rebuilt clean-room. | Decided 2026-12-14 | [0048](0048-third-party-code.md) |
| 66 | No fixed limit on plugins, mods or archives. | Decided 2026-12-14 | [0049](0049-no-fixed-limit-on-plugins-and-mods.md) |
| 67 | Extender plugin DLLs run in a sandboxed host. | Decided 2026-12-14 | [0050](0050-plugin-dlls-in-a-sandboxed-host.md) |
| 68 | Raul's desktop app is a Tauri shell around the front end the demo and the site share. | Decided 2026-12-14 | [0052](0052-raul-desktop-app-with-a-shared-web-front-end.md) |
| 69 | The owner's nv-rs fork is the stopgap engine, in its own repository. | Decided 2026-12-14 | [0053](0053-nv-rs-as-the-stopgap-engine.md) |
| 70 | Asset groups and picks: choosing parts of mods per Profile, shared as rules. | Decided 2026-12-14 | [0054](0054-asset-groups-and-picks.md) |
| 71 | Agent projections are committed; `.agents/` stays the only source. Supersedes 48. | Decided 2026-12-14 | [0055](0055-agent-projections-are-committed.md) |
| 72 | One interface: Raul's commands, window and MCP server over one job registry; the family programs are removed. | Decided 2026-12-14 | [0056](0056-one-interface-raul.md) |

Notes on the rows recorded only here:

- **1.** The project takes NVForever's code under its licence and is free to use methods
  NVForever's contributors may not, such as an analysis side. The cost is stated in the plan:
  NVForever will not accept code from this project.
- **2.** C++ sources enter through the ledger into `-sys` crates. Parts that need MSVC build
  only on a Windows runner.
- **7.** Transport comes from NVForever and sync from fnv-coop's own crates, after the scan
  (plan section 8.8).
- **12.** The old toolbox's features are the acceptance list for the rebuild.
- **19, 20, 22.** These are designs, not single choices. Their parts are in plan sections 14,
  12 and 16 and get ADRs when a part is decided against a real alternative, for example the
  cache bake-off.
- **41.** One spelling for a key that tools read, so no file needs both.
- **50, 52, 56, 57, 58.** The evidence and the conditions that reopen each are in the two
  research notes of 2026-12-13 under `docs/research/`.
- **34.** The cooldown means a crate version younger than seven days is not picked up. That is
  accepted for a project that will ship installers to players.

## Consequences

- A reader can find the reason for any numbered decision from this one file.
- A new decision gets a row in section 3 of the plan and, when it passes the three-part test,
  its own ADR. This file is extended only for decisions that do not get their own ADR.

## Alternatives considered

- **One ADR per row.** Rejected: most rows fail the three-part test, and 38 files would bury
  the ones that matter.
