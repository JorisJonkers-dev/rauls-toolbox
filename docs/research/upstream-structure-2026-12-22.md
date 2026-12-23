# Upstream structure: lessons for an extensible engine

Date: 2026-12-22. Status: research note for Task #114 of epic #113. It feeds
[design/engine-extension.md](../design/engine-extension.md).

## Method

The owner ran a structural outline over the upstream cache (decision D5 in
[design/README.md](../design/README.md#decisions)). For each source, `cargo xtask upstream fetch`
updated the clone and `cargo xtask upstream scan <id> --list clear` and `--list review` named the
files that may be read. The outline parsed only those `.rs` files, as data: it compiled nothing
and ran no build script. It kept the crate graph, the names of types and traits, the types of
fields and parameters, derive names and trait implementations. It kept no function body, no
comment and no literal. A file that holds a marker string of `ports/sources.toml` was skipped
unread and only counted: 2 in nvforever and 2 in fnv-rewritten. Files of mixed sources that the
scan excludes were never listed.

The generated diagrams stay private, outside the repository (D7). Nothing below is copied code:
each point is a lesson about structure, with its source. Tier B sources were read for
learning only; nothing of theirs may be ported without a reviewer's note
([LEGAL.md](../../LEGAL.md#the-copyright-rules), rule 4). These are facts about other projects'
code, not about the game, so they carry no game-behaviour tag.

## Sources

| Source | Tier | Commit | Crates outlined | Notes |
| --- | --- | --- | ---: | --- |
| nvforever | A | `73f31c7ddb42` | 49 | Bevy engine, code-mod host (WASM + Luau), co-op |
| mojave-native | A | `cbce608dbf0b` | 28 | Same crate layout as nvforever, smaller |
| nvre | A | `f77966517d91` | 16 | Editor |
| openfnv | mixed | `0f2757b333e1` | 6 | Format crates and xtask only |
| byroredux | B | `8a2f43e81e69` | 40 | Own ECS and Vulkan renderer; mod SDK and sandbox |
| fnv-rewritten | B | `d9a4adb25234` | 21 | |
| reroaded | B | `ce880c966d03` | 3 | Small |
| cairn | B | `f75eb0f2e7d8` | 5 | Small |
| nv-rs | mixed | `f03e427e4123` | 35 | Original crates only; translated crates excluded by the scan |
| nv-rs fork | mixed | `ee905b79157d` | 81 | Original crates only; translated crates excluded by the scan |
| fnv-coop | mixed | `c421f934dfd9` | 55 | Original crates only; translated crates excluded by the scan |

## L1. The headless/Bevy split erodes unless it is enforced

nvforever and mojave-native keep game rules in headless `fnv-*` crates, but their two Bevy crates
grew to about 1,200 files with roughly 640 component types, 1,340 resource types and 400 plugin
implementations, and the headless hub `fnv-game` to 400 files that every scripting and code-mod
path depends on. **For us (D1):** the rule "nvsim owns observable state" needs a check, not only
a sentence: one sync seam per `nvsim` crate, and an `xtask` rule on what an engine crate may hold.

## L2. Host traits grow into god-traits

nvforever's script VM host has about 30 methods mixing variables, text formatting, plugin
queries, UI and debugging, all with `String` errors; byroredux's script host has 8. **For us:**
replace `Host::extension` with small capability traits per domain, typed errors, before a
second `nvsim` crate copies the pattern.

## L3. A mod API versioned by delivery phase does not age well

nvforever's code-mod host has about 20 host traits named after delivery phases, each with a null,
a recording and a Bevy bridge implementation; the guest trait is copied per version with
`on_event_v02`, `on_event_v03` beside `on_event`. **For us:** version by capability interface
(one WIT package per capability, semver each), one guest world. **Keep** the good half: every
host capability has a null fake, a recording fake and exactly one engine bridge.

## L4. Events in, commands out (byroredux)

byroredux's sandbox hands a mod typed events (activation, cell load, hit, equipment change,
input action) plus read-only projections (an entity snapshot with optional actor values,
inventory, factions, perks), and the mod returns a list of host commands that the host
validates and applies. Its manifest declares the SDK version requirement, dependencies,
requested capabilities, event subscriptions, component schemas and script functions; a state
snapshot persists component rows and per-mod storage. **For us (D2's typed layer):** mutations
as commands are deterministic, permission-checked in one place, replicable for co-op and
journaled for saves. A candidate to be *the* mutation path for mods, console, lab, editor and
co-op peers alike (byroredux's editor side uses the same snapshot/command shape).

## L5. Modifier hooks are a different thing from events

nvforever has value hooks (`PerkHooks`: damage, crit chance, spread as `f32 -> f32`; a code-mod
`hook(kind, f64) -> f64`; `on_pre_damage -> decision`). **For us:** a small, fixed catalogue of
pure, ordered, budgeted modifier hooks, separate from fire-and-forget events.

## L6. Registries of trait objects are everywhere

byroredux: a console command trait with about 210 implementations. nvforever co-op: guard
rules (16) and game rules (15). fnv-coop: one menu-code trait with 18 menus. **For us:** our
"one file per entry, found by the build" rule fits; add console commands and co-op rules as
registries of the same kind.

## L7. Co-op works through a narrow world backend

fnv-coop's `coop-core` has no internal dependency; transport has chaos and loopback
implementations for tests; the world side is one backend trait: export fields, shard hashes,
apply delta, apply snapshot. nvforever adds an admission seam beside transport. **For us:**
`nvsim-coop` over a replication trait that `nvsim` state implements; a chaos transport in the
testkit; admission as its own seam.

## L8. Stable ids on the wire

byroredux translates form ids to a wire form and back; fnv-coop has its own wire form id.
**For us:** `FormKey` is right; extend it to forms created at run time (mods, co-op).

## L9. Extenders as one crate each (nv-rs fork)

The nv-rs fork has one crate per extender over a shared interface crate, and a `host` crate that
depends on all of them (22 internal dependencies): a hotspot. Its DLL host prototype traps on
addresses with a fault handler, the shape ADR 0050 describes. **For us:** keep rows in one
table with `origin` per group (verdicts per extender stay possible) and bodies in domain crates;
no hub crate.

## L10. A render backend seam with a test backend

The nv-rs fork replays a command stream into interchangeable backends (null, wgpu, Vulkan, and
a digest backend for tests). **For us:** the seam is the extracted scene; a digest backend makes
render tests cheap; Remix is the second real backend.

## L11. Systems that declare access

byroredux's own ECS has systems that declare their read/write access. **For us:** the `nvsim`
schedule (not Bevy's) declares access per system, which gives deterministic order and
parallelism for the headless sim and for co-op.

## L12. One byte source, not many

nvforever's UI `Source` trait gathered unrelated implementations (menu files and audio
decoders); byroredux has separate menu-asset and mesh-resolver traits. **For us:** one
`nvdata-vfs`-backed source seam; decoders are a separate registry.
