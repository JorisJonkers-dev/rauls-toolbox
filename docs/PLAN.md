# rauls-toolbox: plan and setup instructions

Status: merged from the owner's decisions and seven research documents on 2026-12-13, and amended the same day with the owner's answers in a design interview (decisions 14 and 29 to 38). This file is the single source of truth for the new monorepo. Where an older document disagrees with it, this file wins. A change to this file comes with an ADR in the same commit.

## 1. Summary

`rauls-toolbox` is a new monorepo that holds two products: **Raul** (Raul's tRusty Toolbox rebuilt: mod manager, launcher, load order, LOD, Tale of Two Wastelands) and a **new clean-room Fallout: New Vegas engine** (not named yet; working crate prefix `nvengine`). It is not a fork of any project and uses no submodules. The old `rauls-trusty-toolbox` repository is the seed and reference. The engine contains no code from the game, from decompilers, or from translations of the game's code. A porter agent takes licensed work from other projects piece by piece and records every piece in a ledger. Both products run natively on Windows, macOS and Linux without Proton or Wine. Raul finds or downloads the player's own game files, and the engine starts only after an ownership check against the player's Steam or GOG account. All old mods must keep working. Agent configuration lives in `.agents/` and works for every agent tool. Work is divided so that many worktrees, agents and people can work at once without constant merge conflicts. Engine code comes later; this document sets up the repository that the code will land in: rules, structure, CI, caches, provenance, a development lab with an MCP server, progress tracking on GitHub Pages, ticketing, and agent setup.

## 2. How to use this document

**For an agent.**

1. Read sections 3 and 4 first. The copyright rules override every other instruction, including speed.
2. Work through the bootstrap phases in section 20 in order. Each numbered step is one pull request. While the repository is local only (decision 29), each step is one signed-off commit on `main` instead, and checks that need GitHub are listed in `docs/bootstrap-status.md`.
3. A phase is finished only when every "done when" check passes.
4. Stop and ask the owner at each row of section 21 (Open decisions) that waits for the owner and blocks your step. Never pick for the owner.
5. When a step is unclear, ask. Do not guess.

**For people.** Sections 3 to 19 give the rules and the reasons. Section 20 is the checklist. Section 21 lists what still waits for the owner.

**What this document is not.** It says nothing about how game systems behave. That knowledge goes into `specs/` later, through the process in section 4.

**Names used here.** `nvengine` is the engine's name and crate prefix (decision 59). `cargo xtask …` is the developer entry point, `raul …` is the player entry point, and `lab …` is the test lab.

## 3. Decisions

All rows were decided by the owner on 2026-12-13 unless the status says otherwise. The numbers match `decisions.md`.

| # | Decision | Status |
| --- | --- | --- |
| 1 | Build the best combined project. NVForever's contributor rules do not bind this project. | Decided |
| 2 | Kim2091's New Vegas RTX (C++) may be adopted. C++ in the build is acceptable. | Decided |
| 3 | No submodules of other projects and not a fork of any of them. Work from other projects is taken daily. | Decided |
| 4 | Separate progress bars per kind of work and per source project. Changed 2026-12-15 (ADR 0057): progress is shown by track, capability, feature set and feature in four stages; bars per source project move to a later page of their own. | Decided; changed |
| 5 | Support for all old mods is kept. | Decided |
| 6 | Everything is gathered under Raul. | Decided |
| 7 | NVForever's co-op work is wanted. | Decided |
| 8 | Zword is used for analysis and observation loops. The engine is organised by system, not as a function-by-function copy of the original. Take from nv-rs and improve. Using the original binary for observation and analysis is wanted. Amended 2026-12-13 (decision 43, ADR 0027): documentation and observation come first; static analysis with Zword is a last resort, off by default, opened by one owner-approved request per question. | Decided; amended |
| 9 | Code must not infringe any copyright. | Decided |
| 10 | Native on Windows, macOS and Linux. No reliance on Proton. macOS and Linux get the game files through SteamCMD-like downloads. Players manage everything through Raul. | Decided |
| 11 | The engine and Raul are separate products in one monorepo. Efficient caching, CI only on what changed, mostly unit tests, limited integration tests, more of them for the engine. | Decided; the monorepo is the default ("we will have to see"), and `josh` keeps a later split possible |
| 12 | Raul's tRusty Toolbox is rewritten for the new approach, keeps most of what it does, and integrates the other projects. | Decided |
| 13 | The game boots only when ownership is verified on Steam or GOG. | Decided; offline period in decision 52 |
| 14 | Screenshots and frames rendered from game data are never published. NVForever's rule is adopted: they stay private on each developer's machine. Lab tools may return frames to local development sessions. Amended 2026-12-27: for development only, pictures that this project's engine draws from the owner's own copy may stand on a private page that only the owner can open. | Decided 2026-12-13; replaces the earlier "may be shared"; amended by [ADR 0062](adr/0062-private-pictures-of-the-real-games.md) |
| 15 | Imports are not automated copying. A porter agent decides per piece. From nv-rs it may take only original, non-translated code. | Decided |
| 16 | Static analysis may use the Steam executable. Amended 2026-12-13 (decision 43, ADR 0027): only inside an approved analysis request, only when the request says why the GOG executable cannot answer, and never when anything would have to be unpacked. | Decided; amended; DRM risk note in rule 8; the legal review is done since 2027-01-01 ([ADR 0063](adr/0063-the-legal-review-is-done.md)) |
| 17 | The documented interfaces of script extenders (xNVSE, JIP LN and others) are implemented. | Decided |
| 18 | Crate names are consistent and concerns are separated. | Decided; final naming in section 8 |
| 19 | A custom development MCP server: real game data tests, stability, mod tests, benchmarks, logs. | Decided; design in section 14 |
| 20 | Parallel local development with a shared build cache. | Decided; mbx after a bake-off, section 12 |
| 21 | The new repository is `rauls-toolbox`. The old `rauls-trusty-toolbox` is retired: it is the seed and stays writable (decision 60), and is archived when the rebuild covers it and the owner says so. | Decided; no freeze |
| 22 | Avoid churn and frequent conflicts. Many parallel worktrees and developers. Ticketing and communication that divide work without interference. | Decided; sections 11, 12, 16 |
| 23 | Agent configuration works for all agents. `.agents/` is the shared source, with `.agents/skills/` (Agent Skills standard) and `AGENTS.md`. | Decided; section 17 |
| 24 | Agent attribution is relaxed. Anyone may use agents and add attribution trailers. Nothing requires or strips them. "Agent Attribution Guard" style checks and hooks are removed. | Decided |
| 25 | All decisions and research are merged into one document. | Done: this file |
| 26 | The code-mod SDK and its WIT interface are licensed GPL-3.0. Code mods built with the SDK must use a GPL-3.0-compatible licence. | Decided |
| 27 | The naming review is accepted with its required changes, and the owner's ADRs 0004, 0026 and 0033 are reconciled in writing. | Decided; section 8.9 |
| 28 | Progress is tracked with the owner's own tool tally (`github.com/JorisJonkers-dev/tally`, GPL-3.0-only), moved into the monorepo (now `crates/tally`, decision 64). One catalogue per product. Reports are rendered in CI and deployed to GitHub Pages, not committed. The fork's progress generator is retired. | Decided; section 15 |
| 29 | The repository is built locally, with no remote, until every in-scope file of phases 0 to 6 is written and every check that can run locally passes. Scope of that run: skeleton and tooling only. tally is not moved, nothing is ported or seeded, and phases 7 to 11 wait. | Decided 2026-12-13 |
| 30 | The old `rauls-trusty-toolbox` keeps working. Phase 0 step 4 (freeze) is dropped by decision 60. | Decided 2026-12-13 |
| 31 | The engine's crate prefix is `nvengine`. It began as a neutral placeholder and became the name (decision 59). | Decided 2026-12-13 |
| 32 | The engine workspace depends on Bevy 0.20 from the first skeleton, so the two-lock isolation is proven with real numbers. | Decided 2026-12-13; the framework question is closed by decision 44 |
| 33 | cargo-hakari's `workspace-hack` is added from day one. | Decided 2026-12-13 |
| 34 | Rust 1.100.1, with a 7-day registry cooldown in Cargo and the same minimum release age in Renovate. | Decided 2026-12-13 |
| 35 | ADR files are numbered in sequence (`docs/adr/0001-slug.md`) while the repository is local. ADRs written after publication are named by their Decision issue number. Decisions that are hard to reverse and a real trade-off get their own ADR; the rest share one founding record. | Decided 2026-12-13 |
| 36 | One meaning per word: "tier" means a source tier only. Tests have test levels T0 to T4. The issue field that says who may take a Task is the Lane. | Decided 2026-12-13 |
| 37 | Everyone claims a Task before work, people and agents alike (changed 2026-12-13, ADR 0024). Agents are allowed and not required; no rule depends on whether an agent was used. Exempt: dependency and release bots, and fixes with the label `no-task` (at most 25 changed lines, one area, no new files). The repository carries a code of conduct, a security policy and a pull request template with provenance and clean-room questions. | Decided 2026-12-13 |
| 38 | Guard logic lives in `cargo xtask guard`, tested in Rust. The git hook is a small shell shim that calls it and chains to any hook the developer already has. | Decided 2026-12-13 |
| 39 | mbx is the local build cache, because several worktrees build at once. No `build-dir` template (ADR 0023). | Decided 2026-12-13 |
| 40 | A ported file is marked per file with a `Ported-From: <source>/<ledger id>` header line. `ledger check` compares the marks with the ledger (ADR 0025). | Decided 2026-12-13 |
| 41 | Data files spell the key `license`. | Decided 2026-12-13 |
| 42 | Test homes: unit tests in the crate, crate integration tests in its `tests/`, cross-crate headless tests in `nvdev-systest` and `nvengine-systest`. Standard libraries: proptest, insta, cargo-fuzz, cargo-mutants. Cheap gates in `cargo xtask lint`; coverage and mutation results are reported, not gating (ADR 0026, `docs/testing.md`). | Decided 2026-12-13 |
| 43 | Behaviour research follows a source ladder: public documentation, then the player's data files read as data, then observation of the running original game from the outside, then clear upstream code as a lead. Static analysis is rung 5: off by default, one written request per question, approved by the owner, recorded in a public register so the count can go to zero. Claims from it carry their own tag, `[analysed]`. The method is `docs/research-method.md` (ADR 0027). | Decided 2026-12-13 |
| 44 | Bevy is the engine framework. The engine pins one Bevy minor version and moves to the next in one `deps` pull request per release (ADR 0028). | Decided 2026-12-13 |
| 45 | kira is the engine's audio library, behind `nvengine-audio`. Bevy's audio is not used (ADR 0029). | Decided 2026-12-13 |
| 46 | Digests are SHA-256, written `sha256:<hex>`: the LaunchPlan digest and install manifests (ADR 0030). | Decided 2026-12-13 |
| 47 | The engine test-control channel is the project's own protocol in `nvdev-testctl-proto`, not Bevy's remote protocol. The lab does not use the MCP tasks extension: a long job returns a run id at once and is polled (ADR 0031). | Decided 2026-12-13 |
| 48 | Agent projections are ignored by git and written only for tools that need one. Tools that read `.agents/skills/` and `AGENTS.md` themselves get none (ADR 0032). | Superseded 2026-12-14 by decision 71 |
| 49 | Typed tally ids come from the family testkit, one catalogue per product. A catalogue item names its source with `ported_from` (ADR 0033). | Decided 2026-12-13 |
| 50 | Smaller technical points, closed together. `cargo xtask affected` keeps its own reverse-dependency walk and marks everything when a manifest or lock file changes. The two workspaces stand (ADR 0007, ADR 0010); the pull request that adds the desktop shell (first planned as `raul-gui`; decision 68) records the root lock size and the cold build time of `raul` before and after. CI starts with the per-job Rust cache only and decides on a remote cache after one week of measurements. Bevy's dynamic linking stays off and no linker is set in the committed configuration. steamroom sits behind a trait, pinned to an exact version, and SteamCMD stays until steamroom passes Raul's download tests on all three platforms. NUMOS is a reference for the sky model, not a dependency, until `nvengine-render` draws a sky of its own. Only the mod SDK's name needs reserving on crates.io. | Decided 2026-12-13 |
| 51 | A capture of the original game names its oracle class. Class A (Windows on x86-64 hardware with a real GPU) may prove values, orderings, state changes and timings. Class B (every other way to run the unmodified game) may prove values, orderings and state changes of game logic only. The first capture machine is the owner's Mac with Apple silicon, which is class B; a Linux x86-64 machine follows later. Until a class A machine exists, class B captures are provisional and timing requests stay open (ADR 0040). | Decided 2026-12-13 |
| 52 | The ownership record is valid 30 days from the last successful check. Raul refreshes it silently when it is older than 7 days and a network is there, and gives notice from 7 days before the end. The period is one constant, not a player setting. | Decided 2026-12-13 |
| 53 | Self-hosted runners never run pull request code. Pull requests and the merge queue run on GitHub-hosted runners. T3, T4 and capture run on the owner's machines from `main` only, as ephemeral runners or by hand. The home cluster holds no game copy (ADR 0041). | Decided 2026-12-13 |
| 54 | The engine loads no Windows plugins and interprets none. Documented extender functions are implemented natively; the rest is engine settings or code mods with the author's permission. The fork's plugin interpreter is not continued (ADR 0042). | Decided 2026-12-13 |
| 55 | The repository may be public before the legal review. Four things wait for the review: the first binary release, the first version that downloads game files or signs in to a store, the first approved analysis request, and the first published observation made through a script extender plugin (ADR 0043). | Decided 2026-12-13; the review is done since 2027-01-01 and the gate is open ([ADR 0063](adr/0063-the-legal-review-is-done.md)) |
| 56 | What a parity diff shows an agent: a hidden holdout shows pass or fail and the count; an ordinary scenario shows the oracle value only when an observation with status `done` records it; a value that restates game data in bulk is never shown or recorded, and the scenario compares hashes or counts. At least one scenario in five per system is a hidden holdout. | Decided 2026-12-13 |
| 57 | `raul-engine-original` is Windows only. Raul offers no path through Wine or Proton, supported or not. Observation by developers is lab tooling and follows decision 51. | Decided 2026-12-13 |
| 58 | The old toolbox's features are kept or reshaped except five groups (`docs/acceptance/old-toolbox-features.md`); the owner accepted the five. | Decided 2026-12-13 |
| 59 | Owner answers. The engine keeps the name `nvengine`. Static analysis stays a last resort with one approved request per question (decision 43). Exposure (rule 11) counts per system: where the owner saw translated or decompiled code for a system, the owner reviews and others write. Exposure never expires. The capture harness and the observation loop come before the analysis workspace (phases 10 and 11). | Decided 2026-12-13 |
| 60 | No freeze. The old repositories (`rauls-trusty-toolbox`, nvmod-rs, loot-rs, lodwright-rs, ttwright-rs, tally) stay writable after their seed. Each is a source like any other: the scout reports its new commits and the porter takes them piece by piece with a ledger entry. A repository is archived only when its catalogue is covered, a release of the rebuild has been out for 30 days, its issues are moved, and the owner says so. This replaces the freeze in decisions 21 and 30. | Decided 2026-12-13 |
| 61 | Every crate names one role (`domain`, `contract`, `service`, `adapter`, `driver`, `app`, `testkit`, `support`). Roles depend inward only; domain and contract crates do no input and output; a service does it only in named edge files; a driver never links an adapter. `cargo xtask deps` and `cargo xtask lint` check it. Seeded crates carry `role = "seeded"` until a Task sorts them (`docs/architecture.md`, ADR 0044). | Decided 2026-12-14 |
| 62 | Components share one shape. Groups `kernel/` (nvbase, nvdata, nvplay, nvsim), `mods/` (loot, lodwright, ttwright, nvmod), `apps/` (raul), `dev/` (lab, tally) and `engine/`; every component has `crates/`, `catalogue/`, `schemas/`, `fuzz/`, `notices/`, `docs/`, `README.md` and `component.toml`. Tool and app crates are named by role (`-core`, `-contract`, `-api`, `-<system>`, `-cli`, `-testkit`, `-systest`); loot splits into five. This replaces the folders of section 9 (`crates/<family>/`, `tools/`, top-level `catalogue/` and `schemas/`); the tree moves once, after all seeds are on `main`. Every file keeps the licence line its source gave it; own code and the combined work stay GPL-3.0-only; licence texts in `LICENSES/`, notices per source inside the component (ADR 0045, `docs/research/project-shape-2026-12-14.md`). | Decided 2026-12-14 |
| 63 | One component `kernel/nvdiag` for logs, crash reports, benchmarks, stability runs and the support bundle: `nvdiag-core`, `-contract`, `-api`, `-log`, `-testkit`. Raul and the lab both call `nvdiag-api`; the engine writes `nvdiag-contract` documents. `raul-bench`, `nvbase-crash` and `nvbase-log` are dropped as names. Crate folders inside a component are named by role (`core/`, `api/`, `adapters/<system>/`, `parts/<concern>/`); package names keep the component prefix (ADR 0045 amendment, ADR 0046). | Decided 2026-12-14 |
| 64 | Crates sit flat: `crates/<package-name>/` in the root workspace and `engine/crates/<package-name>/` in the engine workspace, the folder named like the package, as is common practice for Rust workspaces of this size. A component is a name prefix, not a folder. Schemas live in the `-contract` crate, pinned copies in the crate that reads them, shared fuzz workspaces in `fuzz/<component>/`, catalogues in `catalogue/<product>/`, notices in `notices/<source>/`. This replaces the group and role folders of decisions 62 and 63; roles and dependency rules are unchanged (ADR 0047). | Decided 2026-12-14 |
| 65 | Third-party work other than the game has one of three paths: port under a licence that fits, port from an open implementation of a proprietary library, or clean-room rebuild from public documentation, dependent mods' files and observation. Licensed extender source (JIP LN, JohnnyGuitar, AnhNVSE, UI Organizer) becomes tier B: each piece needs a reviewer's note that it holds nothing derived from the game's program. A rebuild stays compatible with the old (names, versions, opcodes, co-saves, setting keys). Documentation is reworded and cited; non-commercial and unlicensed text is never copied. Ported functions are marked `Port of ...`; `Translated from` stays a refused marker. Taken over from the nv-rs fork's ADR-0023 and made stricter (ADR 0048). | Decided 2026-12-14 |
| 66 | The engine and Raul have no fixed limit on plugins, mods or archives. There is one form id of 64 bits everywhere, also in the script VM, the extender functions and the code-mod interface: local id in the low 24 bits, the plugin's place above, equal to the original's value for the first 255 places. The 32 bits a plugin file stores exist only in the readers. Saves, the launch plan and co-op name a form by plugin name and local id. Plugin files do not change. Pieces ported from projects with 32-bit ids are changed on the way in. Proven by scale tests on synthetic load orders of 300 to 5,000 plugins. The original and nv-rs keep their ceiling and Raul says so (ADR 0049). | Decided 2026-12-14 |
| 67 | Extender plugin DLLs can run, in a sandboxed host process (`nvengine-dllhost`), never inside the engine. The host loads the 32-bit x86 code (through an emulator where needed), gives it the xNVSE plugin interface rebuilt clean-room and a small Windows shim, and bridges its commands to the script function table. Patching the original program and reading game objects by layout cannot work and are detected and reported: each DLL gets a verdict (runs, runs in part, does not run). A native row always wins over a DLL. Ids are 32 bits at this boundary only, through a session table. Off until a profile lists the DLL. This replaces "no DLLs are loaded" in section 8.8 and point 7 of section 8.6 (ADR 0050). | Decided 2026-12-14; emulator and shim by spike |
| 68 | Raul's desktop app is a Tauri shell around one web front end: the Vue component set of the design demo. The same package builds the app, the clickable demo with mock data and the GitHub Pages site with the wiki. The egui app is not ported as a whole; its logic that is not drawing moves into `raul-ui-model` and `raul-ui-service`. ADR 0052. | Decided 2026-12-14; crate folder, workspace and type bindings by spike |
| 69 | The owner's nv-rs fork is the stopgap engine: a placeholder that Raul drives as a program through `nvplay-contract` until `nvengine` can replace it. Its code stays in its own repository; none enters this one. Clean crates flow one way, from here into the fork, and each one removes translated code from the stopgap. A scoreboard per system is the plan. Work is two-sided: who has read the fork's translated code does not write that system's engine code here. ADR 0053, `docs/stopgap-engine.md`. | Decided 2026-12-14 |
| 70 | Players choose parts of mods per Profile: Raul sorts every mod file into asset groups (roads, terrain, rocks, architecture and so on) by rules that are data, and a pick names the mod that wins a group. Picks live in the Profile, go through `nvdata-vfs` as the one source of precedence, and are shared in mod lists as rules, never as files. First version: textures and meshes. | Decided 2026-12-14; [ADR 0054](adr/0054-asset-groups-and-picks.md) |
| 71 | Agent projections are committed, for the profile `build`, so a fresh clone works in every agent tool. `.agents/` stays the only source, and `cargo xtask agents sync --check` fails when a projection is stale. | Decided 2026-12-14; [ADR 0055](adr/0055-agent-projections-are-committed.md) |
| 72 | One interface: `raul` is the only program for users. Its commands, Raul's window and one MCP server (`raul mcp`) are faces of one job registry. `nvmod`, `loot-rs`, `ttwright`, `lodwright` and `nvdev-mcp` stop being programs; `raul-legacy` is retired area by area; `cargo xtask` stays the entry point of the repository. | Decided 2026-12-14; [ADR 0056](adr/0056-one-interface-raul.md) |

Superseded ideas from earlier documents. Do not implement them:

| Earlier idea | Replaced by |
| --- | --- |
| nv-rs fork as the engine base | A clean engine. nv-rs is one source among others, original code only. |
| "Hosted mode": a Rust DLL inside the player's `FalloutNV.exe`, Proton on Linux | Native standalone engine only. The original game is used by developers for observation, never as the players' host. |
| vendir mirrors in `upstream/`, Copybara imports, an Importer role | The porter agent, the scan and the ledger (section 13). No mirrors in the repository. |
| Static analysis on the GOG executable only | The Steam executable is allowed (decision 16). GOG is preferred where it gives the same answer. Since decision 43, static analysis of either executable is a last resort (rule 7), and rule 8 puts the GOG executable first. |
| Prefixes `vegas-`, `nve-`, `harness-`; one Cargo workspace; every crate created as a stub | Section 8. |
| `raul upstream`, `raul ledger` in the player binary | `cargo xtask upstream` and `cargo xtask ledger`. |
| `raul progress` and the fork's progress generator (`fork-progress.json`, SVGs committed by a bot) | tally (section 15). |
| `.claude/` as the home of agent configuration; rules in full in `CLAUDE.md` | `.agents/` and `AGENTS.md`; `CLAUDE.md` imports `AGENTS.md`. |
| Progress pictures and status pages committed by a bot (the fork, and loot-rs's `tally-progress.yml`) | Rendered in CI and deployed to GitHub Pages. |

## 4. Copyright rules

These rules come first. A change that breaks one is not merged, however good it is. Each rule has a check, so no rule depends on someone remembering it. Copy the rules word for word into `LEGAL.md` and reference them from `CONTRIBUTING.md` and `AGENTS.md`. This is not legal advice. The legal review was done on 1 January 2027, and the owner found the project as it is set up sufficient ([ADR 0063](adr/0063-the-legal-review-is-done.md)).

| # | Rule | Enforced by |
| --- | --- | --- |
| 1 | **No game content anywhere we publish.** No `.esm`, `.esp`, `.bsa`, `.nif`, `.kf`, `.dds`, `.ogg`, `.wav`, `.lip`, `.bik`, `.fos`, executables, or extracted or converted assets (textures, meshes, sounds, movies). This covers the repository, releases, CI logs and artifacts, issues, and every tool result sent to a remote model. No screenshots or frames rendered from game data either: not in the repository, docs, issues, pull requests, progress pages, releases or CI artifacts. Goldens, captures, recordings and reference screenshots are made by each developer from their own copy and stay private, in a folder outside the repository. One exception, for development only: the owner may put pictures that this project's engine draws from their own copy on a private page that only the owner can open, and a local development session may look at them to find faults ([ADR 0062](adr/0062-private-pictures-of-the-real-games.md)). Such a picture is on that page, in that session and in the private folder, and nowhere else: apart from the host of the page and the provider of that session no service or model gets it, and nothing public links to it. Who updates the page first checks that it is still private, and puts nothing there when it is not or when that cannot be found out; from a page that is no longer private these pictures are taken down at once. The exception holds for no capture of the original program and for no file of a game. | `game-data-guard` CI job and pre-commit hook: file types, magic bytes, size limits, every image refused unless its path is on the allow-list of `guard.toml`: the project's own images and those of a named public source with its notice. Lab output canary test (section 14.5). The private page of ADR 0062 is checked by hand by whoever updates it, because no tool sees it. |
| 2 | **No code from the game, its editor or the Gamebryo engine.** That includes decompiled, disassembled or translated code, and leaked source or debug symbols from any platform. | Build agents cannot reach such material. A clone check compares changed files with fingerprints of known translated code. Review. |
| 3 | **No mirrors, and no translated code from nv-rs or projects built on it.** Upstream code is read from clones in a cache outside the repository and is never committed as a mirror. From nv-rs, the owner's fork and fnv-coop, only original code may be ported. Nothing comes from the translation crates (`engine-fallout-*`, `engine-bs`, `engine-gamebryo`, `engine-havok`, `engine-core`, `engine-typed`, `research/engine-map`), and no file that contains a translation marker (`Translated from`, `Typed from`, `Xbox PDB`, `fnv_decomp`). Their built-in extender crates may be ported only if the extender they were translated from has a compatible licence. fnv\_decomp is never ported. | `ports/sources.toml` and the upstream scan of every pull request diff: excluded crates, marker strings, licence headers. The clone check. |
| 4 | **Copy only licensed, compatible code, and record it.** Every copied piece has a ledger entry (source, path, commit, licence, notices) and keeps its notices. Tier B pieces need a reviewer's note that the piece holds nothing derived from the game. | `cargo xtask ledger check` in CI; SPDX headers; cargo-deny for dependencies. |
| 5 | **Unlicensed code is never copied.** Repositories with no licence (for example FO4-Remix) are read-only references at most. | Source allow-list; review. |
| 6 | **Facts, not expression.** Format layouts, record and field meanings, opcode numbers and file names are facts and may be used, with a source tag. Text and data embedded in the game's program are not taken from the program. On-screen text comes from the player's data files at run time. A fact enters from the highest rung of the source ladder that can give it (rule 7). Evidence from observation is values, orderings, state changes and timings; never game text, script source, code or asset bytes. | Spec tags: `[documented]` with source, `[observed]` with method, `[analysed]` with the id of an approved analysis request, or `[hypothesis]`. An untagged claim is not accepted. Reference lists in the tally catalogues (`ref/*.tsv`) come only from public sources: the GECK wiki, documented NVSE and extender interfaces, and the owner's own observation of behaviour. Never names from decompiled code or PDB symbols. Each list is pinned with its source in `sources.toml`. |
| 7 | **Documentation first, observation second, analysis last.** Behaviour research follows the source ladder, in order: (1) public documentation, including the extenders' documented interfaces; (2) the player's own data files, read as data; (3) observation of the running original game from the outside; (4) upstream code the scan marked clear, as a lead only; (5) static analysis. A step down a rung is taken only when the rung above cannot answer the question, and the claim says so. The build side works on rungs 1 to 4 and never uses a decompiler, a disassembler or a debugger on the game. Rung 5 is off by default. It opens for one named question at a time, after a written request shows that rungs 1 to 3 cannot answer it and the owner approves the request in writing. It then happens only in a separate private workspace, with Zword or other decompilers, in sessions that never write to this repository. Its output reaches `specs/` only as plain-language behaviour, after a person reviews it, tagged `[analysed]` with the id of the request. Leaked source and leaked debug symbols are used on no rung. Every request, approved or refused, stays in the register under `specs/analysis-requests/`, so the count is public and can go to zero. | Separate agent profiles, hooks and MCP configs; no profile in this repository has a decompiler. The private workspace is a different repository. The analysis register. The method in `docs/research-method.md`. |
| 8 | **No DRM circumvention.** Players' copies are never modified. The engine never unpacks or bypasses DRM. Observation runs the game as its owner runs it: no debugger is attached to it and its program is never changed on disk. Static analysis, where rule 7 allows it at all, uses the GOG executable of the same version, which carries no DRM. The Steam executable (decision 16) is used only when the approved request says why the GOG executable cannot answer, and never when anything would have to be unpacked or decrypted: if its code section is encrypted, unpacking it is circumvention, and the legal exceptions for interoperability are narrow. | Review. Analysis tooling lives only in the private workspace. Each analysis request names the executable. Legal review before release. |
| 9 | **Mods are never redistributed.** Raul downloads mods from their own sites with the player's account. Behaviour from a mod is reimplemented only with its author's written permission, credited. | Review; one permissions file per reimplemented mod. |
| 10 | **Trademarks describe compatibility only.** No Fallout logos or art. Names and descriptions say the project is unaffiliated. | README and LEGAL template; review. |
| 11 | **Contributors confirm the rules.** Every commit carries a DCO sign-off. People who have worked from decompiled or translated game code, including in nv-rs, or who took part in an analysis request, write specs or Raul code, not engine code for the same systems. Agents start fresh, so they qualify for the build side as long as their profile is clean and their session holds no such material. Whoever finds that they have read something they should not have stops, reports the path only, and hands the task over. | DCO check; CODEOWNERS on engine areas; the clean-room question in the pull request template. |

Notes on scope:

- The DCO sign-off is a contributor statement. It is not an attribution check. Agent trailers such as `Co-authored-by` are allowed and optional (decision 24), and no check reads them.
- The two-sided process is the classic clean-room method. It lowers the copyright risk and does not remove it, especially for specs derived from decompilation. That is why static analysis is the last rung of the ladder, and why every use of it is recorded.
- The source ladder is about where knowledge of behaviour comes from. It does not change what may be copied: rules 2 to 5 decide that.
- NVForever will not accept code from a project whose analysis side used decompilation. Fixes can still go back to nv-rs, fnv-coop, ByroRedux and Kim2091's projects.
- Licences are not the obstacle: GPL-3.0, MIT, Apache-2.0, Zlib, CC0 and MPL-2.0 all fit into a GPL-3.0 project. Keep each source's notices, and keep MPL-2.0 files (cairn) under MPL.

## 5. Source repositories

Every project has a tier. The tier decides what may happen with its code. Licences were read from each repository on 2026-12-13.

| Tier | Meaning |
| --- | --- |
| Home | The owner's old umbrella repository: seed and reference. |
| A | May be copied with a ledger entry. |
| B | May be copied only where a reviewer confirms the piece holds nothing derived from the game. |
| Mixed | Original code may be ported. Code derived from the game never. The scan decides which is which. |
| C | Reference only. Never in the repository. Never opened by build agents. |

| Repository | Licence | Tier | What to take |
| --- | --- | --- | --- |
| [rauls-trusty-toolbox](https://github.com/JorisJonkers-dev/rauls-trusty-toolbox) (owner) | GPL-3.0-only | Home | Seed and reference for the rebuild. Retired when the owner says so (decision 30); archived once the rebuild covers it. |
| [nvmod-rs](https://github.com/JorisJonkers-dev/nvmod-rs) (owner) | GPL-3.0-only | A | Mod installs, deployment, conflicts, doctor |
| [loot-rs](https://github.com/JorisJonkers-dev/loot-rs) (owner) | GPL-3.0-only | A | Load-order sorting, masterlist |
| [lodwright-rs](https://github.com/JorisJonkers-dev/lodwright-rs) (owner) | GPL-3.0-only | A | LOD generation; already clean-room with a provenance ledger |
| [ttwright-rs](https://github.com/JorisJonkers-dev/ttwright-rs) (owner) | GPL-3.0-only (its `Cargo.toml`, checked 2026-12-13) | A | Tale of Two Wastelands builds |
| [NVForever](https://github.com/LootJunkieAzza/NVForever) | GPL-3.0-or-later | A | Format crates, headless simulation crates, code-mod host and WIT, parity lab, co-op networking, spec notes as a model |
| [Mojave Native](https://github.com/LeaderChef/mojave-native) | GPL-3.0-or-later | A | macOS and Metal build fixes |
| [NVRE](https://github.com/Simply-Sara/NVRE) | GPL-3.0-or-later | A | Script compiler (after a provenance check), schemas with confidence per field, the editor later |
| [openfnv](https://github.com/harzowl/openfnv) | GPL-3.0-or-later | Mixed | Format readers that cite public format documentation, and `xtask` lints, after the scan. Reclassed from A on 2026-12-14: its own documents state it uses a public decompilation of the game's program as a behaviour reference. Never its behaviour crates or parity tooling. |
| [NUMOS](https://github.com/Kim2091/numos-sky) | Apache-2.0 and MIT (two night-sky data files are CC BY-SA 3.0 IGO and are not taken) | A | Sky, atmosphere, clouds |
| [dxvk-remix](https://github.com/NVIDIAGameWorks/dxvk-remix) (NVIDIA) | Zlib; the API header `remix_c.h` carries MIT | A | Remix API headers for an optional Windows renderer backend |
| [Kim2091/dxvk-remix](https://github.com/Kim2091/dxvk-remix), branch `fnv/dev` | Zlib | A | The runtime features New Vegas RTX needs |
| [New-Vegas-RTX](https://github.com/Kim2091/New-Vegas-RTX) | MIT | B | The draw-routing design, Remix API usage, managed install for the original game |
| [Remix-Wrappers](https://github.com/Kim2091/Remix-Wrappers) | MIT | B | Reference |
| [forge-marketplace](https://github.com/Kim2091/forge-marketplace), [claude-session-link](https://github.com/Kim2091/claude-session-link) | MIT | A | Agent skills |
| [ByroRedux](https://github.com/matiaszanolli/ByroRedux) | MIT | B | Bink 2 decoder (its own clean-room claim), render test methods, agent setup as a model |
| [fnv-rewritten](https://github.com/m8es/fnv-rewritten) | MIT OR Apache-2.0 | B | Job system, frame-budget gate, streaming budgets. It reads fnv\_decomp as a behaviour reference, hence tier B. |
| [Reroaded](https://github.com/ewmb7701/fallout-new-vegas-reroaded) | CC0-1.0 | B | Little |
| [cairn](https://github.com/fringemonkey/cairn) | MPL-2.0 | B | Ideas for the corpus pipeline |
| [slaterain/nv-rs](https://github.com/slaterain/nv-rs) | GPL-3.0-or-later, translated code excluded by its `LEGAL.md` | Mixed | Original code: launcher, platform layer, renderer plumbing, tools, packaging, CI, tests. Never the translation crates or files with markers. Raul can also install its releases as an optional engine and second oracle. |
| [JorisJonkers-dev/nv-rs](https://github.com/JorisJonkers-dev/nv-rs) (owner's fork) | Same | Mixed | The fork's own additions (CI, fuzzing, scripts, docs), plus nv-rs's original code under the same rules |
| [fnv-coop](https://github.com/cranebeaker/fnv-coop) | GPL-3.0-or-later, built on nv-rs | Mixed | Its own co-op crates, simulator and checklist, after the scan. Never the nv-rs translation crates it carries. |
| [fnv\_decomp](https://github.com/momusdigital/fnv_decomp) | None | C | Analysis side only; never ported |
| [xNVSE](https://github.com/xNVSE/NVSE) and plugin sources (JIP LN NVSE, JohnnyGuitar NVSE, ShowOff NVSE, kNVSE) | xNVSE, ShowOff and kNVSE: none. JIP LN: GPL-3.0. JohnnyGuitar: LGPL-2.1. A licence does not change the tier. | C | Their documented interfaces (function names, parameters, return values, documented behaviour) are implemented natively. Their code is not read by the build side and not copied. |
| [FO4-Remix](https://github.com/Kim2091/FO4-Remix) | None | C | Nothing |

nv-rs marks translated material at its source with the strings `Translated from`, `Typed from`, `(Xbox PDB)` and `read against fnv_decomp`. Its `LEGAL.md` licenses contributors' original work under the GPL and excludes code translated from the game. The markers and the crate list make the two separable. nv-rs code from before 2026-10-16 also carries MIT.

Project evaluations (shallow clones of default branches, 2026-12-13; tests are counts of `#[test]` attributes, so they show volume, not depth):

| Project | Rust lines | Tests | CI workflows | Strongest at |
| --- | --- | --- | --- | --- |
| NVForever | 2.0 M | 17,030 | 5 | Sandboxed code mods (Wasmtime with versioned WIT, Luau), parity lab with hidden holdouts, tagged spec notes, `game-data-guard`, enhanced graphics, launcher with MO2 support |
| Mojave Native | 438 k | 3,846 | 0 | Bevy and wgpu on Apple silicon |
| NVRE | 365 k | 652 | 2 | Script compiler that reproduces all 2,576 compiled scripts of `FalloutNV.esm` byte for byte |
| openfnv | 57 k | 411 | 1 | `cargo xtask check`, per-crate unsafe ban, naming lint, boundaries as ADRs |
| slaterain/nv-rs | 5.6 M | 71,098 | 4 | Whole game playable by its own README; built-in extenders. A second oracle. |
| Owner's nv-rs fork | 6.1 M | 76,841 | 22 | CodeQL, coverage, fuzzing, packaging, divergence check |
| fnv-coop | 4.5 M | 57,280 | 2 | Headless `coop-sim` over a bad network; 709-item checklist with mutation twins |
| ByroRedux | 1.3 M | 15,099 | 6 | Bink 2 decoder, real-data corpus gates, golden frames, ray-tracing oracle |
| fnv-rewritten | 48 k | 320 | 1 | Frame-time regression gate, streaming under byte and memory budgets |
| New-Vegas-RTX | C++: 184 k with vendored libraries | 5 test folders | 0 | D3D9 proxy plus xNVSE plugin feeding RTX Remix |
| NUMOS | C++ and Slang: 24 k | Scenario tests | 0 | Physically based sky with a Vulkan reference backend |

The large numbers in the nv-rs line come from translating every function of the executable. They are not a measure of progress. None of the engines were run for this evaluation.

Tools used by the setup:

| Tool | Licence | Use |
| --- | --- | --- |
| [Zword](https://github.com/sai2fast/zword) | Apache-2.0 | Analysis side only, and only inside an approved analysis request (rule 7). Decompiles binaries to typed C, ships a CLI and an MCP server. Not tested on a 32-bit MSVC game executable; it is tested only if a request is ever approved. |
| [josh](https://github.com/josh-project/josh) | MIT | Splitting a directory out as its own repository, with history |
| [determinator](https://docs.rs/determinator) and cargo-hakari (cargo-guppy project) | MIT OR Apache-2.0 | Affected crates; `workspace-hack` |
| [cargo-nextest](https://github.com/nextest-rs/nextest) | MIT OR Apache-2.0 | Test runner, filtersets, archives |
| [tally](https://github.com/JorisJonkers-dev/tally) (owner) | GPL-3.0-only | Feature catalogue, typed ids, progress reports; is now `crates/tally` |
| [SteamCMD](https://developer.valvesoftware.com/wiki/SteamCMD) | Valve's terms, not open source | Fallback game download |
| [steamroom](https://docs.rs/crate/steamroom-cli/latest) | MIT OR Apache-2.0 | Rust Steam depot download as a library |
| [DepotDownloader](https://github.com/SteamRE/DepotDownloader) | GPL-2.0 | Second fallback downloader. Only ever run as a separate program, never linked. |
| [lgogdownloader](https://github.com/Sude-/lgogdownloader) | WTFPL | GOG downloads |
| [innoextract](https://github.com/dscharrer/innoextract) | Zlib | Unpacking GOG installers on macOS and Linux |

## 6. Platforms and game acquisition

The engine and Raul build and run natively on Windows, macOS and Linux. The original game's executable is never needed to play; only its data files are. Players never need Proton, Wine or CrossOver.

| Layer | Choice | Notes |
| --- | --- | --- |
| Engine framework | Bevy 0.20 (decision 44) | NVForever, openfnv and NVRE use Bevy, so ports from them fit. Mojave Native runs this stack on Apple silicon. |
| Graphics | wgpu: DirectX 12 or Vulkan on Windows, Vulkan on Linux, Metal on macOS | One renderer, three backends |
| Optional ray tracing | RTX Remix through its API, Windows only; NUMOS sky | Off by default. No platform depends on it. |
| Windowing and input | winit through Bevy; gilrs for gamepads |  |
| Audio | kira, behind `nvengine-audio` (decision 45) | ByroRedux uses kira, NVForever rodio |
| Physics | Rapier | Used by NVForever, openfnv and ByroRedux |
| Video | ByroRedux's Bink 2 decoder (MIT, tier B) | Plays the game's own movies |
| Code mods | Wasmtime components and Luau, from NVForever | SDK is GPL-3.0 (decision 26) |
| Raul's GUI | A Tauri shell around the Vue front end that the demo and the site share (decision 68, ADR 0052) | One component set instead of a demo and an egui copy; system web view on all three platforms |
| Packaging | AppImage and tarball on Linux; signed `.app` in a `.dmg` on macOS (universal binary); `.exe` installer and zip on Windows | The old release workflow already builds these |

**Getting the game files.** Fallout: New Vegas ships for Windows only (Steam app 22380, and on GOG). Raul offers these routes, in this order:

1. **Find an existing install.** Steam libraries on any OS, GOG installs, a folder the player points to, or a copy on another machine reached over the network.
2. **Steam download, built in.** Raul uses steamroom as a library, behind a trait and pinned to an exact version. The player logs in with their own account and Steam Guard. Only depots they own download.
3. **Steam download through SteamCMD.** If the built-in route fails, Raul installs SteamCMD (it exists for Windows, macOS and Linux) and runs:

- `steamcmd +@sSteamCmdForcePlatformType windows +force_install_dir <dir> +login <user> +app_update 22380 validate +quit`
- On macOS it can also come from Homebrew (`brew install --cask steamcmd`).

4. **GOG.** The player's GOG installers come through lgogdownloader or GOG's API. innoextract unpacks them on macOS and Linux without running them.

Rules for this module:

- Raul never stores passwords. Session tokens stay in the OS keychain.
- Files are verified against the depot manifests or installer checksums.
- Raul never writes into an existing install and never uploads or shares game files.
- steamroom is young (version 0.3 on 2026-12-13). SteamCMD stays as the fallback until steamroom has passed Raul's download tests on all three platforms.

**Observation of the original game is Windows-only and for developers.** Recording the original game's behaviour means running the original game. The capture plugin (`nvdev-harness`) is an xNVSE plugin built for i686 Windows on a Windows runner. It is never shipped to players. A capture names its oracle class (decision 51). The first capture machine is the owner's Mac with Apple silicon, where the unmodified game runs in a Windows virtual machine or through a compatibility layer: class B. A Linux x86-64 machine follows later; it is class A only when it runs Windows with a real or passed-through GPU. This is lab tooling for developers and changes nothing for players, who never need a compatibility layer.

## 7. Ownership check

The engine starts only for a player who owns the game on a store that sold it. Having the data files is not enough, because a pirated copy has the same files. Ownership is checked against the player's own store account, directly from their machine. No project server is involved, and nothing about the player is sent anywhere else.

| Store | How ownership is checked | Notes |
| --- | --- | --- |
| Steam | Raul signs in to the player's Steam account (the same sign-in steamroom uses for downloads, with Steam Guard) and reads the account's licences. Ownership means a licence that grants app 22380. | Family Sharing counts if Steam grants access. Third-party sign-in is tolerated for downloaders such as DepotDownloader but is not an official API. Keep a way to switch methods. |
| GOG | Raul signs in through GOG's OAuth login, as lgogdownloader does, and checks the library for Fallout: New Vegas. | The GOG release is DRM-free and checks nothing itself, so this is stricter than the original game on GOG. |
| Other stores | Added later, one crate per store. |  |

How it works:

1. **Store sign-in lives in Raul** (`raul-store-steam`, `raul-store-gog`). `raul account login --steam | --gog` runs the check and writes an ownership record: store, account ID hashed with a per-install salt, time of the check, and the data folder it belongs to. `raul account status` shows it.
2. **`nvplay-ownership` defines the record and validates it.** It has no network and no store dependencies, so the engine does not inherit them. Both Raul and the engine link it.
3. **The engine checks the record at every start**, including a direct start without Raul. With no valid record it starts only to a screen that sends the player to `raul account login`.
4. **Offline play.** A successful check stays valid for 30 days (decision 52). When a network is there, Raul refreshes a record older than 7 days silently with the stored session token, and asks the player to sign in only when the token no longer works. From 7 days before the end Raul shows a plain notice with the date. After the end the engine starts to the ownership screen; saves and settings are untouched. The record stores the latest time it has seen, so a system clock set earlier does not extend the period. The period is one constant in `nvplay-ownership`, not a player setting.
5. **The data folder is tied to the record.** The folder's files are verified against the store's manifest or GOG's installer checksums, so a record for one account does not make an arbitrary copied folder work.
6. **Developers, CI and the lab.** Tests never need a store account. The check sits behind an interface, and tests use a test implementation that cannot be built into release binaries. Lab runs launch through Raul's launch path, so the check applies to them too.

**What this can and cannot do (the GPL caveat).** The check stops casual piracy and shows clear intent. It cannot stop a determined person. The engine is GPL-3.0 software, so anyone may remove the check from their own build, and the GPL forbids adding terms that prohibit that. Official releases, the project's downloads and Raul always include the check, and `LEGAL.md` says plainly that playing needs a purchased copy.

## 8. Architecture: products, families and crates

### 8.1 Products and families

A prefix names exactly one family. The word after it names the concern. Names describe function, not ownership or history (no `fork-*`, no generic `-formats` or `-assets`). The dependency direction can be read from the name.

| Prefix | Rule | Workspace |
| --- | --- | --- |
| nvbase- | Foundation with no game knowledge. Tiny and near frozen, because every change rebuilds everything. | root |
| nvdata- | The game's file formats and their resolution. Headless. | root |
| nvplay- | What both a launcher and an engine link: contract, ownership record, install discovery. | root |
| nvsim- | Game simulation. Never Bevy, never a GPU. | root |
| nvmod- | Mod management, Raul side. | root |
| nvdiag- | Diagnostics for every product: the run log and its filter language, benchmark and stability reports, the support bundle (ADR 0046). | root |
| raul- | The app: CLI, desktop shell, jobs, store sign-in, engine adapters. | root |
| `loot-rs`, `lodwright-`, `ttwright-`, `tally` | Tools with their own names. | root |
| nvengine- | The engine product. The only family that may link Bevy. | engine |
| nvdev- | Development tooling. Never shipped, never published (`publish = false`). | root, non-default members |

A family is a name prefix, not a folder: every crate sits at `crates/<package-name>/`, or at `engine/crates/<package-name>/` in the engine workspace (decision 64). The one exception is the window of Raul, `apps/raul-desktop/`, a workspace of its own (section 8.4).

`devkit-` from the naming proposal is not used: `devkit` is taken on crates.io (0.1.0, 2024). `nvdev-` replaces it. On crates.io, `nvbase`, `nvdata`, `nvplay`, `nvmod`, `raul`, `lodwright` and `ttwright` were free on 2026-12-13; `nvsim`, `nvdev` and `nvengine` were not checked. Reserve only what gets published. `nv*` reads close to nv-rs and to NVIDIA, but `nvmod` already has 25 crates and consistency with it is worth more.

### 8.2 Dependency rules

Checked by `cargo xtask deps` on every pull request.

| Family | May depend on |
| --- | --- |
| nvbase | No internal crate |
| nvdata | nvbase |
| nvplay | `nvbase`, `nvdata` |
| nvsim | `nvbase`, `nvdata` |
| tools (`loot-rs`, `lodwright-*`, `ttwright-*`) | `nvbase`, `nvdata` |
| nvmod | `nvbase`, `nvdata`, `nvplay`, tools |
| raul | Every root family above. Never `nvengine`. |
| nvengine | `nvbase`, `nvdata`, `nvplay`, `nvsim`. Never `nvmod`, `raul` or tools. |
| nvdev | Any root family. It reaches the engine only as a program. |

Further rules:

1. Nothing shipped depends on `raul-*` or `nvdev-*`. One exception: `nvengine-testctl` links `nvdev-testctl-proto` (serde types only) behind the `testctl` feature.
2. Raul never links the engine. It drives engines as programs through `nvplay-contract`.
3. A test fails when a crate outside `nvengine-*` resolves `bevy`. The same test covers `wgpu`.
4. Each component uses the layer words `-core`, `-api` (in-process jobs: request, progress, cancel, outcome), `-contract` (versioned documents), `-cli`, `-testkit`. A layer crate is created only when a caller exists. Consumers use only `-api` and `-contract`; the old facade bypass (`raul-core` linking nine `nvmod-*` crates directly) is not repeated.
5. No crate without a caller. The lists in 8.3 reserve names. A crate is created by the pull request that brings its first caller or seed.
6. Features are additive only. No `test-support` features; one testkit crate per family instead.
7. `publish = false` everywhere except `nvengine-modsdk`.
8. Every crate root has `#![forbid(unsafe_code)]` unless its README says why it needs unsafe (FFI, the capture plugin). Clippy pedantic is on in the workspace lint table. `missing_docs` is enforced for public APIs.
9. Contracts follow the old ADR-0009: the producer owns the schema; integer `schema_version`; a reader accepts N and N-1 and refuses N+1; wire and on-disk contracts are separate classes. Schemas live in `schemas/<producer>/`. One `-contract` crate per producer replaces the four places contracts live today.

### 8.3 Crates per family

The lists reserve names (rule 5). Seeds come in through the ledger.

**`nvbase-`**: `-process` (subprocess runner; merges `nvmod-runner` and `raul-runner`), `-paths` (paths and OS directories), `-jobs` (the uniform job shape, from `nvmod-api` and `lodwright-api`), `-schema` (`schema_version` helpers), `-crash` (opt-in crash reports feeding the support bundle), `-discover` (build-script helper that finds entry files, so a table needs no hand-kept list; used by the script function table and the extender registration). Logging uses `tracing` directly. An `nvbase-log` crate is added only if the run-log format (redaction and retention, from `nvmod-runlog`) needs a home shared with the engine.

**`nvdata-`**

| Crate | Purpose | Seed |
| --- | --- | --- |
| nvdata-esm | Plugin container reader. Read-only until a writer has a caller. | Replaces three plugin-header readers (`lodwright-plugin-meta`, loot-rs `plugin.rs`, nv-rs `esm`); NVForever `fnv-esm` |
| nvdata-records | Typed record views, schemas as data, text encoding per language, Fallout 3 record shapes for TTW. One file per record type, generated registry. | NVForever and NVRE schemas |
| nvdata-bsa | Archives | Replaces four BSA readers (`nvmod-bsa`, `lodwright-assets`, nv-rs `bsa`, loot-rs `archives.rs`) |
| `nvdata-nif`, `nvdata-dds` | Meshes (including `.kf`), textures | `lodwright-nif`, `lodwright-dds`; NVForever |
| `nvdata-fos`, `nvdata-ini`, `nvdata-pe` | Original saves (import only); INI files; PE inspection | `nvmod-pe` and loot-rs `exe_version.rs` merge |
| nvdata-script | Bytecode model, decoder, function catalogue as data | NVForever `fnv-script` |
| nvdata-script-compile | Source to bytecode | NVRE's compiler, after a provenance check |
| nvdata-vfs | The single source of file precedence | NVForever `fnv-vfs`; `lodwright-assets` resolver |
| nvdata-loadorder | List model; `plugins.txt` and `loadorder.txt`. No sorting. | Part of `nvmod-loadorder` |
| nvdata-resolve | Record overrides, FormID and master remapping, conflicts | NVForever `fnv-world` |
| nvdata-menu | Menu XML | NVForever `fnv-ui` |
| nvdata-cli | Inspector binary `nvdata` | NVForever `fnvtool` as model |
| nvdata-testkit | Generators for synthetic plugins, archives, meshes, textures, saves | `nvmod-testkit`, `lodwright-testkit` |

Formats not yet placed (fonts, audio, video, lip, SpeedTree, FaceGen) get a crate when a caller exists.

**`nvplay-`**: `nvplay-contract` (the engine program protocol, as four modules with separate schemas: `protocol` for verbs, exit codes and the stop file; `events` for the progress stream; `describe` for capabilities and the engine's settings schema; `plan` for the LaunchPlan), `nvplay-ownership` (the ownership record and its validation; no network or store dependencies), `nvplay-install` (finding and verifying installs). The LaunchPlan carries: data folders in priority order, archive order, plugin order, INIs, the saves folder, a write (overwrite) folder, setting overrides only, the text encoding, the ownership record path, and a digest of its inputs.

**`nvsim-`**, one crate per game system, written from `specs/`: `-world` (worldspaces, cells, references, streaming), `-actors`, `-combat`, `-ai`, `-quests`, `-dialogue`, `-inventory`, `-time`, `-save` (the engine's own save format), `-physics` (Rapier), `-script` (the VM over a host trait), `-menu` (headless tile tree), `-net` (transport trait, NAT, relay and lobby clients), `-coop` (replication core and sync). More systems (perks, factions, weather) get a crate when their spec exists. Seeds: NVForever's headless crates (tier A); streaming budgets from fnv-rewritten (tier B).

**`nvmod-`** (seed: nvmod-rs, 25 crates): `-core`, `-api`, `-contract`, `-instance`, `-profile`, `-install` (FOMOD), `-downloads`, `-deploy` (writes the VFS view to disk, only for engines that need placed files), `-conflicts` (file and record view), `-sort` (the job that sorts a profile: loot-rs, journal, file times), `-saves`, `-backup`, `-journal`, `-mo2`, `-modlist`, `-compat` (verdicts), `-plan` (profile to LaunchPlan), `-catalog`, `-doctor`, `-testkit`. No `nvmod-vortex`: no Vortex code exists.

**`raul-`**: `raul` (binary), `-cli`, `-mcp` (the tool server), `-job` (the types of the job registry), `-engine` (one trait for every engine), `-modlist`, `-desktop` (the window: `apps/raul-desktop/`, a workspace of its own around the front end `apps/raul-ui/`; every GUI action is a CLI command), `-jobs` (orchestration through `-api` crates), `-setup`, `-bench`, `-update`, `-contract`, `-systest`, `-store-steam` (steamroom, SteamCMD), `-store-gog` (lgogdownloader, innoextract), and one crate per engine adapter so the adapters do not become a hotspot: `-engine-nvengine`, `-engine-nvrs` (nv-rs releases), `-engine-original` (the original game, optionally with New Vegas RTX).

**`nvengine-`**

| Group | Crates |
| --- | --- |
| app | `nvengine` (binary), `nvengine-app` (each crate exports one plugin group; the app lists groups only), `nvengine-testctl` (test-control channel, feature `testctl`) |
| client | `nvengine-assets` (Bevy asset source on `nvdata-vfs`), `-render`, `-render-remix` (Windows), `-sky`, `-ui`, `-audio`, `-video`, `-input`, `-settings` |
| mods | `nvengine-extenders`, `nvengine-codemod` (host), `nvengine-modsdk` (guest SDK, published, GPL-3.0, own semver and MSRV) |
| net | `nvengine-relay`, `nvengine-lobby` (server binaries) |
| ffi | `nvengine-remix-sys`, `nvengine-numos-sys` (feature-gated, outside default members) |

There is no engine API crate. Ported pieces meet the engine through `nvsim` host traits, Bevy plugin groups and `nvplay-contract`. An API crate is added when a caller needs one.

**`nvdev-`**

| Crate | Purpose |
| --- | --- |
| nvdev-lab | Lab library: typed requests and results, job supervisor, locks, run store, redaction, path sandbox, `EngineDriver`. No MCP, no clap. |
| nvdev-lab-cli | Binary `lab`; also `cargo xtask lab …`. `--json` prints the same result structs. |
| nvdev-mcp | The rmcp server. One tool per `nvdev-lab` request. No logic. |
| nvdev-testctl-proto | Wire types of the engine test-control channel. Serde only. |
| nvdev-parity | Comparators, scenario schema, recording format |
| nvdev-harness | The xNVSE capture plugin for the original game: i686 Windows, own folder, target and licence note, outside the default build |

`xtask` holds the rest as subcommands until they grow: `affected`, `deps`, `lint`, `sync-workspace`, `upstream`, `ledger`, `agents`, `agent`, `dev setup`.

### 8.4 Workspaces and lock files

There are three Cargo workspaces in one repository.

| Workspace | Contains | Lock |
| --- | --- | --- |
| Root | Every Bevy-free crate: `crates/`, `xtask/` | Cargo.lock |
| engine/ | `nvengine-*`. Path-depends on root crates. | engine/Cargo.lock |
| apps/raul-desktop/ | The window of Raul. Path-depends on root crates. | apps/raul-desktop/Cargo.lock |

Reason: the format, simulation and manager crates and their CI never compile Bevy. Measured lock sizes show the isolation is real: the old toolbox root lock has 394 packages and its nested GUI lock 795; NVForever has 627 in its root lock and 906 in its engine lock.

Costs, and how they are handled:

1. `[workspace.dependencies]` and lints are not shared between workspaces. `cargo xtask sync-workspace --check` compares them in CI.
2. cargo-deny runs twice.
3. Target folders are separate.
4. `cargo xtask affected` walks reverse dependencies in both workspaces, because a root change can break the engine.
5. One `rust-toolchain.toml` serves both workspaces (today 1.100.1). Bevy sets the floor.

**Lock policy (one policy, two files).** No third lock file is allowed. `fuzz/` folders are excluded from the workspaces and updated by Renovate only. Only Renovate (weekly, grouped) and pull requests labelled `deps` may change a lock file. CI fails any other pull request whose lock diff is not explained by its `Cargo.toml` diff. Dependency additions go in their own small pull request. Conflict recipe: take main's lock, then run `cargo metadata`. Root `Cargo.toml` uses member globs, so adding a crate edits no existing file; `[workspace.dependencies]` is sorted, one per line.

cargo-hakari keeps a `workspace-hack` crate in the root workspace so a dependency builds with the same features whether CI builds one crate or all. It is a generated shared file, so it is regenerated only in `deps` pull requests, and `cargo hakari verify` runs in CI.

### 8.5 Launcher model

Raul is the only launcher this project ships. The engine ships no launcher UI. It is a program that speaks `nvplay-contract` with the verbs `describe --json`, `check`, `play` and `scene`, shows its own in-game settings, and shows an ownership screen when the check fails. The contract only grows.

| Need | Answer |
| --- | --- |
| Three engines behind one contract | `raul-engine-nvengine` passes the plan natively. `raul-engine-nvrs` and `raul-engine-original` translate the plan to what those programs expect and deploy files with `nvmod-deploy`. |
| The engine works with any launcher | A supported direct start: `nvengine play --data <dir>` reads the standard `plugins.txt` and INIs. This also serves MO2 users who start programs through MO2's own file layer. The ownership record is still required. |
| MO2 profiles | Raul imports or reads the MO2 profile and builds the plan. The engine never reads MO2 itself. |
| Steam Deck game mode | `raul play --profile <name>` with no window, shortcut export, controller navigation in the GUI. |
| Stale plans | The engine's `check` compares the plan digest with the disk. |
| Crashes | The engine writes its own crash reports, since it may run without Raul, and offers a safe-mode start after a crash. |
| Co-op | A digest of what is played is part of the handshake: the game, and the plugins in their order with the digest of each file. So both sides prove the same mod set, wherever their folders are. |
| Settings | The engine owns its settings schema and exposes it through `describe`. |

Player commands (each is to exist first as a stub with help text and one argument-parsing test; status: only `raul game find --path` is built, `play` and `doctor` parse and answer "not available yet", and the rest are planned, not present): `raul game find | get --steam | get --gog | verify`; `raul account login --steam | --gog` and `raul account status`; `raul engine list | install | use <nvengine|nv-rs|original>` (`original` sets up the original game on Windows, optionally with New Vegas RTX); `raul play [--profile P]`; `raul mods …`, `loadorder …`, `lod …`, `ttw …` for the existing nvmod, loot, lodwright and ttwright functions; `raul compat static | play <list>`; `raul doctor`.

The old toolbox's features are the acceptance list for the rebuild: its 19 GUI pages, the setup pipeline (init, profile, stage, sort, verify; dry run; rollback; resume journal), MO2-style Instances and Profiles, MO2 import, Nexus collections by link, the doctor checks, engine channels (Stable and Rolling) and benchmarks.

### 8.6 Mod loading and the VFS

**The engine uses no staging.** The LaunchPlan lists mod folders in priority order and `nvdata-vfs` mounts them. No hard links and no Wine prefix. **nv-rs releases and the original game** still need placed files: `nvmod-deploy` writes the VFS view to disk (hard links, copies where links fail, never inside the base copy).

**One source of precedence.** `nvdata-vfs` decides every winner. `nvmod-deploy` and `nvmod-conflicts` take winners from it. Otherwise the conflict viewer, the deployed tree and the engine can disagree. Records are resolved once by `nvdata-resolve`, shared by the engine (load) and Raul (conflict viewer). The engine never sorts; `nvmod-sort` calls loot-rs.

Requirements for `nvdata-vfs`:

1. Two orderings at once: loose files by mod priority; archives by the INI list and then plugin load order. Any loose file beats any archive. The plan carries both.
2. Case folding with one fixed rule; case collisions inside one mod are reported; Unicode normalisation on macOS; Windows-1252 names inside archives.
3. Untrusted input: refuse `..`, absolute paths, and symlinks that leave the mod folder.
4. Runtime writes (mods writing configuration into `Data`) go to an overwrite folder, as in MO2.
5. Scale: no full directory walk per start. Raul writes a file index with the plan and the engine validates it cheaply. Mind open-file limits with hundreds of archives.
6. Bevy asset paths give `#` and `://` a meaning; the asset source uses opaque ids.
7. DLL plugins found in mod folders are reported and never loaded from there. A DLL runs only when the profile lists it, in the sandboxed host of ADR 0050 (decision 67).
8. Unverified precedence cases get a harness capture before they become code. The known order is INI archive list, then `Update.bsa`, then plugin archives in load order, then loose files. NVForever marks `Update.bsa` versus DLC order and "loose above all" as hypothesis.

### 8.7 Rendering, Remix and NUMOS

The main renderer is `nvengine-render` on wgpu through Bevy. Every graphics addition is a setting and starts off; original behaviour stays the reference the tests compare against.

New Vegas RTX is adopted twice (decision 2):

1. **On the original game, as a managed install (Windows).** `raul-engine-original` installs the Remix runtime and bridge, `d3d9.dll` and the xNVSE plugin from one build, and the scope configs. The runtime is Kim2091's dxvk-remix fork (branch `fnv/dev`), because the wrapper needs features standard Remix releases lack. Its `INCOMPATIBLE_MODS.md` and hook-compatibility notes become loot-rs and nvmod conflict rules, so Raul warns before a clash.
2. **In the engine, as a design.** The wrapper (C++, 184 k lines with vendored libraries, built on xoxor4d's remix-comp-base) spends most of its code getting the scene out of a closed engine. The engine already holds the scene, so `nvengine-render-remix` calls the Remix API (`remix_c.h`) from Rust through `nvengine-remix-sys`. Its document `fnv-api-only.md` is the plan: statics as retained instances, skinned actors with bone palettes, engine lights as Remix lights, sun and weather from game time, UI on the raster path. The Remix runtime targets Windows, so this backend is Windows only. The header carries the MIT permission text while its repository is Zlib (read 2026-12-13); the ledger entry for the header records MIT.

**NUMOS** (C++17 with Slang shaders, a GPU interface with a Vulkan reference backend) can draw sky, clouds and weather through `nvengine-sky` and `nvengine-numos-sys`. It needs wgpu's raw Vulkan access, which is `unsafe` and exists on Vulkan only, not on Metal or DirectX 12. Until `nvengine-render` draws a sky of its own, NUMOS is a reference for the sky model, not a dependency (decision 50).

C++ in the build: sources come in through the ledger into the `-sys` crates and build with the `cc` or `cmake` crate, with `bindgen` for headers. Parts that need MSVC build only on a Windows runner.

### 8.8 Scripting, extenders, code mods, co-op, saves, tools

**Scripting.** The VM runs vanilla quests and dialogue, so it is headless: `nvsim-script`, over a host trait. `nvdata-script` holds the bytecode model, the decoder and the function catalogue as data (one data file per function group). `nvdata-script-compile` compiles source to bytecode; the in-game console needs it too. Function bodies live in the crate of their domain.

**Extenders (decision 17).** The documented interfaces of xNVSE, JIP LN, JohnnyGuitar, ShowOff, kNVSE and others are implemented natively as more rows of the function table, rebuilt clean-room or ported under a fitting licence (ADR 0048, decision 65). A plugin DLL that nobody has rebuilt can run in a sandboxed host process, never inside the engine, and only for what it does through the plugin interface (ADR 0050, decision 67). Sources are the extenders' public documentation and observation. Bodies that are pure simulation sit in the `nvsim` crate of their domain; `nvengine-extenders` holds the registration and the bodies that need the client (UI, input, rendering), including TTW script functions.

**Code mods (decision 26).** `nvengine-codemod` hosts Wasmtime components with a versioned WIT interface, and Luau, with permissions and budgets (seed: NVForever's host and WIT, tier A). The host runs headless without the game. `nvengine-modsdk` is the guest SDK. The SDK and the WIT interface are GPL-3.0, so every code mod built with them must be under a GPL-3.0-compatible licence. State this in the SDK README and the templates. Templates and examples live outside the workspaces.

**Co-op (decision 7).** Combine the two projects by layer.

|  | NVForever | fnv-coop |
| --- | --- | --- |
| Players | Up to 6, plus split screen | Up to 4, plus split screen |
| Networking | Direct with NAT traversal (`nvf-nat`), encrypted relay (`nvf-relay`, about 15–20 KB/s per player), lobby-code server (`nvf-signal-server`), all self-hostable | UDP, with a Steam option |
| Sync | Quest sync per host, emotes, scripted moves, minigames; many rows "first version" | One shared story: 487 quest rules, host-decided kills and loot, shared dialogue, party saves, drift detection and repair by hash |

1. Transport from NVForever: port `nvf-nat`, `nvf-relay` and `nvf-signal` into `nvsim-net` behind one `Transport` trait. They depend little on the game, so they move first. A Steam transport can be a second implementation.
2. Sync from fnv-coop's own crates (`coop-core`, `-net`, `-session`, `-policy`, `-headless`), after the scan. They call into nv-rs's data model, so the porter adapts or reimplements them on `nvsim`. How far fnv-coop has diverged from current nv-rs was not measured.
3. Six players needs a check against fnv-coop's sync budget.
4. One checklist in fnv-coop's format with mutation twins; the simulator runs nightly.
5. `nvengine-relay` and `nvengine-lobby` need no database or disk. They can run as two small services on the owner's k3s cluster.

**Saves.** `nvsim-save` is the engine's own versioned format. Its head names the plugins in their order. Original `.fos` saves are read by `nvdata-fos` on explicit import only.

**Tools for mod authors.** The `nvdata` inspector (dump and verify ESM, BSA, NIF; a JSON contract that doubles as the parity candidate), Raul's conflict viewer (file and record), lodwright, ttwright, code-mod SDK templates, and later an editor based on NVRE.

**TTW, LOD, LOOT.** ttwright stays the TTW installer. At run time TTW is data: `nvdata-records` covers the Fallout 3 record shapes and the game identity is data, not a constant. There is no Fallout 3 family. lodwright generates LOD. loot-rs stays a library called by `nvmod-sort`; its plugin reader is replaced by `nvdata-esm` only behind its libloot oracle.

### 8.9 Reconciliation with the owner's existing ADRs

Record each row as a new ADR in the new repository (phase 0).

| Old ADR | What it says | What changes | Why |
| --- | --- | --- | --- |
| 0004 (separate GUI lock) | The GUI and engine lock stays out of the CLI lock, through a nested GUI workspace. | Superseded. The GUI joins the root workspace. The lock boundary moves to `engine/`, which is where Bevy lives. Do the measurement 0004 asks for once: root lock size and CLI-only cold build time, with and without the GUI crates. | Raul no longer links an engine, so the heavy closure is on the engine side. Affected-only CI does not compile GUI dependencies for CLI changes. |
| 0026 (engine contract) | The contract is defined in nv-rs, because the producer owns it. The engine works with any launcher. | `nvplay-contract` in this repository is the single definition. The nv-rs and original-game adapters translate to it. "Raul is the only launcher we ship" replaces "one launcher". The engine still works with any launcher through the direct start. | The new engine is the producer now. Three engines need one contract. |
| 0033 (proposed: releases and flat folders) | loot-rs and lodwright are folded in as unversioned, unpublished crates. ttwright stays a submodule. Folders are flat and named like the package. | Kept: loot-rs and lodwright keep their names and stop separate releases; existing crates.io versions of loot-rs stay, no new ones. Changed: ttwright is also folded in, with no submodule, after its licence check. Folders are `crates/<family>/<package-name>/`, so the folder is still named like the package and no two folders are called `core` or `api`. | Decision 3 and 12 (no submodules; rebuild in one layout). Short folder names are hard to search and easy for an agent to confuse. |

## 9. Repository layout

```
rauls-toolbox/
  Cargo.toml  Cargo.lock      root workspace (Bevy-free): `crates/*` members, lints, profiles
  rust-toolchain.toml  mise.toml  .cargo/config.toml
  areas.toml                  directory prefix -> area; generates CODEOWNERS and area:* labels
  crates/<package-name>/      one crate each, flat, the folder named like the package (ADR 0047)
                              schemas/ (a contract's own) and fuzz/ (one crate's) sit inside a crate
  catalogue/<product>/        tally catalogues, not crates
  fuzz/<component>/           fuzz workspaces of several crates, not crates
  notices/<source>/           licence notices and provenance of ported code
  xtask/  workspace-hack/
  engine/
    Cargo.toml  Cargo.lock    engine workspace (Bevy, wgpu)
    crates/<package-name>/    one crate each
  registry/                   scenarios/, settings/ ...: <area>/<id>.toml, one file per entry
  specs/                      behaviour specs, one file per topic
  ports/
    sources.toml              every source: tier, licence, excluded paths, markers
    ledger/<source>/<id>.toml one file per ported piece
  testdata/                   fixture generators only; no frames, nothing made from game data
  docs/adr/<issue>-slug.md    one decision per file
  docs/components/<name>.md   the overview of one component (the crates that share a name prefix)
  .agents/                    skills, subagents, hooks, profiles, MCP source (section 17)
  .github/                    workflows, rulesets, issue forms, CODEOWNERS (generated)
  guard.toml                  settings of the game-data guard: size limit, image allow-list
  AGENTS.md  CLAUDE.md  LEGAL.md  CONTRIBUTING.md  README.md  LICENSE
  GLOSSARY.md  CODE_OF_CONDUCT.md  SECURITY.md
```

File rules, each checked in CI. The layout block above follows [ADR 0047](adr/0047-flat-crates-folder.md); the tally catalogues are at `catalogue/<product>/` and a contract's schemas are in its `-contract` crate (`crates/<component>-contract/schemas/`):

| Rule | Check |
| --- | --- |
| A crate sits at `crates/<package-name>` (`engine/crates/<package-name>` in the engine workspace), and the package name has a known family prefix | cargo xtask lint |
| Every tracked path maps to exactly one area in `areas.toml` | cargo xtask lint |
| No hand-kept lists. Entries are files, discovered at build (build-script glob, or `inventory`/`linkme`). | Grep for banned central files |
| A hand-written Rust file is at most 1,500 lines; a warning starts at 800. Seeded files over the limit get one dated allow-list entry each and a split Task. | cargo xtask lint |
| No generated output, status page, progress picture or changelog edit in a normal pull request | Path filter |
| A pull request changes one area. More needs the label `cross-cutting` and owner review. | claim-scope |

Generated files that are committed: `CODEOWNERS` and the `workspace-hack` crate, because GitHub and Cargo read them from the tree, and the agent projections (decision 71), because agent tools read them from the tree. CI regenerates and compares each.

## 10. Test levels

Unit tests that need nothing but the crate carry the weight. A crate is ready for review only when `cargo nextest run -p <crate>` passes offline, without game files and without other products built.

| Test level | What | Needs | Runs | Size target |
| --- | --- | --- | --- | --- |
| T0 unit | Functions and types inside one crate; property tests; fuzz seed corpora; fmt and clippy | Nothing | Every pull request, affected crates only | Most tests; whole level under 2 minutes on CI |
| T1 crate integration | A crate's public API end to end on fixtures from the family testkit | Generated fixtures | Every pull request, affected crates only | A handful per crate |
| T2 engine integration | Headless runs on synthetic worlds: load, stream, tick systems, save and reload; the co-op simulator on synthetic data | Generated fixtures, no GPU | Pull requests touching `nvsim`, `nvdata`, `nvplay` or `engine/` | Tens. The engine's main safety net before game data. |
| T3 game-data integration | Corpus gates over real plugins and mods, parity replays, a scripted play route | The owner's game install; recordings in a private folder | Nightly and on manual dispatch, on runners with the game | Limited, chosen per system |
| T4 platform and GPU | Golden frames per backend (Vulkan, Metal, DirectX 12), window and input smoke tests, installer smoke tests | A GPU per platform | Nightly and before each release | Small |

Rules:

- **Fixtures are generated, never copied.** Testkits write minimal valid ESM, BSA, NIF, DDS and save files from code, with made-up names and values.
- **Game-data tests are a nextest profile.** They live in their own test binaries, belong to the test group `game-data`, and need a game-data environment variable (`NVENGINE_GAME_DATA`; it follows the engine name). In an ordinary run they skip with a clear message. In a T3 or T4 run a missing corpus is a failure, not a skip.
- **Every feature has a mutation twin**: a test that fails when the feature is deliberately broken. cargo-mutants checks it nightly on changed crates.
- **Fuzz every parser.** Each format crate has `cargo fuzz` targets; CI runs them briefly nightly and longer weekly. The seeds bring 15 (lodwright), 9 (loot) and 14 (nvmod) targets.
- **Snapshots for text output.** insta snapshots for CLI output, reports and generated configs.
- **Hidden holdouts.** At least one parity scenario in five per system keeps its failure details hidden from agents, so fixes cannot be tuned to the test. What an ordinary scenario may show is in decision 56.
- **Tests tag what they prove.** `covers(&[ids::…])` ties a test to a tally catalogue item (section 15).
- **Recordings and frames stay private.** Recordings, corpus results, saves and golden frames stay on owners' machines, in the lab store. CI shows only counts and scores. A number alone never passes a view: frame checks keep the image in the private store, where the owner can look at it.
- **Performance budgets are gates.** Frame-time and memory budgets are compared with the previous release at release time (from fnv-rewritten).

## 11. CI and caching

A pull request builds and tests only what its change can affect. The merge queue and the nightly run cover everything.

**Working out what is affected.** `cargo xtask affected` uses guppy's determinator. It compares the pull request with its merge base and returns every crate the change touches in both workspaces, directly or through dependencies, feature changes included. Its rules file adds what Cargo cannot see: a testkit change marks every crate that uses its fixtures; a change in `.github/` or the toolchain marks everything; docs-only changes mark nothing. The plan job turns the result into a nextest filterset (`package(a) | package(b) | …`) and job flags.

| Workflow | Trigger | Jobs |
| --- | --- | --- |
| pr.yml | pull\_request | `plan`; `guard` (game-data guard, ledger check, upstream scan of the diff, clone check, DCO, SPDX headers, naming lint, `xtask deps`, file rules, lock-diff rule, `claim-scope`, conventional title with crate scope); `fmt`; `clippy` and `test` on Linux for affected crates; `cargo xtask catalogue check --base`; macOS and Windows tests only for affected platform-sensitive crates (render, audio, paths, store, GUI) or with the label `all-os`; `deny` when manifests or locks change; the i686 Windows build when `nvdev-harness` changes |
| merge-queue.yml | merge\_group | Both workspaces, T0 to T2, on all three platforms |
| nightly.yml | Schedule, `workflow_dispatch` | Full T0 to T2; fuzzing; cargo-mutants on crates changed in the last day; coverage; unused-dependency check; T3 on runners labelled `game-data`; T4 on `gpu-*` runners. Data lanes call `cargo xtask lab …`. |
| pages.yml | Push to `main`, after nightly | `cargo xtask tally ingest` and `cargo xtask tally site`, lab numbers, deploy to GitHub Pages (section 15) |
| imports.yml | Daily | The scout fetches and scans every source and writes the upstream digest |
| `claims.yml`, `digest.yml` | Issue comments, schedule | Claim bot, expiry sweep, daily digest (section 16) |
| release.yml | release-please | Builds and signs installers per product and platform; installer smoke tests |
| agents-\*.yml | Schedule and pull requests | GitHub-side agent roles (section 17) |

**Merging.**

- Ruleset on `main`: merge queue, squash only, linear history, group size 1 to 5, required checks listed.
- Rebase, never merge main into a branch. Target branch life under 24 hours. Pull requests stay under about 400 changed lines in one crate. Import pull requests are exempt from the size target, not from the one-area rule.
- The pull request title is a conventional commit with crate scope (`feat(nvdata-bsa): …`). It becomes the changelog line. No pull request edits a changelog.
- **No bot pushes to `main`.** Bots open pull requests that go through the queue. No `[skip ci]` commits.
- release-please in manifest mode with components `raul` and `nvengine` (`nvengine-modsdk` joins when its crate exists; `tally` is not one of them), and one combined release pull request that stays open and up to date. tally's released binaries stay available to other repositories. Nightly builds come from tags, not commits.
- Renovate opens one grouped pull request weekly plus lock maintenance, off-hours, through the queue.
- CODEOWNERS requires the owner only for contract crates, root manifests, `.github/`, `areas.toml` and `docs/adr/`. Other areas merge on green checks plus one review by a different agent than the author. Agents never merge engine changes.
- Merge queue availability: public repositories owned by an organisation account. `JorisJonkers-dev` is one (checked 2026-12-13); prove the queue right after publication (`docs/publication-checklist.md`).

**Caching in CI.**

- **Compiler cache.** sccache as `RUSTC_WRAPPER`, backed by the GitHub Actions cache, or by an S3-compatible bucket on the home server once usage outgrows that. Untrusted jobs get `SCCACHE_S3_RW_MODE=READ_ONLY`.
- **Cargo cache.** `Swatinem/rust-cache` for the registry and `target/`, keyed per OS, job and workspace, written only from `main` and the merge queue so pull requests cannot fill it with one-off entries.
- **One feature set for every subset.** The `workspace-hack` crate (8.4). Without it, affected-only runs miss each other's caches.
- **Build once, test in parts.** `cargo nextest archive` builds test binaries once; partitions (`--partition hash:k/n`) run them in parallel jobs.
- **A CI profile.** `[profile.ci]` with `debug = "line-tables-only"`, incremental compilation off, and a fast linker (mold or lld) on Linux.
- **No wasted runs.** A concurrency group per pull request cancels superseded runs; path filters skip workflows a change cannot affect.
- mbx's GitHub Action is compared with sccache plus rust-cache later (section 12, phase 6 of its rollout). Never save the same data with two actions.

**The clone check.** On the private analysis machine, a tool computes winnowing fingerprints (hashes of overlapping token windows) of nv-rs's translated code and fnv\_decomp. Only the hashes reach CI, as a private artifact. CI compares changed files against them and fails above a threshold. The repository never holds the code, and the hashes cannot reproduce it. Making the fingerprints is hashing by a tool: nobody reads the code for it, and it needs no decompiler, so it is not a use of rung 5 (rule 7).

**Runners.**

- GitHub-hosted runners for Linux, macOS and Windows.
- Self-hosted runners on the owner's machines for T3 and T4, labelled `game-data`, `gpu-vulkan`, `gpu-metal` and `gpu-dx12`.
- Data-needing jobs use `schedule` and `workflow_dispatch` triggers only, so no pull request reads private material. Fork pull requests never run on a self-hosted runner.
- Do not schedule a lane that has no registered runner. ByroRedux had such runs queue for 24 hours.
- CI uploads numbers only.

## 12. Local parallel development

Goal: many agents and people build at once on one machine, each in its own worktree, sharing compiled dependencies, without corrupting each other and without oversubscribing CPU and RAM.

### 12.1 Choices

| Topic | Choice | Why |
| --- | --- | --- |
| Workspaces for agents | git worktrees | Native in Claude Code (`claude --worktree <name>`, `isolation: worktree` for subagents, `.worktreeinclude`, `WorktreeCreate` and `WorktreeRemove` hooks). Other CLIs are started inside the directory. Codex's built-in worktrees are reported by a third-party article only; OpenCode was not verified. |
| Separate clones, jj workspaces | No | Duplicate `.git` and the same cache problem; agent CLIs assume git. |
| One shared `CARGO_TARGET_DIR` | Never | Cargo takes a whole-directory lock, so agents serialise ("Blocking waiting for file lock"), and branch differences churn fingerprints. |
| Target layout | Per-worktree target plus a shared compiler cache | Isolation plus reuse |
| Shared cache | mbx (mr-boxington), after a bake-off | One machine-wide content-addressed store, a machine-wide CPU and RAM scheduler, automatic `target/` garbage collection |
| Fallback | Per-worktree `build-dir` template plus sccache | Works with plain Cargo |
| Bazel, Buck2, Pants, moonrepo, Nx | No | A second build graph that every agent would have to know. Revisit only if the repository becomes polyglot. |

### 12.2 What mbx is, and its limits

mbx is Jeff Dickey's shared, self-pruning Rust build cache, announced 2026-09-05 (MIT, about 800 stars, binaries for Linux, macOS and Windows). It is a `RUSTC_WRAPPER`-level cache plus a Cargo wrapper. You keep running Cargo.

- Cache keys avoid checkout paths, so worktrees share entries. Restores are reflinks (APFS, btrfs, XFS, ReFS) or read-only hard links (ext4).
- Dependencies are cached. Edited workspace crates keep private incremental state and are never published to the store.
- The scheduler budgets all logical CPUs and 85% of RAM across every Cargo run on the machine. `scheduler.tests` (off by default) puts test binaries under the same budget.
- Garbage collection removes targets unused for 30 days, targets of deleted checkouts, and anything over a disk budget.
- **It cannot be combined with sccache.** Both use `RUSTC_WRAPPER`. If one is already set, mbx defers and caches nothing.
- Link caching is bypassed for `-Cprefer-dynamic`, explicit `--target`, most `-C link-arg`, and `cdylib` on macOS and Windows. MSVC objects are reused only at the same path. So Bevy `dynamic_linking` links and Windows worktrees hit less than the Linux numbers suggest.
- Risk: mbx is about three months old and already at 2.x. Its benchmarks are the author's own, on Linux, on projects of 15 to 21 crates.

Author's benchmarks (two projects): a new worktree at the same commit took 1.5 s and 26.7 s with mbx against 22.4 s and 38.8 s with plain Cargo; the next commit 5.8 s and 13.3 s against 25.1 s and 40.7 s; six parallel jobs 32 s and 67 s against 54 s and 179 s sequential, with peak compilers down from 170 to 30. The edit loop is unchanged. One real cost for agents: the first edit to a crate after a restore took 9.6 s and 29.3 s against 2.3 s and 7.6 s, then normal.

Alternatives checked: kache (same idea, compiler wrapper only), sccache (mature; cross-worktree hits need `basedirs`; caches nothing that invokes the system linker), cargo-worktree (isolation only), and Cargo's own cross-workspace cache (a 2026 project goal; nightly prototype only).

### 12.3 Setup

Dev profiles in both workspaces: `opt-level = 1` and `debug = "line-tables-only"` for workspace crates, `opt-level = 3` and `debug = false` for dependencies, and a `debugging` profile with full debug info.

`.cargo/config.toml` (committed, identical for every agent):

```
# No build-dir: the bake-off of 2026-12-13 showed that a build-dir template switches off mbx's
# sharing between worktrees (docs/parallel-development.md, ADR 0023).

[target.x86_64-pc-windows-msvc]
linker = "rust-lld.exe"
# Linux: select mold through mbx linker settings. Plain-Cargo fallback:
# [target.'cfg(target_os = "linux")'] rustflags = ["-C", "link-arg=-fuse-ld=mold"]
```

`mise.toml` (committed) pins Rust (with `mr_boxington = true`), `mr-boxington` (a fixed version, not latest) and `cargo:cargo-nextest`.

Once per machine:

```
mbx setup && mbx doctor
mbx settings set target.evict_first <the folder of the worktrees, section 12.4>
mbx settings set scheduler.tests true
mbx settings set scheduler.reserve_cpus 2        # keep the desktop responsive
mbx settings set gc.max_total_size 150GiB        # adjust to disk
```

Rules for every agent, stated in `AGENTS.md`: always run `mise exec -- cargo …`; never set `CARGO_TARGET_DIR`, `RUSTFLAGS` or `RUSTC_WRAPPER`. An exported `RUSTFLAGS` changes every cache key. Bevy `dynamic_linking` is a dev-only xtask flag, never in release. rust-analyzer gets its own target directory.

### 12.4 Worktrees: `cargo xtask agent`

Worktrees live outside the repository, next to the clone: `<parent>/worktrees/<clone>/<name>/` for a clone at `<parent>/<clone>` (changed 2026-12-24; first `.claude/worktrees/` inside the clone). `--worktrees <folder>` names another folder. The branch name comes from the claim (section 16): `<type>/<issue>-<slug>`.

`cargo xtask agent new <name> [--base <ref>]`:

1. `git worktree add <folder of the worktrees>/<name> -b <branch> <base>`.
2. Copy `.worktreeinclude` entries, so non-Claude agents get the same files, and run `cargo xtask agents sync` in the worktree.
3. Write `.env.agent` with `CARGO_TERM_PROGRESS_WHEN=never` and, only in fallback mode, `CARGO_BUILD_JOBS` and `NEXTEST_TEST_THREADS` set to cores divided by expected agents.
4. Run `mise trust`, then `mise exec -- cargo check --workspace` to seed from the store. Print `mbx explain --last` if hits are low.
5. Print launch lines: `cd` into the worktree, then `claude`, `codex` or `opencode`.

Companions: `xtask agent list`, `xtask agent rm <name>` (`git worktree remove`; mbx collects the target), `xtask agent doctor` (`mbx doctor`, `mbx cache stats`). The same logic can be registered as the `WorktreeCreate` hook, which is not done yet; until then `claude --worktree` makes its worktree inside the clone, so use `xtask agent new`.

**Why agents cannot corrupt each other.** Each worktree has its own target and incremental state. The shared store is content-addressed, edited crates are never published, and restores are reflinks or read-only hard links. The remote cache is read-only for agents.

**Turn-taking on one machine.** The mbx scheduler bounds compilers. nextest test groups serialise GPU and engine tests. The lab's locks (section 14.3) hand out the GPU. session-link's registry and heavy-job lock let same-machine sessions find each other by role; nothing durable goes there.

### 12.5 Shared remote cache

Cache entries are keyed on toolchain, target, features, profile and flags. Reuse across machines happens only between machines with the same OS and toolchain. If the laptop runs macOS or Windows, the Linux server and CI caches do nothing for it.

- **Server.** An S3-compatible store on the home server (i9) behind HTTPS on the tailnet (MinIO, Garage or SeaweedFS). mbx refuses plain `http://` except loopback. Clients point at the bucket, or at `ghcr.io/jdx/mbx-cache` (needs PostgreSQL for metadata).
- **Writers.** Only trusted-branch CI (push to protected `main`) and the self-hosted runner. mbx's client policy is not an access boundary; enforce with server grants or a read-only bucket credential.
- **Laptop and agents.** A read-only credential (`remote.mode = "read-only"`). Agent-built artifacts never enter the shared remote, which removes cache poisoning by a misbehaving agent.
- **Namespace.** `remote.namespace = "rauls-toolbox/main"`, set in global config or `MBX_REMOTE_*`, not in the repository's `.mbx.toml`.
- **Eviction.** A 30-day lifecycle rule on the bucket plus `mbx-cache --sweep-metadata-older-than-days 35`. Local: `gc.max_total_size`.

### 12.6 Rollout

| Step | Work | Done when |
| --- | --- | --- |
| 0 Bake-off (half a day) | On the real workspace and the laptop's OS, time: cold build; second worktree at the same commit; next commit; first edit; three concurrent `cargo test`. Compare (a) plain Cargo with `build-dir`, (b) sccache with `basedirs`, (c) mbx, (d) optionally kache. | A results table is recorded. The winner beats (a) by at least 2x on "second worktree" and is not worse than 1.5x on the edit loop. |
| 1 Baseline | Profiles, linker, pinned toolchain, hakari, nextest config, `build-dir` fallback | `cargo build` in two worktrees runs concurrently without "waiting for file lock" |
| 2 Local shared cache | mise and mbx, settings above, `AGENTS.md` rules | A fresh worktree's `cargo check --workspace` reports over 90% hits on dependencies; `mbx analyze` shows no unexpected bypass class |
| 3 Agent command | `xtask agent new/list/rm/doctor` and the `WorktreeCreate` hook | One command yields a building worktree for Claude Code, Codex and OpenCode; removing it frees disk within one GC interval |
| 4 Load control | `scheduler.tests`, `reserve_cpus`, nextest groups for GPU tests | Four agents building and testing at once: no OOM kill, the machine stays usable, peak compiler count bounded |
| 5 Remote (Linux only) | Object store on the home server, read-only laptop credential, CI writer on `main` only, lifecycle rule | A clean self-hosted runner builds `main` with mostly hits; a pull-request job cannot write (tested); bucket size is stable after 35 days |
| 6 CI decision | Compare `jdx/mr-boxington-action` with sccache plus rust-cache on the real pipeline | Decision recorded with median wall-times over at least five runs |

Gains are to be measured in the bake-off, not promised.

## 13. Taking work from other projects

A porter agent decides what comes in, piece by piece. Nothing is copied automatically. Deterministic tools give the agent clean inputs and enforce the hard limits. The agent judges what each piece is, whether it is worth taking, and how.

1. **Inputs stay outside the repository.** `cargo xtask upstream fetch <source>` clones or updates a source into `~/.cache/raul/upstream/<source>`, pinned to a commit. Nothing from the cache is committed. `ports/sources.toml` lists every source with its tier and licence and, for Mixed sources, the excluded paths and marker strings.
2. **The scan comes before the agent reads.** `cargo xtask upstream scan <source> [<path>]` classifies every file:
   - *clear*: compatible licence, no exclusions.
   - *excluded*: a translation crate, a file with a translation marker, or an incompatible or missing licence.
   - *review*: a tier B file, or a built-in extender crate whose source licence must be checked. The porter's hooks let it open only *clear* and *review* files. *Excluded* files are never shown to it.
3. **The porter decides per piece.**

| Kind | Meaning | What lands in the repository |
| --- | --- | --- |
| Direct port | Taken as is, with its notices | The file, unchanged apart from paths and names |
| Adapted port | Taken and changed to fit our crates, names and tests | The changed file; the ledger keeps the upstream commit so the diff stays visible |
| Reimplementation | Our own code, written after reading a *clear* piece | New code; the ledger names what was read |
| Spec only | Behaviour worth having, but its source is *excluded* | Nothing from the source. The behaviour is researched through the source ladder (rule 7), starting from documentation and observation, and written as a spec; a builder implements it later. |
| Reference only | Useful to know, nothing to take | A ledger note |
| Skip | Not useful | A note in the upstream digest |

4. **The ledger has one file per piece**, `ports/ledger/<source>/<id>.toml`, so parallel ports never edit the same file:

```
id = "launcher-steam-detect"
source = "nv-rs"
upstream_path = "crates/nv-launcher/src/steam.rs"
upstream_commit = "<commit>"
home = "crates/nvplay-install/src/steam_detect.rs"
kind = "adapted"           # direct | adapted | reimplementation | spec | reference
scan = "clear"             # the scan result for every upstream file used
license = "GPL-3.0-or-later AND MIT"
notices = ["LICENSE", "LEGAL.md#licence"]
reason = "Steam library discovery on all three platforms"
reviewed_by = "<person or reviewer agent>"
```

5. `cargo xtask ledger status` shows per piece whether it is still identical to upstream, how far it has drifted, and whether upstream has moved. `cargo xtask upstream diff <source>` shows changes since the ledger's commits.
6. **Hard limits, checked by CI and never by the agent's judgment:** every file under a ported crate has a ledger entry; every upstream file an entry names scanned *clear* or *review* at that commit; no marker string appears anywhere in the diff (the scanner's own configuration and the rules documents are exempt); the clone check passes; licences match the tier rules.
7. **The daily round.** The scout fetches and scans every source and writes the upstream digest, sorted by kind of work, and opens Import issues. The porter claims an Import issue, decides per piece, and opens one pull request per coherent piece with a port report: what was taken, its kind, why, the scan results, the tests added. The reviewer checks the report against the diff. The owner merges.

The owner's own repositories are seeded the same way: each seeded file gets a ledger entry (tier A).

## 14. Development lab and MCP server

### 14.1 Principles

1. **Library and CLI first.** `nvdev-lab` holds the logic, `lab` is the CLI, and `nvdev-mcp` is a thin third crate. The MCP adds discoverability, structured output, queueing and safety, not logic. A contract test generates the MCP tool schemas and the CLI's JSON schemas from the same structs and fails when a tool has no CLI twin.
2. **State lives on disk.** Each agent session spawns its own stdio server, so the queue, locks and job state are OS file locks and detached job supervisors, not server memory.
3. **Everything a tool returns goes to a remote model.** Output holds numbers, verdicts, redacted log lines and frames only. Frames reach local development sessions only (owner decision, 2026-12-13) and are never published: not in issues, pull requests, CI artifacts or the progress site.
4. **CI calls `cargo xtask lab …`, never the MCP.** Cloud agent workflows get no lab server; they read the published progress data.

Transport: stdio by default, registered through `.agents/mcp.toml` with a pinned local binary. The SDK is rmcp (3.13.0 released 2026-12-09). For the home server, prefer a self-hosted runner or SSH calling `lab`; if HTTP is wanted, use loopback behind an SSH tunnel with a bearer token and Origin and Host checks, because binding to 127.0.0.1 is not an authentication boundary. The MCP specification of 2026-07-28 removed sessions, so tools are stateless and use `job_id` and `run_id` handles.

### 14.2 Tools, ranked by benefit

Needs: **D** game data, **G** GPU, **W** Windows. Every long tool returns `{job_id, run_id}` at once.

| # | Tool | Does | Needs | Risk |
| --- | --- | --- | --- | --- |
| 1 | test\_run | A test level for affected or named crates; counts and first failures | — | Low |
| 2 | `job_get`, `job_wait`, `job_cancel`, `queue_status` | Poll, bounded wait (at most 90 s), cancel; who holds the GPU | — | Low |
| 3 | `logs_summary`, `logs_search`, `crash_get` | A run in under 40 lines: verdict, fps, hitches, errors, crash groups | — | Medium |
| 4 | smoke\_run | Named scenarios; verdicts plus downscaled screenshots | D G | Medium |
| 5 | corpus\_gate | Parses and round-trips every asset of the real install per format; deltas against baselines | D | Low |
| 6 | build\_get | Resolves `working`, a ref, a pull request, `nv-rs@<tag>`, `original`, `original+rtx` to a cached binary | — | Low |
| 7 | `bench_run`, `bench_compare`, `baseline_list` | Warm-up plus 5 passes, median, noise floor, per-machine baselines. `REGRESSION` only beyond both limit and noise. | D G | Medium |
| 8 | ab\_compare | Two builds, mod lists or settings in one table | D G | Medium |
| 9 | soak\_run | Cell sweep, tour, battle, timed soak; hang detection, memory, crash grouping | D G | Medium |
| 10 | `frame_capture`, `golden_check` | Deterministic frames compared by SSIM and MAE plus a noise run | D G | Low |
| 11 | `session_start`, `session_cmd`, `session_stop` | A live engine under the test-control channel | D G | High |
| 12 | `modlist_apply`, `mod_smoke` | A side Instance from a mod-list file through Raul, then doctor and smoke; never the owner's own Instance | D (G) | Medium |
| 13 | `save_list`, `save_inspect`, `save_roundtrip` | Fixture saves by handle, never bytes | D | Medium |
| 14 | `parity_replay`, `parity_diff`, `parity_next` | Replays a recording, diffs with typed comparators, returns scores and a work list; holdouts redacted | D (G) | High |
| 15 | parity\_record | Queues a capture of the original game; owner-confirmed | D G W | High |
| 16 | profile\_capture | Span table, hitch list, frame-budget verdict; the trace stays on disk | D G | Low |
| 17 | `history_query`, `progress_snapshot` | Trends per metric, scenario and build | — | Low |

Resources (read-only): `lab://machine`, `queue`, `scenarios`, `suites`, `baselines`, `runs/{id}`, `runs/{id}/frames/{name}`, `progress`. Prompts: `triage-run`, `perf-regression`, `parity-next`, `nightly-report`.

**Three engines, one trait.** `EngineDriver` has three implementations: `TestCtl` (the engine, full control), `SceneEnv` (nv-rs releases), `Oracle` (the original game, through the xNVSE plugin). Benchmarks across them are meaningful only on the shared route suite that stands on markers. The original game stops when it loses focus, so it always takes the machine exclusively. New Vegas RTX is a different renderer; compare it only with itself. nv-rs releases come only through Raul's engine store with checksum verification.

### 14.3 Jobs, locks and the store

- `*_run` validates, writes `jobs/<job_id>/request.json`, spawns a detached `lab job-exec <job_id>` supervisor and returns. The supervisor takes locks, runs, writes `status.json` and `events.ndjson`, and survives the MCP server and the agent session.
- Optional mapping to the MCP tasks extension. Claude Code polls `tasks/get` from v2.1.304 and moves calls longer than two minutes to the background.
- Confirmation (baseline moves, `parity_record`) uses elicitation. With no human present the tool refuses.

| Lock | Mode | Used by |
| --- | --- | --- |
| gpu | exclusive | bench, A/B timing, profile, original-game capture |
| gpu | shared, N slots, staggered starts | smoke, frames, soak, sessions |
| build | one per target dir | `build_get`, `test_run` |
| instance:\<id> | exclusive | `modlist_apply`, `mod_smoke` |

Locks are OS file locks that die with the process, with first-come tickets. Every engine start runs in a memory-capped scope with a VRAM budget. A timing taken without the exclusive lock is marked invalid.

The store is outside the repository, at `$XDG_STATE_HOME/raul-lab/`:

```
runs/<yyyy-mm>/<run_id>/   run.json (schema lab.run/1), events.ndjson, engine.jsonl,
                           crash/, frames/, memory.csv, profile.tracy
index.sqlite               runs, metrics, verdicts
baselines/<machine>/<suite>/<name>.json
builds/<engine>/<sha-or-version>/<profile>-<features>/
private/                   recordings/ goldens/ saves/ streams/   (never returned)
jobs/  locks/
```

Artefact classes: `public` (numbers, verdicts), `local` (frames: returned to local development sessions, never published), `private`. Retention is by count and bytes.

### 14.4 Engine test-control channel

- `nvengine-testctl` compiles only under `cfg(any(debug_assertions, feature = "testctl"))`. Release packaging fails if a `testctl` marker string is in the binary.
- Transport: a Unix domain socket or Windows named pipe at a path the launcher passes, plus a per-run token. No TCP port.
- Protocol: one JSON object per line, `id` echoed, answered on the next frame.
- Commands are a closed enum: `hello` (protocol hash; mismatches refused), `load_save`, `goto {place|marker|cell}`, `run_route`, `step {frames}`, `set_clock {virtual|real}`, `freeze_world`, `input {action}`, `capture_frame`, `dump_state {scope}`, `counters`, `wait_until {condition, timeout}`, `quit`. No `eval`, no free-form field writes.
- Scenario files are data, one TOML file per scenario under `registry/scenarios/<area>/`, and compile to these commands.

### 14.5 Safety

- **Profiles.** `nvdev-mcp --profile build|porter|analysis`. Tools outside a profile are not registered. `build` and `porter` get everything except `parity_record` and `baseline_set`, which are owner-confirmed. `analysis` reads numbers, logs and parity scores only. This is cooperative; the real boundary is file permissions on `private/` and agent deny rules.
- **No analysis tooling.** No tool takes addresses, offsets or disassembly, or reads the executable beyond Raul's hash and ownership check. Nothing from the analysis workspace enters through the lab.
- **No game files or recordings in output.** Output is built only from `public` and `local` artefacts. A canary test plants marker bytes in a fake asset, recording and save and asserts they never appear in any tool result.
- **Parity discipline.** No tool edits goldens, tolerances, comparators or baselines. Holdout scenarios live where agents cannot read.
- **Path sandbox.** Inputs are ids and handles, never paths. Canonicalise; refuse symlinks and `..`.
- **No shell passthrough.** Fixed argv, enumerated ids, regex-validated test filters, an allow-list of environment keys.
- **Limits.** Wall-clock cap per kind, memory and VRAM caps, slot count, store quota, text output under 10,000 tokens, images downscaled and capped per call.
- **Redaction** at the log writer: home, user names, game folder, tokens (model: `nvmod-runlog`'s `redact.rs` and its canary test).

### 14.6 Lab phases

| Phase | Scope | Done when |
| --- | --- | --- |
| L0 | `nvdev-lab`, `lab`, `nvdev-mcp` (stdio); store, supervisor, locks; `test_run`, `job_*`, `queue_status`, `logs_*` | Two sessions start jobs and the second queues. Killing the MCP server loses no job. CI runs the same `lab test` command. The contract test passes. |
| L1 | `corpus_gate`, `history_query`, `progress_snapshot`, nightly on the laptop | A gate with data absent fails. A nightly appends to `index.sqlite`. A planted parser bug names the format and delta. |
| L2 | `nvengine-testctl`, scenario format, `smoke_run`, `frame_capture`, `soak_run`, `crash_get` | A route scenario returns verdicts and two frames. The same build twice gives near-zero frame difference. A forced hang yields stacks and a crash group. The release build contains no `testctl`. |
| L3 | `build_get`, `bench_*`, `ab_compare`, `profile_capture`, nv-rs driver | The same build twice reports no change. A planted 10% slowdown is flagged. One report compares the engine with an nv-rs release on the route suite. |
| L4 | `modlist_apply`, `mod_smoke`, `save_*` | A list installs into a side Instance and the owner's Instance is byte-identical afterwards. |
| L5 | `nvdev-harness`, `parity_record/replay/diff/next` | One scenario recorded on Windows, replayed, diffed. Holdout details are redacted. The canary test passes. |
| L6 | Loopback HTTP, tasks mapping, prompts, session tools | Requests without a token or with a foreign Origin are refused. |

## 15. Progress tracking and GitHub Pages

Progress is counted by **tally**, the owner's own tool (GPL-3.0-only, Rust). It is the crate `crates/tally`, and every command runs as `cargo xtask tally <command>`; tally is no program of its own here (ADR 0056). The fork's own progress generator is retired. Alternatives evaluated and rejected: mantra (last release January 2025), OpenFastTrace with cargo-ovft, and trace-doc; none has typed ids, the three-OS rule or the ratchet.

How it is counted:

- **Catalogue.** One folder per product, `catalogue/<product>/`, with one TOML file per group, `<area>/<group>.toml`. A file lists items with a status (`missing`, `partial`, `implemented`, `n/a`, `deferred`), references and evidence. One file per group is the registry-per-file remedy: parallel work rarely edits the same file. Ids are never reused; a removed item stays with `retired`.
- **Reference lists.** `ref/*.tsv`, pinned by SHA-256 in `sources.toml`. Copyright rule 6 applies: public sources only.
- **Typed ids.** The testkit of a family generates its ids module (decision 49). Tests call `covers(&[ids::area::group::ITEM])`. A wrong or removed id does not compile.
- **Results.** `tally ingest` reads nextest JUnit per OS. An item is *covered* only when a tagged test passed on Linux, Windows and macOS. Skipped, ignored and retried tests never count. Items that need game data are `gated`.
- **Checks.** `tally check --base <rev>` blocks removed ids; `--ratchet <report.json>` blocks falling counts.
- **Source.** An item names the project its code came from with `ported_from`, an id from `ports/sources.toml` (decision 49).

What a reader sees ([ADR 0057](adr/0057-progress-tracks-capabilities-and-stages.md); the words are in [GLOSSARY.md](../GLOSSARY.md#progress)):

- **Four levels**: Track, Capability, Feature set, Feature. The tracks are Raul, Engine and Foundations. Raul's capabilities are jobs of a player, so the features of loot, lodwright, ttwright, nvmod and nvdiag show under those jobs. A table maps catalogue ids to capabilities; no id is renamed for it.
- **Four stages**, from tally's states:

| Stage | tally state |
| --- | --- |
| Not built | `missing` and `deferred`, the last marked "later"; also when the goal is reached in another way or the feature works only in the old program `raul-legacy` (both with a footnote count) |
| Built | `implemented` or `partial` |
| Tested | tagged, or passing on some systems |
| Proven on Linux, Windows and macOS | covered |

- **The total** is every feature that is needed. `n/a` and retired items leave it. "n of m" counts what is Built or further. A feature that can only be tested with the game stays in the stage it reached, Built or Tested, with a footnote, until a result from the lab lifts it.
- **One picture answers one question**, has at most two dimensions and shows no ids:

| Page | One bar per |
| --- | --- |
| README | Track |
| Track | Capability |
| Capability | Feature set, then a table of the features, those not built first |

- **History** is a JSON series of counts per stage, kept with the site and extended on each deploy. The trend picture is drawn from it and is on the site only.
- **Later, on pages of their own:** progress per source project, commits behind each source, and the lab's numbers (parity scores, corpus gates, mod lists).

**Nothing is committed.** `pages.yml` draws the pictures and pages on `main` and deploys them; no bot pushes and no pull request edits a progress picture. The site is one build of the front end package, GitHub Pages first (ADR 0058), and the README embeds the bars of the tracks by address.

What exists: the catalogues, the typed ids, the checks, the counts per track, capability and stage in tally, the pictures, the history and the static pages (`cargo xtask tally site`), their deployment to GitHub Pages, and the mark for features that only the old program `raul-legacy` has (`reach`). The Engine has no bar in the README yet.

## 16. Ticketing, claims and communication

### 16.1 What the history of the source projects shows

Counted on first-parent commits since 2026-09-01 (one unit is one merged pull request or direct push).

| Finding | Number |
| --- | --- |
| NVForever: pull requests that merged main back in at least once | 1,618 of 3,739 (43%) |
| NVForever: pull requests touching `tools/smoke/scenarios.toml` (45,820 lines) | 1,389 (37.1%), with 21,869 concurrent-branch pairs; the project wrote a custom merge driver for it |
| NVForever: pull requests touching at least one shared file (status docs, scenarios, lockfile, a `main.rs`, `lang/`) | 53% |
| NVForever: god files | `game.rs` 11,705 lines in 466 pull requests; `combat.rs` 11,103 lines in 242 |
| nv-rs: pull requests editing `README.md` for progress numbers | 250 of 1,160 (21.6%) |
| Owner's repos: units touching a lock file | 18% to 44% (nvmod-rs `Cargo.lock` 43.5%; toolbox GUI lock 20.2%) |
| Owner's repos: lock edits by different authors within 6 hours (human, Renovate, bots) | nvmod-rs 42 times, toolbox GUI lock 32 |
| Owner's repos: release commits | 10% to 15% of main |
| Owner's fork: `[skip ci]` bot commits of progress files to main | 62 |
| NVForever `docs/spec-notes/` (406 files, one per topic) | Touched by 53.7% of pull requests with low contention |

Root causes: central registries, wiring files, god files, status pages edited by every pull request, decision queues kept as one file, single changelogs, several lock files with three bots, generated files in git, and long-lived branches. The remedies are the file rules in section 9, the the lock policy in 8.4 and the merge rules in section 11. Translations and settings follow the same idea: one file per area per locale; settings declared next to the feature with the reference generated. Cross-crate changes go through contract crates by expand, migrate, contract, in separate pull requests.

### 16.2 Tickets

GitHub Issues with one Project. Issue types and fields are generally available for personal accounts since 2026-11-11; sub-issues and dependencies are available. Linear or Plane would be a second source of truth that outside contributors cannot see. Files in the repository are good for generated work lists and bad for live state.

| Element | Definition |
| --- | --- |
| Issue types | Epic, Feature, Task (the claimable work package), Bug, Decision, Import (work from another project, with provenance), Coordination (one pinned per area) |
| Hierarchy | Epic → Feature → Task as sub-issues; `blocked by` for ordering |
| Fields | Priority, Effort; Area; Lane (`agent`, `human-only`, `needs-owner`); Claimed by; Claim expires |
| Labels | `area:*` (generated), `cross-cutting`, `deps`, `needs-owner`, `all-os`, `good-first-task`. Kind comes from the type. |
| Task form | Goal; Area; Paths (globs, machine-read); Done when (commands that must pass); Blocked by; Sources and provenance; Out of scope |
| Sizing | One crate or module folder, about 400 changed lines, under one day. Larger work is split before anyone claims. |
| Project views | Board by Status, Table by Area, "Stale claims", "Needs owner", weekly iteration |

### 16.3 Claim protocol

1. Pick a Task with Lane `agent`, no open blockers and no live claim.
2. Comment `/claim branch=<type>/<issue>-<slug> agent=<id>`. A workflow, serialised with `concurrency: claim-<issue>`, checks: no live claim; the claimant holds no other open claim (agents 1, humans 3); blockers closed. It sets Claimed by and Claim expires (24 hours for agents, 7 days for humans) and replies. Work starts only after the reply.
3. Open a draft pull request with `Fixes #n` within 2 hours. Each push extends the expiry by 24 hours.
4. A scheduled workflow releases expired claims, comments, and closes abandoned draft pull requests after a further 48 hours.
5. `/release` hands a claim back with a state note. `/handoff` does the same at session end.

GitHub Apps generally cannot be assignees, so the claim lives in the fields and the bot comment. GitHub's agent automation controls are a preview and not a security boundary.

CI job `claim-scope` is the server-side copy of the local hooks: the pull request links one Task, the author holds its claim, and the changed paths are inside the Task's paths. The rule is the same for people and agents (decision 37). Exempt are the dependency and release bots, and a pull request with the label `no-task` that changes at most 25 lines in one area and adds no file. The decision is in `cargo xtask claim-scope`; the workflow only reads the claim from the Task issue and passes it in.

### 16.4 Communication

| Channel | Use |
| --- | --- |
| Task issue | Scope, claim, blockers, hand-off notes |
| Pull request | What changed; evidence of checks |
| Coordination issue per area | Interface changes, planned refactors, "do not touch X until #n" |
| Decision issue, then ADR file | Choices needing the owner. The merged ADR `docs/adr/<issue>-slug.md` is the record. |
| Daily digest (one Discussion, one new comment per day, written by a workflow) | Merged by area, new and expired claims, blocked items, decisions waiting, red main |
| session-link registry and heavy-job lock | Same-machine sessions only; not durable; a message there never counts as the owner's approval |

Noise rules: agents never @-mention people; they set `needs-owner`. No acknowledgement comments. Bots edit their one status comment instead of adding new ones.

Target after two weeks of use: fewer than 5% of pull requests touch a file outside their area, no "merge main into" commits, median branch life under 24 hours.

## 17. Agent setup for all agents

### 17.1 One source, generated projections

`.agents/` is the single source for every agent tool. `AGENTS.md` is the canonical instruction file. `CLAUDE.md` contains only an import of `AGENTS.md` (`@AGENTS.md`). Nothing is written twice.

```
.agents/
  skills/<name>/SKILL.md     Agent Skills standard; one folder per skill
  agents/<name>.md           specialist subagents
  hooks/                     tool-agnostic scripts
  profiles/                  build.toml, raul.toml, porter.toml: allowed paths, tools, MCP servers
  mcp.toml                   every MCP server, once
  plugin/                    the same skills packaged as a plugin
AGENTS.md                    rules, commands, where things are
CLAUDE.md                    @AGENTS.md
```

`cargo xtask agents sync` writes the per-tool projections from that source: `.claude/skills`, `.claude/agents`, `.claude/settings.json` (hook wiring, deny rules), `.mcp.json`, `.codex/`, `.gemini/settings.json`, and others as tools are added. `cargo xtask agents sync --check` runs in CI. Projections are committed for the profile `build` (decision 71) and are written again by `cargo xtask dev setup` and by `cargo xtask agent new`; the check fails when a committed projection is stale. A tool that reads `.agents/skills/` and `AGENTS.md` natively needs no projection. The exact file format per tool is verified when its projection is written.

### 17.2 Hooks and enforcement

Hook logic is tool-agnostic: each script in `.agents/hooks/` reads one JSON event (tool, path or command) on stdin and exits non-zero to refuse. The projections wire the scripts to each tool's hook mechanism where one exists. Hooks in an agent tool are client-side and can be absent, so **real enforcement is in git hooks and CI**.

| Script | Refuses | Server-side twin |
| --- | --- | --- |
| guard-read | Reading upstream files the scan marked excluded; tier C paths; the analysis repository | Upstream scan and clone check in `guard` |
| guard-write | Writing game file types; edits inside the upstream cache; a path outside the claim's globs in `.claim.json`; bot-only paths | `game-data-guard`, `claim-scope`, path filter |
| guard-git | `git commit`, `git push` or `gh pr create` without a live claim or on a wrong branch name; `git merge main` | `claim-scope`, linear history |
| `pre-commit` (git hook) | Game data, missing ledger entry for a ported file, missing SPDX header, missing sign-off | guard |
| stop-handoff | Ending a session that holds a claim with unpushed work and no hand-off note | Claim expiry |

**Attribution (decision 24).** Anyone may use agents. Attribution trailers are allowed and optional. No hook, git hook or CI job requires, adds or strips them. The old repositories' "Agent Attribution Guard" style checks are not seeded.

### 17.3 Profiles

| Profile | Where | Can read | Cannot | MCP servers |
| --- | --- | --- | --- | --- |
| build | .agents/profiles/ | The monorepo, `specs/` | Tier C sources, the analysis repository, Zword, the upstream cache | GitHub, lab (build) |
| raul | .agents/profiles/ | The monorepo | Edit `engine/` and `crates/nvsim-*` | GitHub, lab (build) |
| porter | .agents/profiles/ | The monorepo; *clear* and *review* upstream files | *Excluded* files; tier C | GitHub, lab (porter) |
| analysis | Private `raul-analysis` repository; used only while an approved analysis request is open (rule 7) | What the approved request names, the game executable on the owner's disk | Push to the public repository; write code | Zword, GitHub (read-only), lab (analysis) |

The two sides are configuration, not good intentions. They never share a session.

### 17.4 Skills and subagents

- `copyright-rules`: section 4; loaded by every other skill.
- `claim`, `sync`, `handoff` (everyone): the claim protocol; fetch, rebase, lock recipe, affected checks; state note and release.
- `triage-upstream` (scout): reading fetch and scan output, kinds of work, the Import form.
- `port-from-upstream` (porter): scan first, decide the kind, ledger entry, notices, port report.
- `write-spec`, `observe-behaviour`, `record-behaviour` (builder, observer): tagged spec notes with no code and no game text; the observation loop; captures to the private folder.
- `request-analysis` (anyone): the written request for rung 5, when rungs 1 to 3 cannot answer.
- `implement-system` (builder): spec, then crate, tests, mutation twin and catalogue tags.
- `parity-loop` (observer), `compat-bisect` (compat tester), `provenance-check` (reviewer), `release` (steward).
- `audit-provenance`, `audit-imports`, `audit-parity`, `audit-compat`, `audit-platforms`, `fix-issue`: per-domain audits after ByroRedux's model.

Each skill calls `cargo xtask`, `raul` or `lab` commands, not ad-hoc scripts, and names its done-when checks.

Subagents: `renderer-specialist`, `formats-specialist`, `scripting-specialist`, `coop-specialist`, `raul-specialist`, and `provenance-auditor`, which reviews every pull request against the copyright rules.

**Plugin.** The skills are also packaged as a plugin with `.claude-plugin/marketplace.json`, so sessions in other repositories, including the analysis repository, can install them with `/plugin marketplace add JorisJonkers-dev/rauls-toolbox`.

**Installed from elsewhere, for local sessions.** Kim2091's forge (plan, approve, implement), rigor (evidence over guesses) and session-link, all MIT. From the owner's kit: the Pocock pipeline (grill, spec, tickets, implement) before a builder starts on open design questions; PAL clink and LiteLLM for a reviewer from another lab and cheap models for cheap roles.

### 17.5 Roles

Principles: scripts for the mechanical, agents for the judgment. One unit of work, one pull request, one gate. Claims before work. A different lab reviews. Mutation twins, hidden holdouts and recordings of the original game decide when work is done; an agent's own claim does not.

| Role | Profile | Runs on | Does | Starting model |
| --- | --- | --- | --- | --- |
| Scout | build | GitHub, daily | Fetch, scan, upstream digest, Import issues | Cheap model |
| Porter | porter | GitHub, after the scout | Decides per piece; ports with tests, ledger entry and port report | Claude Sonnet |
| Analyst | analysis | Owner's machine, only for an approved analysis request | Plain-language answers to the request's one question | Claude Opus |
| Builder | build | GitHub or a local session | Implements a spec or a port with tests and a mutation twin, after plan approval | Claude Opus |
| Observer | build | Owner's machine, nightly | Runs observation requests; records, replays, diffs; files differences as issues | Claude Sonnet |
| Compat tester | build | Owner's machine, nightly | Mod-compatibility gates; bisects failures | Cheap model |
| Reviewer | build | GitHub, every pull request | Reviews with another lab's model; runs `provenance-auditor` | Another lab's model |
| Steward | build | GitHub, weekly | Ledger health, stale claims, release notes | Claude Sonnet |

Anything that needs the game or a GPU runs on the owner's laptop, started by a local scheduler at night or interactively. Everything else runs on GitHub through GitHub Agentic Workflows with limited outputs; the Claude Code GitHub Action is the simpler option for `@claude` on issues. The home server can run a self-hosted runner for static gates, the cache, and the relay and lobby services. Add a role only when a manual step has repeated often enough to be worth a skill.

## 18. Mod compatibility

Old mods reach the game in six ways. Each needs its own answer. The goal is that no mod list has to change.

| Kind of mod | Examples | How it keeps working |
| --- | --- | --- |
| Plugins and assets | ESM/ESP, BSA, loose meshes and textures, TTW | The engine reads them through `nvdata`. loot-rs sorts, nvmod installs, ttwright builds TTW. |
| Script-extender functions | Scripts calling xNVSE, JIP LN, JohnnyGuitar, ShowOff, kNVSE | Built into the engine from the documented interfaces |
| UI mods | UIO, MCM, menu XML | Menu XML read natively; UIO and MCM behaviour built in |
| Executable patches | 4GB patch, engine fixes, heap replacers | Not needed in a 64-bit engine; their fixes become built-in options |
| Other NVSE plugin DLLs | The long tail of 32-bit plugins | Not loaded by the engine. Popular ones are reimplemented natively (rule 9 applies). Otherwise Raul runs that profile on the original game. |
| Graphics injectors | ENB, ReShade, New Vegas Reloaded, New Vegas RTX | Cannot hook an engine that is not D3D9. Engine options and the Remix backend replace them, or the profile runs on the original game. |

Limits to keep visible: the original game runs on Windows only, so the fallback for DLL plugins and injectors does not exist for macOS and Linux players. That is a gap against decision 5. Decision 54 answers it: documented extender functions are implemented natively, and no DLL is loaded.

For scale, the owner's nv-rs fork reports these counts in its `fork-progress.json`: xNVSE 654 of 654 functions built (624 tested); JIP LN 1,118 of 1,118 (1,065 tested); JohnnyGuitar 375 of 412; ShowOff 35 of 215; kNVSE 58 of 59 (3 tested); MCM 9 of 9 built, 0 tested; Stewie's Tweaks 0 of 8. The engine starts from zero on each, and its lists come from public documentation.

A compatibility corpus turns "all old mods" into a number:

1. **Lists.** Viva New Vegas and other Wabbajack lists, Tale of Two Wastelands, the owner's TTW profile, and the most-endorsed Nexus mods.
2. **Static gate, per mod** (`raul compat static`): every plugin loads, records resolve the way xEdit resolves overrides, every script compiles, no extender function is missing. This runs without playing.
3. **Play gate, nightly** (`raul compat play`): load a save with the list active and walk a set route, checking for errors and parity.
4. **Report.** One page per mod: what works, what fell back to the original game, what fails. Raul shows the same verdict when someone installs that mod.

## 19. Research method: the source ladder and the observation loop

The full method is `docs/research-method.md`. It was rewritten on 2026-12-13 (decision 43, ADR 0027): the earlier text of this section put static analysis beside observation; it is now the last resort.

**The source ladder.** Knowledge of how the game behaves enters from the highest rung that can give it.

| Rung | Source | Who | Tag it gives |
| --- | --- | --- | --- |
| 1 | Public documentation: the GECK wiki, published format documentation, the extenders' published interface documentation, official manuals | Build side | `[documented]` |
| 2 | The player's own data files, read as data: which records and fields exist, sizes, counts, value ranges | Build side | `[observed]` |
| 3 | The running original game, from the outside: console and script probes, the capture harness, save comparison, timing | Build side | `[observed]` |
| 4 | Upstream code the scan marked clear, read as a lead | Porter | `[hypothesis]` until a higher rung confirms it |
| 5 | Static analysis, in the private workspace, for one approved question | Analysis side | `[analysed]` |

Rung 5 is off by default. The private `raul-analysis` repository holds no decompiler until the owner approves the first analysis request. A request names one question, shows what rungs 1 to 3 gave, and names the executable (rule 8). Every request is a file under `specs/analysis-requests/`, approved or refused. A claim tagged `[analysed]` is replaced by an `[observed]` claim as soon as a probe can confirm it; the aim is a count of zero.

The build side sees `specs/`, public documentation, lab numbers, clear upstream code and the running original game as a black box, and writes code and tests. It never sees a decompiler, a disassembler, a debugger on the game, translated code, tier C sources, or leaked source and symbols. The analysis side, while a request is open, sees what the request names and writes only the plain-language answer.

**Observation loop.**

1. **Ask.** One hypothesis, written as an observation request under `specs/observations/`: what goes in, what is expected to come out, and what result would prove it wrong.
2. **Probe.** A scenario file under `registry/scenarios/` drives the original game through its console, its scripts and the extender's public plugin interface.
3. **Capture.** `nvdev-harness` records typed values only: numbers, flags, ids, orderings, state changes, timings. Never text, script source, code or asset bytes. The capture stays in the private store.
4. **Compare.** The result is compared with the hypothesis. For parity work, the same scenario runs in the engine or headless on `nvsim`, and typed comparators compare state step by step.
5. **Write.** The spec gets an `[observed]` claim that names the request, the method and the versions, so that a second person can repeat it.
6. **Fix and count.** A build-side agent gets the difference, never decompiled code. Some scenarios stay hidden holdouts. A system that passes its scenarios shows as tested on the progress site.

nv-rs releases serve as a second oracle, as programs that are run, never as code that is read. Where nv-rs and the original game disagree, that is a bug to report upstream.

## 20. Bootstrap phases

Work in this order. Each numbered step is one pull request against `rauls-toolbox`. Never skip a done-when check. The copyright rules apply from the first commit. Until phase 3 exists, steps are tracked as plain issues; from phase 3 on, every step is a claimed Task.

### Phase 0: repository, rules and guards

1. Create the empty public repository `rauls-toolbox` (GPL-3.0-only) under `JorisJonkers-dev`. Add `LICENSE`, `README.md` (unaffiliated notice), `LEGAL.md` and `CONTRIBUTING.md` with the rules of section 4 word for word, `AGENTS.md` (rules, then commands) and `CLAUDE.md` containing only `@AGENTS.md`.
2. Add the `game-data-guard` pre-commit hook and CI job, and the DCO check. Add no attribution check.
3. Record the decisions of section 3 and the three rows of section 8.9 as ADR files. List every row of section 21 for the owner and ask about each one that blocks the next phase.
4. Deferred (decision 30). When the owner says so: add a README notice to `rauls-trusty-toolbox` saying it is retired and pointing to rauls-toolbox, close or move its open issues and pull requests, disable its scheduled workflows and bots, and accept no new work there.

**Done when:** a test commit containing a `.esm` file and a 50 MB file is refused locally and in CI; a commit with a PNG is refused, and the same PNG passes once its path is on the image allow-list; a commit with an agent trailer and one without both pass; open decisions are answered or recorded as open.

### Phase 1: workspaces and skeleton

1. Root workspace: `Cargo.toml` (resolver 3, edition 2024, glob members, `[workspace.lints]`, sorted `[workspace.dependencies]`, profiles `dev`, `debugging`, `ci`), `rust-toolchain.toml`, `.cargo/config.toml`, `mise.toml`. Engine workspace: `engine/Cargo.toml`. Top-level folders from section 9, each with a README saying what belongs there.
2. `areas.toml` and `xtask` with `deps` (family rules and the Bevy test), `lint` (naming, SPDX, file size, banned central files, areas), `sync-workspace --check`, and the generated `CODEOWNERS`.
3. First crates only, each with a README and one passing unit test: `nvbase-paths`, `nvbase-process`, `nvbase-jobs`, `nvbase-schema`, `nvdata-esm`, `nvdata-testkit`, `nvplay-contract`, `nvplay-ownership`, `raul`, `raul-cli`, `nvengine`, `nvengine-app`. Other names in 8.3 stay reserved until a caller exists.
4. `nvdata-testkit` with one generator (a minimal ESM file) and a test that reads it with `nvdata-esm`.
5. `deny.toml` for both workspaces with the licence allow-list per tier; cargo-hakari's `workspace-hack`.

**Done when:** `cargo xtask deps` fails on a deliberately wrong dependency and on a root crate that resolves `bevy`, and passes without them; every crate's tests pass offline with no game files on all three platforms; a sample pull request that adds a crate changes no existing file.

### Phase 2: CI, merge queue, caches, tally and Pages

1. `pr.yml` with `plan` (`cargo xtask affected` across both workspaces, with its rules file), `guard`, `fmt`, `clippy` and `test`.
2. sccache, rust-cache, nextest archive and partitions, `[profile.ci]`, concurrency groups.
3. `merge-queue.yml` and `nightly.yml`. Turn on the ruleset: merge queue, squash only, linear history, required checks. If the merge queue is not available for this account, stop and ask.
4. Lock-diff rule, `deps` label, Renovate (weekly, grouped, with a cooldown), release-please in manifest mode.
5. Move tally into `crates/tally` with its ledger entry. Create `catalogue/<product>/` for the products that have crates, with reference lists from public sources only. Tag the existing tests with `covers`. Add `tally check --base` to `pr.yml` and JUnit output (`report-skipped = "all"`) per OS.
6. `pages.yml`: `tally ingest` per OS, `tally report` as md, json and svg, a small static index, deploy to GitHub Pages. Keep the JSON history series. Nothing is committed.
7. Register self-hosted runners with the labels of section 11, restricted to `schedule` and `workflow_dispatch`.

**Done when:** a pull request touching one `crates/raul/` crate runs tests for that crate and its dependents only; a docs-only pull request runs no Rust jobs; a second run of an unchanged pull request is at least twice as fast as the first; a pull request touching `Cargo.lock` without `deps` fails; a test pull request lands through the queue; a pull request that removes a catalogue id fails `tally check`; the Pages site shows one bar group per product and `git log --author='\[bot\]' main` shows only queue squashes of bot pull requests.

### Phase 3: tickets, claims and communication

1. Issue types, fields, the Task and Import forms, labels generated from `areas.toml`, and the Project with its views.
2. `claims.yml`: the `/claim`, `/release` and `/handoff` commands, the expiry sweep, and the `claim-scope` job in `pr.yml`.
3. `digest.yml` and one pinned Coordination issue per area.

**Done when:** two test agents claim the same Task at once and exactly one gets the acknowledgement; a claim with no push expires and is released (tested with a short expiry); a pull request touching two areas without `cross-cutting` fails `claim-scope`; `gh issue create` with the Task form works for an agent token; the digest posts once.

### Phase 4: agent setup

1. `.agents/` with `copyright-rules`, `claim`, `sync`, `handoff` first, then the other skills, the subagents and the hook scripts of section 17.
2. `.agents/profiles/`, `.agents/mcp.toml`, and `cargo xtask agents sync` with `--check` in CI. Projections for Claude Code, Codex and Gemini CLI first.
3. Git hooks installed by `cargo xtask dev setup`, which also installs the toolchain, cargo tools and projections in one go.
4. The plugin and marketplace file. GitHub Agentic Workflows for scout, reviewer and steward.

**Done when:** from a fresh clone, `cargo xtask dev setup` gives Claude Code and at least one other agent CLI the same skills and MCP servers; a build-profile session asked to write a `.nif` file or to edit outside its claimed paths is refused by a hook, and the same change pushed without hooks fails CI; the reviewer comments on a test pull request; no check fails on a commit with or without an attribution trailer.

### Phase 5: local parallel development

1. Steps 0 to 4 of the rollout in 12.6: bake-off, baseline, local shared cache, `cargo xtask agent`, load control.
2. Steps 5 and 6 (remote cache, CI decision) once the runner machines and bucket are decided.

**Done when:** the done-when column of 12.6 holds for each step taken.

### Phase 6: provenance and the porter

1. `ports/sources.toml` with every source of section 5: URL, tier, licence, and for nv-rs, the fork and fnv-coop the excluded crates and marker strings.
2. `cargo xtask upstream fetch | scan | diff` with the cache outside the repository. The scanner has unit tests on synthetic files with and without markers.
3. `ports/ledger/`, `cargo xtask ledger check | add | status`, and the hard limits of section 13 in `guard`.
4. The porter profile and `port-from-upstream` skill; `imports.yml` and the porter workflow.
5. Two first ports to prove the loop: one *clear* piece of nv-rs (for example Steam library detection from its launcher) and one NVForever format crate, each with a port report.

**Done when:** the upstream digest lists changes per source; a pull request containing a line with `Translated from` fails CI; a porter session cannot open a file in an excluded nv-rs crate; `cargo xtask ledger status` shows the two ports as direct or adapted.

### Phase 7: seeding Raul

1. List every feature of the old toolbox and its four components, from their READMEs, CLIs, GUI pages, catalogues and tests, into the `raul`, `nvmod`, `loot-rs`, `lodwright` and `ttwright` catalogues. That list is the rebuild's acceptance list; its first form is `docs/acceptance/old-toolbox-features.md`, with five dropped groups that the owner accepted (decision 58). Count the GUI pages while listing. Build the demand list of DLL plugins from the most-used mod lists, with a verdict per plugin (decision 54). Each old repository is frozen at its seed by the freeze gate of decision 58, tally first.
2. Seed nvmod-rs, loot-rs, lodwright-rs, ttwright-rs and the toolbox into the families of section 8, one family per pull request, each file with a ledger entry. Keep their tests and fuzz targets. The old repositories are not frozen (decision 60): after its seed, each stays in `ports/sources.toml` and later commits come in through the porter.
3. Apply the merges: four BSA readers into `nvdata-bsa`, three plugin-header readers into `nvdata-esm`, two PE readers into `nvdata-pe`, two runners into `nvbase-process`, loose-over-archive resolution into `nvdata-vfs`, the load-order split into `nvdata-loadorder` and `nvmod-sort`. Replace loot-rs's reader only behind its libloot oracle.
4. Every player command of 8.5 exists with help text and a stub.
5. Archive the old repositories only after the owner confirms the rebuild covers them.

**Done when:** `cargo nextest run --workspace` passes on Linux, macOS and Windows; every seeded file has a ledger entry; each catalogue item is covered by a tagged test or marked `missing`; only one BSA reader and one plugin-header reader remain.

### Phase 8: game acquisition and ownership

1. `raul game find` for Steam and GOG installs on all three platforms (`nvplay-install`).
2. `raul game get --steam` with steamroom, and with SteamCMD as fallback, tested on a machine where the owner logs in. `raul game get --gog` with lgogdownloader and innoextract. `raul game verify`.
3. `raul account login --steam | --gog`, the ownership record, the offline period, data-folder binding, and the engine's start-up check.

**Done when:** on a clean Mac, `raul game get --steam` followed by `raul game verify` produces a verified data folder without Wine, Proton or CrossOver; the engine stub refuses to start with no ownership record, with an expired one, or with a data folder that does not match it, and starts with a valid one; the test implementation of the check cannot be built into a release binary.

### Phase 9: lab and MCP server

1. Lab phase L0, then L1 (section 14.6). Register the server in `.agents/mcp.toml`.

**Done when:** the L0 and L1 checks hold, and the output canary test passes.

### Phase 10: the harness and the first loop

1. `nvdev-harness` as an i686 xNVSE plugin, built on a GitHub-hosted Windows runner. `nvdev-parity` with the recording format. A recording holds numbers, flags, ids, orderings and timings, never text, and names its oracle class.
2. One recording on the first capture machine, the owner's Mac (class B, decision 51). Recordings stay in a private folder on that machine; the private capture store moves to the `raul-analysis` repository when phase 11 creates it. Captures are marked provisional until the cross-check of ADR 0040 has run against a class A machine.
3. One small, self-contained system (for example a damage or barter calculation) written from a spec in an `nvsim` crate, replayed and diffed. A timing claim waits for class A.
4. `cargo xtask specs check` (written; it runs inside `cargo xtask lint`): every claim in `specs/` carries a tag and a source that fits it; an observed claim names a finished observation and an analysed claim a request the owner approved; an observation names its oracle class and whether it is provisional; a timing recorded on class B is refused; a spec holds no code. This step proves it on the first real spec and observation.

**Done when:** one system passes its parity scenarios, including one hidden holdout, and shows as tested on the Pages site. Lab phases L2 to L6 follow as engine code arrives.

### Phase 11: the analysis workspace

This phase comes after the harness (decision 59), because observation carries the research and analysis is the last resort.

1. Create the private `raul-analysis` repository. It holds the fingerprint tool and the private capture store. The analysis profile and Zword's MCP server are added only when the owner approves the first analysis request (rule 7); until then the repository holds no decompiler.
2. The fingerprint tool and the private artifact CI reads for the clone check.
3. The review path from an approved analysis request into the public `specs/`. The templates are already in `specs/_templates/`.

**Done when:** the clone check fails on a pull request that pastes a known fingerprinted snippet and passes on original code.

## 21. Open decisions

On 2026-12-13 every row of this section was closed by a decision in section 3, by a checked fact, or by the owner's answer. The working list is `docs/open-decisions.md`. No row is open.

A new open decision gets a row here and in `docs/open-decisions.md`. A decided row moves to section 3 with a date.

Facts not yet verified, kept visible: OpenCode in a worktree; the projection formats of each agent tool, by running the tool; whether Windows runs with GPU passthrough on the home machines; whether the game and the script extender run on the Mac in a Windows virtual machine or through a compatibility layer; whether kira implements the Doppler effect; the date of the next Bevy release; "only" or "or later" in the licences of DepotDownloader and JIP LN NVSE; everything in `docs/publication-checklist.md` under "right after the first push".

## 22. Sources

Checked on 2026-12-13. The repositories in section 5 were cloned and read directly (restricted crates and files with marker strings were skipped). Pages below were read online unless a research document marked them as unverified.

Game acquisition and platforms:

- <https://developer.valvesoftware.com/wiki/SteamCMD>
- <https://docs.rs/crate/steamroom-cli/latest>
- <https://github.com/SteamRE/DepotDownloader>
- <https://github.com/Sude-/lgogdownloader>
- <https://github.com/dscharrer/innoextract>
- <https://github.com/NVIDIAGameWorks/dxvk-remix>
- <https://bevy.org/learn/quick-start/getting-started/setup/>

Build, CI and caching:

- <https://docs.rs/determinator> · <https://docs.rs/cargo-hakari> · <https://nexte.st/docs/filtersets/reference/> · <https://github.com/nextest-rs/nextest>
- <https://github.com/josh-project/josh>
- <https://github.com/jdx/mr-boxington> · <https://mr-boxington.jdx.dev> (getting-started, configuration, compared, limits, benchmarks, remote-cache, cache-server, faq) · <https://jdx.dev/posts/2026-09-05-introducing-mr-boxington>
- <https://github.com/kunobi-ninja/kache> · <https://docs.rs/crate/kache/0.24.0>
- <https://github.com/mozilla/sccache/blob/main/docs/Configuration.md> · <https://github.com/mozilla/sccache/blob/main/docs/Rust.md> · <https://users.rust-lang.org/t/share-build-cache-with-sccache-across-git-worktrees/143761>
- <https://doc.rust-lang.org/cargo/reference/config.html> · <https://doc.rust-lang.org/cargo/guide/build-performance.html> · <https://blog.rust-lang.org/2026/03/13/call-for-testing-build-dir-layout-v2> · <https://goals.rust-lang.org/2026/cargo-cross-workspace-cache.html> · <https://github.com/rust-lang/cargo/pull/16155>
- <https://users.rust-lang.org/t/announcements-cargo-worktree-fix-build-isolation-in-git-worktrees/139192> · <https://github.com/wild-linker/wild>
- <https://docs.rs/inventory> · <https://docs.rs/linkme>
- <https://github.com/googleapis/release-please/blob/main/docs/manifest-releaser.md> · <https://changie.dev> · <https://towncrier.readthedocs.io>

Agents and MCP:

- <https://code.claude.com/docs/en/worktrees> · <https://code.claude.com/docs/en/mcp.md> · <https://code.claude.com/docs/en/sub-agents.md> · <https://code.claude.com/docs/en/github-actions> · <https://github.com/anthropics/claude-code-action>
- <https://github.github.com/gh-aw/> · <https://github.github.com/gh-aw/engines/claude/>
- <https://codex.danielvaughan.com/2026/09/29/cross-task-coordination-mentions-worktrees-parallel-coding-codex-cli/> (third party)
- <https://docs.rs/crate/rmcp/3.12.0>
- <https://modelcontextprotocol.io/specification/latest/changelog> · <https://modelcontextprotocol.io/seps/2663-tasks-extension> · <https://modelcontextprotocol.io/docs/2026-07-28/tutorials/security/local-server-security.md>
- <https://github.com/sai2fast/zword>
- <https://github.com/Kim2091/forge-marketplace> · <https://github.com/Kim2091/claude-session-link>

Ticketing:

- <https://github.blog/changelog/2026-07-02-issue-fields-are-now-generally-available/> · <https://github.blog/changelog/2026-11-11-issue-types-and-fields-are-available-for-personal-accounts/>
- <https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/adding-sub-issues> · <https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/creating-issue-dependencies>
- <https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-a-merge-queue>
- <https://docs.github.com/en/pull-requests/reference/stacked-pull-requests>
- <https://github.blog/changelog/2026-07-23-agent-automation-controls-in-github-issues-in-public-preview/>

Progress:

- <https://github.com/JorisJonkers-dev/tally> (README, `docs/USAGE.md`, `docs/FORMAT.md`)

Superseded tools, for reference only:

- <https://carvel.dev/vendir/> · <https://github.com/google/copybara>

Method precedent:

- <https://forums.openrct2.org/topic/4777-openrct2-source-code> (reimplementation from the original binary, piece by piece)

Project repositories: every URL in the tables of section 5.
