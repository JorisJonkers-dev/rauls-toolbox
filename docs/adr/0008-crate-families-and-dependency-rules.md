# 0008: Crate families and their dependency rules

- Status: Accepted
- Date: 2026-12-13
- Plan: decisions 18 and 27; sections 8.1 to 8.3

## Context

The sources name their crates by history and ownership (`fork-*`, `engine-*`, generic
`-formats`). The old toolbox let its facade be bypassed: `raul-core` linked nine `nvmod-*`
crates directly. With many agents adding crates in parallel, a name has to say where a crate
sits and what it may depend on.

## Decision

A prefix names exactly one family; the word after it names the concern. Names describe
function. The dependency direction can be read from the name.

| Family | Holds | May depend on |
| --- | --- | --- |
| `nvbase` | Foundation with no game knowledge | No internal crate |
| `nvdata` | The game's file formats and their resolution | `nvbase` |
| `nvplay` | What a launcher and an engine both link | `nvbase`, `nvdata` |
| `nvsim` | Game simulation; never Bevy, never a GPU | `nvbase`, `nvdata` |
| tools (`loot-rs`, `lodwright-*`, `ttwright-*`) | Tools with their own names | `nvbase`, `nvdata` |
| `nvmod` | Mod management | `nvbase`, `nvdata`, `nvplay`, tools |
| `raul` | The app | Every root family above; never the engine |
| `nvengine` | The engine; the only family that may link Bevy | `nvbase`, `nvdata`, `nvplay`, `nvsim` |
| `nvdev` | Development tooling, never shipped | Any root family; the engine only as a program |

`cargo xtask deps` checks these rules on every pull request, and fails when a crate outside
the engine family resolves `bevy`.

Further rules: nothing shipped depends on `raul-*` or `nvdev-*`; layer words are `-core`,
`-api`, `-contract`, `-cli`, `-testkit`, and consumers use only `-api` and `-contract`; no
crate exists without a caller; features are additive, with one testkit crate per family
instead of `test-support` features; `publish = false` everywhere except the code-mod SDK; and
`#![forbid(unsafe_code)]` unless a crate's README says why not.

## Consequences

- The lists in plan section 8.3 reserve names. A crate is created by the pull request that
  brings its first caller or seed.
- Seeded crates are renamed and merged on the way in: four BSA readers become `nvdata-bsa`,
  three plugin-header readers become `nvdata-esm`.
- `nvbase` is near frozen, because a change there rebuilds everything.
- There is no engine API crate until a caller needs one.
- `nv*` reads close to nv-rs and to NVIDIA. Consistency with the existing `nvmod` crates was
  judged worth more.
- One recorded exemption: `raul-gui` may resolve `wgpu` while eframe's `wgpu` backend is used.

## Alternatives considered

- **Prefixes `vegas-`, `nve-`, `harness-`** from earlier drafts. Replaced by the naming review.
- **`devkit-` for tooling.** Not used: `devkit` is taken on crates.io. `nvdev-` replaces it.
- **Create every crate as a stub now.** Rejected: empty crates rot and invite wrong callers.
