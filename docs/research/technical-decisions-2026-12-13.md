# Technical decisions checked on 2026-12-13

Facts gathered to close the technical rows of [open-decisions.md](../open-decisions.md), with
where each fact was read. Version and date facts come from the crates.io API; repository facts
from the public GitHub API and the files named. "Not verified" marks what was not read from a
primary source.

## 1. Engine framework

| Fact | Value | Read from |
| --- | --- | --- |
| Bevy, newest | 0.20.1, 2026-10-28 (0.20.0 on 2026-10-08), MIT OR Apache-2.0, minimum Rust 1.97.1 | crates.io |
| wgpu, newest | 31.0.1, 2026-12-05 | crates.io |
| wgpu required by `bevy_render` 0.20.1 | `^30` | crates.io dependencies |
| Bevy cadence | Cycles of about three months, weekly release candidates before a release | bevy.org, Release Process |
| Headless | `nvengine-app` tests run an `App` with `default-features = false` | This repository |

Not verified: the date of Bevy 0.21; the exact Bevy versions of the seed projects.
Decision: [ADR 0028](../adr/0028-bevy-is-the-engine-framework.md).

## 2. Audio

| Fact | Value | Read from |
| --- | --- | --- |
| kira, newest | 0.12.6, 2026-10-28, MIT OR Apache-2.0 | crates.io |
| kira default features | cpal backend; mp3, ogg, vorbis, flac, wav, pcm through symphonia | crates.io feature table |
| kira capabilities | Listeners, spatial sub-tracks with distance falloff, mixer tracks with effects, effect values driven by listener distance, tweens, clocks, streaming | docs.rs sources of kira 0.12 |
| `bevy_audio` 0.20.1 | Built on rodio `^0.22`; rodio newest is 0.23.0 (2026-10-11) | crates.io dependencies |
| `bevy_kira_audio` | 0.27.1, needs bevy `^0.20` and kira `^0.12.1` | crates.io dependencies |

Not verified: whether kira 0.12 implements the Doppler effect; whether the game uses mp3.
Decision: [ADR 0029](../adr/0029-kira-for-engine-audio.md).

## 3. Hash crates

| Crate | Newest | Published | Passes 7-day cooldown on 2026-12-13 | Licence |
| --- | --- | --- | --- | --- |
| sha2 | 0.11.3 | 2026-11-30 | Yes | MIT OR Apache-2.0 |
| sha1 | 0.11.0 | 2026-03-27 | Yes | MIT OR Apache-2.0 |
| md-5 | 0.11.0 | 2026-03-27 | Yes | MIT OR Apache-2.0 |
| digest | 0.11.3 | 2026-05-03 | Yes | MIT OR Apache-2.0 |
| blake3 | 1.8.9 | 2026-12-01 | Yes | CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception |

Decision: [ADR 0030](../adr/0030-sha-256-for-digests.md).

## 4. Affected crates: own walk or determinator

- determinator 0.13.0 was published on 2026-10-21; the release before it, 0.12.0, on
  2023-06-26. guppy 0.19.1 on 2026-09-24. The project is maintained, with long gaps.
- determinator compares two `cargo metadata` graphs, old and new, of one workspace. It would
  need the metadata of the base commit (a second checkout or a stored file) for each of our
  two workspaces, and it knows nothing of the path dependencies from `engine/` into the root.
- What the own walk loses: a change that only alters a dependency's features or version in a
  lock file is not traced to the crates that use it. The own walk answers that case by
  marking everything when a manifest or lock file changes, which is safe and costs a full
  run only in `deps` pull requests.

**Decision: keep the own reverse-dependency walk.** It is correct by over-approximation, has
no dependency and handles both workspaces in one pass. Reopen when `deps` pull requests are
frequent enough that their full runs cost more than an hour of CI a week.

## 5. Which agent tools read what

Read from each tool's own documentation page on 2026-12-13.

