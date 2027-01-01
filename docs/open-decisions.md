# Open decisions

This is the working list behind section 21 of [PLAN.md](PLAN.md), as it stands on 2026-12-13.
An agent stops at a row that blocks its step and asks the owner. It never picks for the owner.
Until a row is decided, its default applies. A decided row moves to section 3 of the plan with
a date, and gets an ADR when it passes the test in [adr/README.md](adr/README.md).

## Waiting for the owner

Added on 2026-12-14, with the clean-room sources ([ADR 0048](adr/0048-third-party-code.md)).

| Row | Question | Default until decided | Where |
| --- | --- | --- | --- |
| xNVSE: permission as a licence | Does the permission that the authors of xNVSE gave, as recorded in the owner's nv-rs fork, count as a licence for this repository? | No. A stated permission is not a licence (ADR 0048, point 6); xNVSE stays reference-only and its documented interface is rebuilt. | `ports/sources.toml` (`xnvse`), [third-party.md](third-party.md), [specs/rebuilds/xnvse.md](../specs/rebuilds/xnvse.md) |
| lStewieAl's Tweaks: may the spec be shared with upstream | The spec may use the plugin's own pages here (ADR 0048, point 4). Should it also be written so that the upstream nv-rs project can use it, which means leaving those pages out? | Not shared. The spec may use the plugin's own pages, and is written for this repository only. | [specs/rebuilds/tweaks.md](../specs/rebuilds/tweaks.md) |
| Where the source archive and its fetch tools live | The archive of saved pages and the two scripts that fill it sit in the private `JorisJonkers-dev/nv-linux`. They cannot move into this public repository. Do they stay there, or move to a private repository of their own? | They stay in `JorisJonkers-dev/nv-linux`. | [source-archive.md](source-archive.md) |

## Open as issues

