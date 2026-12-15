# The stopgap engine

`nvengine`, the engine of this project, is written clean-room and cannot play the game yet.
Until it can, Raul starts a **stopgap engine**: the owner's fork of nv-rs
(`JorisJonkers-dev/nv-rs`, which tracks `slaterain/nv-rs`). This page says what the stopgap
is, where its code is, who may touch what, and how it is replaced piece by piece. The decision
is [ADR 0053](adr/0053-nv-rs-as-the-stopgap-engine.md).

Read this before you work on anything that starts, installs, measures or replaces an engine.

## In one minute

- The stopgap is a **placeholder**. It is not the base of `nvengine` and none of its code is
  in this repository.
- Raul drives it as a **program**, through the same contract as `nvengine`
  (`nvplay-contract`). The adapter is `raul-engine-nvrs`.
- **Clean crates flow one way**: from here into the fork. Each crate the fork adopts removes
  translated code from the stopgap.
- There are **two sides**. If you have read the fork's `crates/` or `research/`, you are on
  the stopgap side for those systems and you do not write their engine code here.
- The **scoreboard** below is the plan and the measure.

## Why the wall

nv-rs holds code translated from the game's program, and its own `LEGAL.md` says its licence
does not cover that code. This repository must stay provably free of it
([LEGAL.md](../LEGAL.md) rules 2, 3 and 11). The wall is what lets both exist: a working
engine today, and a clean one that can be published without that weight.

## What is where

| Thing | Where | Notes |
| --- | --- | --- |
| The stopgap's code | `JorisJonkers-dev/nv-rs` | Never mirrored, vendored, patched or linked here. |
| The adapter | `crates/raul-engine-nvrs` (to be created) | Translates the launch plan and the contract verbs to what the stopgap's program takes. No game logic. |
| The pin | `stopgap/nv-rs.version` (to be created) | The fork's commit or release that Raul and the lab use. Changed by a pull request of its own. |
| Install and build recipes | `raul engine install nv-rs`, `cargo xtask stopgap` (to be created) | Fetch a release of the fork, or build the pinned commit outside this repository's tree. |
| Conformance tests | with `nvplay-contract` and `nvplay-testkit` | The same tests run against every engine: `describe`, `check`, `play`, `scene`, exit codes, the event stream. |
| The lab driver | `nvdev-lab`, driver `SceneEnv` | The stopgap as second oracle, next to the original game. |
| Upstream digest | the scout's daily digest | What changed in `slaterain/nv-rs` and in the fork; which original pieces are worth porting. |

## The two sides

| | Clean side | Stopgap side |
| --- | --- | --- |
| Works in | this repository | the fork; here only the adapter, recipes, conformance tests |
| May read | this repository; public documentation; the archive of saved pages; clear upstream code after the scan | the fork, all of it |
| May never read | the fork's `crates/` and `research/`; anything marked as translated | nothing extra |
| May write here | everything | `raul-engine-nvrs`, recipes, conformance tests, documentation of the stopgap, issues |
| May never write here | nothing extra | `nvengine`, `nvsim`, `nvdata` code for systems whose translation they have read |