| Tool | Skills folders named by its documentation | Page |
| --- | --- | --- |
| Codex CLI | `.agents/skills` from the working directory up to the repository root; `$HOME/.agents/skills` | developers.openai.com/codex/skills |
| Gemini CLI | `.gemini/skills/` or the alias `.agents/skills/`, which takes precedence | gemini-cli repository, `docs/cli/skills.md` |
| OpenCode | `.opencode/skills/`, and for compatibility `.claude/skills` and `.agents/skills` | opencode.ai/docs/skills |
| GitHub Copilot | `.github/skills`, `.claude/skills` or `.agents/skills` | docs.github.com, About agent skills |
| Claude Code | `.claude/skills/` | code.claude.com/docs, skills |
| Cursor | `.cursor/skills/` | cursor.com/docs/context/skills |

`AGENTS.md`: Codex documents it (walks from the repository root down to the working
directory); Claude Code's memory page says it can read a repository's `AGENTS.md`. For Gemini
CLI (said to need `context.fileName` in its settings), OpenCode, Cursor and Copilot the claim
comes from secondary pages only: **not verified**.

Projection formats: verified by documentation are the skill folder locations above. **Not
verified** by running the tools: `.claude/settings.json` hook wiring, `.mcp.json`,
`.codex/config.toml`, `.gemini/settings.json`.
Decision: [ADR 0032](../adr/0032-projections-only-where-a-tool-needs-one.md).

## 6. Unverified points, now checked

| Point | Finding | Outcome |
| --- | --- | --- |
| rmcp and MCP tasks | rmcp has task types since 1.0 (`model/task.rs`). The task feature of the 2025-11-25 specification is being moved to an extension (SEP-2663) in the draft. rmcp 3.13.0 has no cargo feature named for tasks. The exact 3.x API was not read. | The lab does not use MCP tasks. A long job returns a run id at once and is polled with `runs get`, which works in every client. Reopen when the extension is final and the clients in use support it. |
| `bevy_remote` for test control | JSON-RPC over HTTP on ECS component type paths | Own protocol: [ADR 0031](../adr/0031-own-test-control-channel.md) |
| Codex in a worktree | Codex takes the Git root as project root and walks down to the working directory; the CLI does not create worktrees itself (the second part from a secondary page) | `cargo xtask agent new` creates the worktree; Codex is started inside it. Not run here. |
| OpenCode in a worktree | Nothing found | **Not verified.** Try it at first use; `agent doctor` reports the result. |
| mold for the Bevy dylib link | mold has no Mach-O support any more (Homebrew formula note); it is a Linux linker | Moot on macOS. No dynamic linking and no linker setting in the committed configuration; Bevy's `dynamic_linking` feature stays off, because a shared cache and CI need the same build everywhere. |
| sccache `basedirs` | mbx is the local cache (decision 39) | Moot locally. For CI see below. |
| Cache in CI | Cannot be measured before the repository runs CI | Start with the per-job Rust cache action that the workflow files already use, and nothing else. Measure for one week after publication, then decide on a remote cache. |
| crates.io names | Free: `nvdev`, `nvengine`, `nvbase`, `nvdata`, `nvplay`, `nvmod`, `raul`, `platinum`, `platinum-modsdk`, `nvengine-modsdk`, `lodwright`, `ttwright`. Taken: `nvsim` (0.3.1, unrelated), `tally` (0.4.3, 2018, unrelated) | Every crate has `publish = false` except the mod SDK, so nothing needs reserving but the SDK's name. Reserve `<engine name>-modsdk` on the day the engine name is chosen. |
| steamroom | 0.3.0, published 2026-07-15 (0.1.0 on 2026-04-12); about 4,200 downloads; repository pushed 2026-11-11; MIT OR Apache-2.0 | Still young. The order stays: existing install, then steamroom behind a trait and pinned to an exact version, then SteamCMD. SteamCMD stays until steamroom has passed Raul's download tests on all three platforms. |
| NUMOS through wgpu | wgpu exposes the raw Vulkan device, queue and textures through `as_hal`, and can wrap a raw Vulkan image as a texture; all of it is `unsafe`. NUMOS has a Vulkan 1.3 reference backend. Bevy 0.20 pins wgpu 30. | Possible on Vulkan only: not on Metal, not on DirectX 12. No spike now. Reconsider after `nvengine-render` draws a sky of its own; until then NUMOS is a reference for the sky model, not a dependency. |