A new question for the owner is an issue with the label [`needs-owner`](https://github.com/JorisJonkers-dev/rauls-toolbox/issues?q=is%3Aopen+label%3Aneeds-owner), with its
options and the default until it is answered. The label also marks Tasks that wait for the owner in
another way, so not every issue in that list is a question. The answer becomes a row in "Settled"
below or an ADR, and the issue closes.

The first six, [#46](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/46), [#47](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/47), [#48](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/48), [#49](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/49), [#50](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/50) and [#55](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/55), were answered on 2026-12-15, each with the recommended option;
their issues hold the answer.

The legal review before the first binary release was [#51](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/51); it is done since 1 January 2027 and the gate is open ([ADR 0063](adr/0063-the-legal-review-is-done.md)). The capture machine is [#52](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/52).

Waiting rows of the plan for the single `raul` ([research/one-interface-2026-12-14.md](research/one-interface-2026-12-14.md), section 15)
are listed in its "Decisions" section: questions 6, 8 and 11 have no answer yet and keep their recommendation as a default.

## Settled on 2026-12-24

The owner's answers on conflicts between Tasks, records and code. The provisional decisions of the design were
answered the same day and are in [design/README.md](design/README.md#decisions-that-were-provisional).

| Row | Outcome | Where |
| --- | --- | --- |
| Command tree of `raul` (question 4) | The tree of section 12, plus `raul picks` for asset groups and picks. The owner's answer. | [research/one-interface-2026-12-14.md](research/one-interface-2026-12-14.md), section 12 |
| Several Instances, and the current Profile | `config.toml` holds a named list of Instances and which one is current. The active Profile stays in the Instance's own file. This replaces the row of 2026-12-15 on two keys. The owner's answer. | Task #196 |
| Choice of engine | Per Instance, by the names `nvengine`, `nv-rs` and `original`. Raul checks a Profile against the engine. The owner's answer. | [ADR 0049](adr/0049-no-fixed-limit-on-plugins-and-mods.md) |
| One area per step (question 7) | Adding the jobs of an area and removing the old commands are separate changes. The owner's answer. | [ADR 0056](adr/0056-one-interface-raul.md), amendment |
| Where screen logic lives | Rules in jobs, screen state in the front end. `raul-ui-model` and `raul-ui-service` are gone. The owner's answer. | [ADR 0052](adr/0052-raul-desktop-app-with-a-shared-web-front-end.md), amendment |
| Stability of `--json` | The output follows the program. A format is pinned only for files and for what another program reads. The owner's answer. | [ADR 0056](adr/0056-one-interface-raul.md), point 7 |
| `nvplay-api` | Not made. `raul play` is a job in `raul-jobs` over the engine adapters of `raul-engine`. This replaces the later part of the row of 2026-12-14. The owner's answer. | [design/raul-and-tools.md](design/raul-and-tools.md) |
| What Built means for Raul | A feature is Built when it can be used in the new `raul` or its window. Code that only the old programs reach is not Built. "n of m" counts Built and further. The owner's answer. | [ADR 0057](adr/0057-progress-tracks-capabilities-and-stages.md) |
| Features to capabilities | A table maps them by id prefix. No id is renamed. The owner's answer. | Tasks #83, #87 and #88 |
| First version of Raul | The core mod manager: find the game, set up, mods, Profiles, sort, stage, play and diagnose. The command line first. The owner's answer. | Task #92 |
| Systems that a pull request is tested on | Linux, unless it carries the label `all-os`. The merge queue tests all three. The owner's answer. | Task #110 |
| Two archives with the same file | The one loaded first wins, until observed. This replaces the row of 2026-12-15. The owner's answer. | [specs/observations/archive-same-file-winner.md](../specs/observations/archive-same-file-winner.md), Tasks #30 and #235 |
| Research for the engine map | Public documentation and the outlines that exist (D5). Code of other projects is not opened for it. The owner's answer. | Tasks #69 to #72 |
| Rows of the script function table | A row may exist without code and is then marked as not built. The opcode is optional. The owner's answer. | Task #21 |
| What the first code of the engine needs | All eleven points of Task #205 as recommended, S1 to S11, and the simulation is built now. The owner's answer. | [design/README.md](design/README.md#decisions-for-the-first-code-of-the-engine) |

Answered earlier on their issues, and written down here now:

| Row | Outcome | Where |
| --- | --- | --- |
| Collections with asset picks | `raul-modlist/1` stays. Older readers ignore picks. The version goes up when a reader must act on them. The owner's answer. | Issue #46 |
| Staging and `profile.json` | Staging refuses a Profile whose `profile.json` cannot be read or has a newer schema. The owner's answer. | Issue #47 |
| `picks set` | The chosen mod becomes the strongest; `--fallback` makes it the weakest. The owner's answer. | Issue #48 |
| Name of the duplicate error | `DuplicatePath`. The owner's answer. | Issue #49 |
| Exit codes of `cargo xtask tally` | Tally keeps its own: 0, 1 and 2. The set 0 to 5 is for `raul`. The owner's answer. | Issue #50 |
| Case folding inside archives | ASCII letters only until an observation says otherwise. The owner's answer. | Issue #55 |

## Settled on 2026-12-15

The owner's answers on the points left open by the switch of the nvmod crates to `nvdata-vfs` and by
asset groups and picks ([ADR 0054](adr/0054-asset-groups-and-picks.md)).

| Row | Outcome | Where |
| --- | --- | --- |
| Archive against archive order | Later wins until observed. The claim is a `[hypothesis]`; the observation request asks the running game which archive wins when two archives hold the same file. The owner's answer. | [specs/observations/archive-same-file-winner.md](../specs/observations/archive-same-file-winner.md) |
| A refused path in the Doctor | A path the VFS refuses (a `..` part, an absolute path, a control character, a link that leaves the mod folder) is also a Doctor finding, with the mod and the reason (`mod.path-refused`). The owner's answer. | [features/doctor.md](features/doctor.md) |
| Cost of the conflict view on the VFS | Accepted, and tuned later. `cargo xtask bench` measures the conflict view and the staging plan; tuning is tracked in [#14](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/14). The owner's answer. | [components/nvmod.md](components/nvmod.md), [features/contributor-checks.md](features/contributor-checks.md) |
| Keys for the current Instance and Profile | `config.toml` gets a key for the current Instance and one for the current Profile, in step 2 of the registry. The owner's answer. | Plan for the single `raul`, section 15 |
| `LaunchPlan.asset_picks` | Stays additive, with no protocol version bump, until the engine acts on picks. The owner's answer. | [features/asset-groups-and-picks.md](features/asset-groups-and-picks.md) |
| The mods variable of the real-file lane | Points at the `mods` folder of the Instance. The owner's answer. | [features/game-data-lane.md](features/game-data-lane.md) |
| Uncompressed textures | `nvdata-dds` gets a reader for uncompressed textures. The owner's answer; implemented by another change. | [components/nvdata.md](components/nvdata.md) |
| The archive views | One name rule for the views, and `get_bsa_file_sizes` moves to the shared reader. The owner's answer; implemented by another change. | [components/nvdata.md](components/nvdata.md) |

## Settled on 2026-12-14

The owner's answers on the plan for the single `raul` ([ADR 0056](adr/0056-one-interface-raul.md)); the plan's "Decisions" section has the table.

| Row | Outcome | Where |
| --- | --- | --- |
| Design of the job registry | A typed registry of job specs: `raul-job` (domain) and `raul-jobs` (service); parameters and schemas from request and outcome types through `schemars`; the command tree built at run time with clap's builder. No new external dependency. The owner's answer. | Plan section 11.5 |
| Exit codes | One set, nvmod's 0 to 5, mapped from job outcomes in one place. The owner's answer. | Plan 15.1 |
| Long jobs in the tool server | In the server's process, with progress and cancel. The owner's answer. | Plan 15.2 |
| Versioned `--json` schemas | Generated from the outcome types; only a contract that another program or a file reads stays pinned. The owner's answer. | Plan 15.3 |
| Paths and confirmations in the player tool set | Names, never free paths; read and plan only at first. The owner's answer. | Plan 15.5 |
| Where program tests live | Mostly in-process; very few real program runs. The owner's answer. | Plan 15.9 |
| The `lab` exception | One `EXCEPTIONS` row and a roles rule for `raul` on `nvdev-lab` behind the feature `lab`; a check that `lab` is off by default and in release builds. The owner's answer. | Plan 15.10 |
| One progress and cancel type | Converge on `nvbase-jobs`; the registry accepts only the uniform shape. The owner's answer. | Plan 15.12 |
| `nvplay-api` | For step 0 the job of `game find` lives in `nvplay-install`. The owner's answer. | Plan 15.13 |
| The window | The registry's runner and generated TypeScript types; in step 0 only the runner API and the schema export. The owner's answer. | Plan 15.14 |
| What a game install is | A folder is a game install only when the game's executable is present next to `Data`; its version is read as data and reported. The owner's answer. | [game-discovery.md](features/game-discovery.md) |

## Settled on 2026-12-13

Every other row that section 21 once held is closed, by a decision, by the owner's answer or
by a checked fact.

| Row | Outcome | Where |
| --- | --- | --- |
| Which moment the legal review gates | The repository may be public first. The first binary release, the first version that downloads game files or signs in to a store, the first approved analysis request, and the first published observation made through a script extender plugin waited for the review. The owner's answer. The review is done since 2027-01-01 and the gate is open ([ADR 0063](adr/0063-the-legal-review-is-done.md)). | Decision 55, [#51](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/51), [ADR 0043](adr/0043-the-repository-may-be-public-before-the-legal-review.md) |
| The drop list of old toolbox features | Five groups are dropped. The owner's answer. | Decision 58, [acceptance/old-toolbox-features.md](acceptance/old-toolbox-features.md) |
| The freeze rule for the old repositories | No freeze. They stay writable and the porter takes their changes like any other source. Archive by the archive gate, when the owner says so. The owner's answer. | Decision 60 |
| The engine's name and crate prefix | `nvengine` stays. The owner's answer. | Decision 59, [ADR 0017](adr/0017-placeholder-engine-prefix-nvengine.md) |
| Bevy 0.20, or plain wgpu without Bevy | Bevy | Decision 44, [ADR 0028](adr/0028-bevy-is-the-engine-framework.md) |
| Audio library | kira | Decision 45, [ADR 0029](adr/0029-kira-for-engine-audio.md) |
| The hash of the plan digest and of install manifests | SHA-256 | Decision 46, [ADR 0030](adr/0030-sha-256-for-digests.md) |
| `bevy_remote` or an own test-control channel; MCP tasks | Own protocol; no MCP tasks, a run id that is polled | Decision 47, [ADR 0031](adr/0031-own-test-control-channel.md) |
| Agent projections ignored by git, or committed | Committed for the profile `build`; `.agents/` stays the source | Decision 71, [ADR 0055](adr/0055-agent-projections-are-committed.md) |
| Typed ids for several tally catalogues; the name of the source field | From the family testkit; `ported_from` | Decision 49, [ADR 0033](adr/0033-tally-ids-from-the-family-testkit.md) |
| `cargo xtask affected`: own walk or determinator | Own walk. Reopens when `deps` pull requests cost more than an hour of CI a week. | Decision 50 |
| Two workspaces and two lock files | They stand, and Raul's window has a third. The measurement is made. | Decision 50, [ADR 0007](adr/0007-one-monorepo-two-workspaces-one-lock-policy.md), [ADR 0052](adr/0052-raul-desktop-app-with-a-shared-web-front-end.md) |
| Supersession of old ADR-0004 | Superseded. The same measurement confirms it; if the CLI-only cold build more than doubles, the GUI moves behind a feature or into its own workspace. | Decision 50, [ADR 0010](adr/0010-the-gui-joins-the-root-workspace.md) |
| mbx or sccache locally | mbx, no `build-dir` template | Decision 39, [ADR 0023](adr/0023-no-build-dir-template.md) |
| Cache in CI | The per-job Rust cache only. Measure for one week after publication, then decide on a remote cache. | Decision 50, [publication-checklist.md](publication-checklist.md) |
| Where original-game capture runs | The owner's Mac first (oracle class B, captures provisional), a Linux x86-64 machine later. The owner's answer. | Decision 51, [#52](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/52), [ADR 0040](adr/0040-oracle-classes-for-original-game-capture.md) |
| Offline period of the ownership record | 30 days, with a silent refresh after 7 | Decision 52 |
| Self-hosted runner machines; whether the home server holds a game copy | Self-hosted runners never run pull request code. The home cluster holds no game copy. No lane is scheduled without a registered runner. | Decision 53, [ADR 0041](adr/0041-self-hosted-runners-never-run-pull-request-code.md) |
| The cache bucket on the home server | Not set up. It follows the CI cache measurement above. | Decision 50 |
| DLL-plugin mods and graphics injectors; the fork's plugin interpreter | No DLL is loaded or interpreted. The interpreter is not continued. | Decision 54, [ADR 0042](adr/0042-no-windows-plugin-loading-in-the-engine.md) |
| Whether non-holdout parity diffs may show oracle values | Only values that an observation with status `done` records; never bulk game data | Decision 56 |
| `raul-engine-original` on Linux and macOS | Windows only | Decision 57 |
| Whether static analysis stays possible as a last resort | Yes: last resort, one owner-approved request per question. The owner's answer. | Decisions 43 and 59, [ADR 0027](adr/0027-documentation-and-observation-before-analysis.md) |
| Whether exposure (rule 11) ever expires | Never. The owner's answer. | Decision 59 |
| Whether the owner writes engine code | Per system: where the owner saw translated or decompiled code for a system, the owner reviews and others write. The owner's answer. | Decision 59 |
| Whether the capture harness moves ahead of the analysis workspace | Yes. The harness is phase 10, the analysis workspace phase 11. The owner's answer. | Decision 59 |
| Licence of innoextract, each extender, and the Remix API header | Read: innoextract Zlib; the header MIT; JIP LN GPL-3.0; JohnnyGuitar LGPL-2.1; xNVSE, ShowOff and kNVSE none. Extenders stay tier C whatever their licence. | [research/technical-decisions-2026-12-13.md](research/technical-decisions-2026-12-13.md), section 7; `ports/sources.toml` |
| cargo-hakari now or later | Now | Decision 33 |
| ADR file names | Sequence numbers while local, issue numbers after publication | Decision 35 |
| Merge queue needs an organisation account | `JorisJonkers-dev` is one. To prove after publication. | [publication-checklist.md](publication-checklist.md) |
| The laptop's OS | The development machine that was checked runs macOS on Apple silicon | Checked |
| Licence of ttwright-rs | GPL-3.0-only | Checked |

## Unverified points

Kept visible until someone checks them. None is a decision; each is a fact to find. Points
that were checked on 2026-12-13 are gone from this list; their findings are in the two research
notes.

- Whether the game and the script extender run on the Mac, in a Windows virtual machine with
  emulation or through a compatibility layer. Not tried. The first capture depends on it.
- Whether Windows runs with GPU passthrough on the home x86-64 machines.
- OpenCode in a worktree. Try it at first use; `agent doctor` reports the result.
- The projection formats of each agent tool, by running the tool: `.claude/settings.json` hook
  wiring, `.mcp.json`, `.codex/config.toml`, `.gemini/settings.json`.
- Whether Gemini CLI, OpenCode, Cursor and Copilot read `AGENTS.md` by themselves.
- The exact rmcp 3.x API for tasks. Moot while the lab does not use tasks.
- Whether kira implements the Doppler effect; whether the game uses mp3.
- The date of the next Bevy release.
- "Only" or "or later" in the licences of DepotDownloader and JIP LN NVSE.
- Zword on a 32-bit MSVC executable. Deliberately not tested: it matters only if an analysis
  request is ever approved.
- How far fnv-coop has diverged from nv-rs. Measured by the upstream scan when the first co-op
  piece is proposed for porting.
- Everything that needs the published repository: workflows, the ruleset, Renovate, the claim
  bot. See [publication-checklist.md](publication-checklist.md), "right after the first push".