A session says which side it is on when it starts. An agent profile and a hook hold each
side to its column. A clean-side session that opens a forbidden file stops, reports the path
only, and hands over ([research-method.md](research-method.md), "If you read something you
should not have").

Requests cross the wall as plain language. The stopgap side asks for an interface ("the
archive reader must also list compressed sizes"); the clean side writes it. The clean side
asks what the stopgap's program accepts ("which verb starts a scene"); the stopgap side
answers from the fork's interface, not by quoting its code.

## How a piece is replaced

1. A crate here reaches the bar: its spec claims are tagged, its tests and fuzz targets pass,
   and its interface has been used by one consumer in this repository.
2. The clean side opens an issue in the fork: adopt crate X at commit Y in place of the
   fork's own code for that system.
3. The stopgap side makes the change in the fork: a git dependency on this repository, the
   call sites adapted, the translated code for that system deleted, the fork's own tests and
   its picture and soak checks run.
4. The fork releases; the pin here moves; the scoreboard row changes state.
5. Differences in behaviour that the swap shows are findings: each becomes a spec question
   answered by documentation or by observing the original game, never by reading the code
   that was deleted.

What the stopgap teaches us is a lead, not a fact (rung 4 of the source ladder). It is
confirmed elsewhere before it enters a spec.

## Scoreboard

States: **translated** (the stopgap uses its own code for this system); **clean in stopgap**
(the fork uses the crate from this repository); **in nvengine** (our engine does it, with the
parity score). The stopgap column starts as "translated" for every system by assumption; a
stopgap-side session corrects it from the fork's own documentation, without quoting code.

| System | Crate here | State of the crate here | Stopgap | nvengine |
| --- | --- | --- | --- | --- |
| Plugin container | `nvdata-esm` | header reader; records, groups, subrecords, compressed bodies and a byte-exact writer (ported); typed records not yet | translated | not started |
| Typed records | `nvdata-records` | not created | translated | not started |
| Archives | `nvdata-bsa` | several readers and a writer, merge planned | translated | not started |
| Meshes, textures | `nvdata-nif`, `nvdata-dds` | seeded from the LOD tool | translated | not started |
| File precedence | `nvdata-vfs` | resolver; file index not yet | translated | not started |
| Load order | `nvdata-loadorder` | readers of the list files | translated | not started |
| Form ids | `nvdata-resolve` | 64-bit ids, load order, master maps | translated (32-bit) | not started |
| Original saves | `nvdata-fos` | reader | translated | not started |
| Record layouts and typed records | `nvdata-records` | layouts as data, typed decode with coverage, byte-exact encode; the edit module and the perk and navmesh-info layouts not yet | translated | not started |
| INI files | `nvdata-ini` | reader | translated | not started |
| Script bytecode and catalogue | `nvdata-script` | catalogue groups, bytecode decoder (no game function rows yet) | translated | not started |
| Script compiler | `nvdata-script-compile` | not created | translated | not started |
| Menu XML | `nvdata-menu` | not created | translated | not started |
| Script VM | `nvsim-script` | not created | translated | not started |
| World, cells, streaming | `nvsim-world` | not created | translated | not started |
| Actors, combat, AI | `nvsim-actors`, `-combat`, `-ai` | not created | translated | not started |
| Quests, dialogue | `nvsim-quests`, `-dialogue` | not created | translated | not started |
| Inventory, time | `nvsim-inventory`, `-time` | not created | translated | not started |
| Physics | `nvsim-physics` | not created | translated | not started |
| Engine saves | `nvsim-save` | not created | translated (own format) | not started |
| Extender functions | function table rows | not created | translated and built in | not started |
| Rendering, UI, audio, video, input | `nvengine-*` | stubs | own code, state unknown | not started |
| Launch contract | `nvplay-contract` | defined here | adapter translates | native |

Which open source pieces fill each row, into which crate, under which rule and in which order: [port-map.md](port-map.md).

## Rules for anything that touches the stopgap

- Call it "the stopgap" or "nv-rs" in text a player sees, never "the engine" without a name.
- No feature of Raul may depend on something only the stopgap can do, unless the scoreboard
  has a row that says how `nvengine` will do it.
- A breaking change to a crate the fork has adopted needs the matching change in the fork
  before the pin moves.
- Nothing is copied from the fork into this repository by hand. A piece worth taking goes
  through the porter: scan, decision, ledger entry, notices ([ADR 0048](adr/0048-third-party-code.md)).
- This project's releases do not contain the stopgap. Raul downloads it from the fork's
  releases when the player chooses it.

## When the stopgap goes

When the scoreboard shows `nvengine` covering every system a vanilla play-through needs, and
the compatibility gates pass without the stopgap, it leaves Raul's engine list. The adapter
stays only as the lab's second oracle, for as long as that is useful.