## 7. Licences read

| Project | Licence found | Read from |
| --- | --- | --- |
| innoextract | Zlib (the zlib licence text; GitHub shows no SPDX id) | `LICENSE` |
| lgogdownloader | WTFPL | GitHub licence field |
| DepotDownloader | GPL-2.0 (GitHub field; "only" or "or later" not verified in file headers) | GitHub licence field |
| steamroom | MIT OR Apache-2.0 | crates.io |
| xNVSE | None | GitHub licence field |
| JIP LN NVSE | GPL-3.0 (version 3 text; "only" or "or later" not verified) | `LICENSE` |
| JohnnyGuitar NVSE | LGPL-2.1 | `LICENSE` |
| ShowOff NVSE | None | GitHub licence field |
| kNVSE | None | GitHub licence field |
| dxvk-remix | Zlib | GitHub licence field |
| Remix API header `public/include/remix/remix_c.h` | MIT (the MIT permission text, copyright NVIDIA) | The header's own comment, branch `main` |
| NUMOS | Apache-2.0, with a `NOTICE` file that must travel with it | `README.md`, GitHub licence field |

Consequences:

- DepotDownloader is GPL-2.0. It is only ever run as a separate program, never linked.
- An extender's licence does not change its tier. The extenders stay reference only (tier C):
  their documented interfaces are implemented, their code is not read by the build side.
- The header of the Remix API is MIT while its repository is Zlib. The ledger entry for the
  header records MIT.

## 8. tally

Read from loot-rs, which uses tally: `build.rs` includes `catalogue/tally_ids_gen.rs` and
calls `tally_ids_gen::build("catalogue")`, which writes `$OUT_DIR/tally_ids.rs`. Groups carry
`origin` (`original` or `ours`) and `reference`. tally's own repository was not on this
machine. Decision: [ADR 0033](../adr/0033-tally-ids-from-the-family-testkit.md).

## 9. Two workspaces, and the measurement old ADR-0004 asked for

| Measure | Value | How |
| --- | --- | --- |
| Root lock | 164 packages | `Cargo.lock`, working tree of 2026-12-13 with the dev lab crates |
| Engine lock | 152 packages | `engine/Cargo.lock` |
| Cold build of `raul` (CLI only) | 14 s | Plain Cargo, empty target folder, one run, machine under load (load average 17) |
| Packages in `raul`'s normal dependency tree | 49 | `cargo tree -p raul -e normal` |

- The root workspace resolves no `bevy` and no `wgpu` (`cargo xtask deps`), so the split does
  what it is for.
- Cargo's usual advice is one workspace and one lock. The two-workspace layout is a deliberate
  exception, kept honest by `sync-workspace --check` and by one lock policy.
- Not measurable yet: the same numbers with the GUI crates, because `raul-gui` does not exist.

**Decision: ADR 0007 and ADR 0010 stand.** Trigger for the remaining half of the measurement:
the pull request that adds `raul-gui` records the root lock size and the cold build time of
`raul` before and after. If the CLI-only cold build more than doubles, the GUI moves behind a
feature or into its own workspace.

## 10. Engine name: candidates for the owner

The working name `platinum` is free on crates.io, but PlatinumGames is a well-known game
studio, so the name invites confusion in exactly this field. Trademark registers were not
searched for any name below.

| Candidate | Meaning | crates.io | GitHub repositories with the name |
| --- | --- | --- | --- |
| `creosote` | The commonest shrub of the Mojave desert | Free | 24; the largest is a Python dependency tool (384 stars) |
| `caliche` | The hard desert soil layer | Free | 96; none above 2 stars |
| `chuckwalla` | A Mojave lizard | Free | 12; none above 1 star |
| `ocotillo` | A desert plant | Free | 23; the largest is a speech project (254 stars) |
