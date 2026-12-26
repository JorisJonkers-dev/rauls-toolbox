# Architecture: roles, seams and edges

Every crate in this repository has one **role**. The role says what the crate is for, what it
may depend on, and whether it may do input and output. The shape is the hexagonal one: rules in
the middle, the outside world at the rim, and dependencies that point inward only. The families
of [PLAN.md](PLAN.md) section 8 say which product area a crate belongs to; the role says where
it sits inside that area. A crate has both.

`cargo xtask deps` and `cargo xtask lint` enforce everything on this page that a program can
check. The decision is [ADR 0044](adr/0044-every-crate-has-a-role.md).

## Words

- **Role**: what a crate is for. One of the eight below.
- **Seam**: a trait that the inside owns and the outside implements. `Host` in `nvsim-script`,
  `ModRuntime` in `nvengine-codemod` and `EngineDriver` in `nvdev-lab` are seams. Other
  projects call this a port; here a Port is a piece taken from a source, so the word is seam.
- **Adapter**: a crate that implements a seam by binding one outside system.
- **Edge file**: a file of a service that may do input and output. Every other file of the
  service is free of it.

## The roles

| Role | Holds | Input and output | Examples |
| --- | --- | --- | --- |
| `domain` | Rules and models: parsers over bytes, precedence, the script function table, validation | None | `nvdata-esm`, `nvsim-script`, `nvdata-loadorder` |
| `contract` | Versioned documents that cross a process or a disk, and their schemas | None | `nvplay-contract`, `nvengine-modsdk` |
| `service` | Use cases: one job from request to outcome, written against the domain and against seams | Only in its edge files | `nvplay-install`, `nvdata-vfs`, `nvmod-api` |
| `adapter` | One outside system behind a seam: a store, a network, an engine program, the GPU, Bevy | Yes | `nvengine-extenders`, `raul-engine-nvengine` |
| `driver` | What takes commands from a person or a program: a command line, a window, a tool server | Yes | `raul-cli`, `raul-mcp` |
| `app` | The wiring: picks adapters and hands them to services. A binary, or the library a binary is a thin shell around | Yes | `raul`, `nvengine`, `nvengine-app` |
| `testkit` | Generators and fakes for tests | Yes | `nvdata-testkit`, `nvplay-testkit` |
| `support` | Build helpers and development tooling. Never shipped | Yes | `nvbase-discover`, `xtask`, the lab crates |

A ninth value, `seeded`, marks a crate that arrived through the ledger and is not sorted yet.
It is outside the rules below, `cargo xtask lint` lists it as a warning, and sorting it into
real roles is a Task of its own. No crate written here is ever `seeded`.

## Who may depend on whom

A crate may depend, under `[dependencies]`, on crates of these roles:

| Role | May depend on |
| --- | --- |
| `domain`, `contract` | `domain`, `contract` |
| `service` | `domain`, `contract`, `service` |
| `adapter` | `domain`, `contract`, `service`, `adapter` |
| `driver` | `domain`, `contract`, `service`, `driver` |
| `app` | every role except `testkit` and `support` |
| `testkit` | `domain`, `contract`, `service`, `adapter`, `testkit` |
| `support` | every role |

Three things follow, and each is the point of the shape:

1. **The domain knows nothing of the outside.** It can be tested with plain values, offline,
   in milliseconds, and it compiles without a network stack or a GPU.
2. **A driver never links an adapter.** The command line does not know that Steam exists. Only
   an app joins the two, so a new store, a new engine or a new window is one new crate and one
   line of wiring.
3. **Shipped code never links a testkit or a support crate.** A testkit is a
   `[dev-dependencies]` entry. A support crate is used from a build script only.

`[dev-dependencies]` are free: a test may use any crate.

A `domain`, `contract` or `service` crate also never depends on a package that binds an outside
system, a user interface or an async runtime (`tokio`, `reqwest`, `clap`, `bevy`, `wgpu`,
`rmcp` and the rest of the list in `xtask/src/roles.rs`). Such a dependency is the sign that
the code belongs in an adapter, a driver or an app.

The family rules of plan 8.2 still hold on top of this. A dependency must pass both.

## Purity

A `domain` or `contract` crate has no file access, no process, no network, no environment
variable and no clock in its source. The lint looks for the usual marks (`std::fs`,
`std::process`, `std::net`, `std::env::var`, `SystemTime::now`, `Instant::now` and a few call
forms) in every file under `src/`, up to the file's test module.

A `service` is held to the same rule except in its **edge files**, which its manifest names:

```toml
[package.metadata.raul]
role = "service"
edge = ["src/scan.rs"]
```

An edge file is small and dull: it reads or writes, and hands plain values to the rest of the
crate. Keep decisions out of it, so that the decisions can be tested without a disk. When a
service needs a second way to do its input and output, or a heavy dependency to do it, the edge
becomes a seam and the implementation moves to an adapter crate.

Time, randomness and the environment are input. A domain function takes the time as an
argument; it never asks for it.

## Processes

A process is started only through `nvbase-process` (and through `raul-runner` until it is merged
into it): that is where timeouts, output limits and the fakes of tests live (ADR-0005 of nvmod-rs,
carried from its `clippy.toml`). `cargo xtask lint` reads `src/` of every other crate in `crates/`
and `engine/crates/` and refuses `std::process::Command`, `Command::new` of that type and
`tokio::process`. It does not read `tests/`, `benches/`, `examples/`, files named `tests.rs` or
`*_tests.rs`, or a `#[cfg(test)] mod`; `xtask`, build scripts and `scripts/` are out of scope.
Today's uses are listed, with a date and a count per file, in `xtask/process-uses.tsv`; the list
only shrinks. Code that is reached through a macro, a re-export or an alias is not seen: review it.

## Inside one crate

The same order holds inside a crate, as modules, without making more crates than callers need
(plan 8.2, rule 5):

1. **Types first.** Values that cannot hold a wrong state: a parsed `PluginName`, not a
   `String`. Parse at the boundary once; pass the parsed type inward.
2. **Functions over values.** Take bytes, readers or parsed types; return values or a typed
   error. No global state.
3. **Seams where the outside is needed.** A trait in the crate that needs it, named for what
   the crate wants (`Host`, `Transport`), not for who provides it. One fake per seam in the
   family testkit, so every test of the crate can run without the real thing.
4. **Errors are part of the model.** One error enum per crate, with variants a caller can act
   on. `anyhow` belongs to drivers, apps and support crates only.

## Form ids

There is one form id in the engine: the 64-bit `FormId`, in `crates/nvdata-resolve`
([ADR 0049](adr/0049-no-fixed-limit-on-plugins-and-mods.md)). `RawFormId` is the id as a plugin
file stores it and stays in `nvdata-resolve` and the readers `nvdata-esm`, `nvdata-fos` and `nvdata-records`;
`FormKey` is the id that survives a change of load order, for saves, plans and logs. Nothing
else builds or takes apart an id by arithmetic. Place 255 is kept for forms made at run time, as in the original; plugins skip it
(`PluginSlot::from_position`). `cargo xtask lint` refuses `RawFormId` elsewhere
and a 32-bit `FormId`, `GlobalFormId` or `RefId` in the simulation, engine, play and script
crates.

## How the products map

| Product part | Domain and contract | Service | Adapter | Driver and app |
| --- | --- | --- | --- | --- |
| Game data | `nvdata-*` readers, `nvdata-script`, `nvdata-loadorder` | `nvdata-vfs` (the scan of mod folders is its edge) | | |
| Playing | `nvplay-contract` | `nvplay-install`, `nvplay-ownership` (the file of the record is its edge) | | |
| Simulation | `nvsim-*`: every game system, with host traits as seams | | | |
| Mod management | `nvmod-core`, `nvmod-assets`, `nvmod-catalog` | `nvmod-api` and the job crates, such as `nvmod-deploy` and `nvmod-downloads` | | |
| Raul | `raul-job`, `raul-engine` | `raul-jobs`, `raul-modlist` | `raul-engine-nvengine` | `raul-cli`, `raul-mcp`; `raul`, and the window `raul-desktop` in `apps/` ([ADR 0052](adr/0052-raul-desktop-app-with-a-shared-web-front-end.md)) |
| Engine | `nvengine-modsdk`, `nvengine-ui` | `nvengine-codemod` | every Bevy-facing crate: `nvengine-render`, `-extenders`, `-input`, `-settings`, `-ui-bevy`; `nvengine-codemod-wasm` | `nvengine-app`, `nvengine` |

The library for Python, `raul-python` in `python/`, is a driver over the readers of the game data. It is a workspace of its own, so that
nobody needs Python to build the rest.

Two notes on the engine. The simulation is the engine's domain, and it never links Bevy
(plan 8.2, rule 3). Inside the Bevy crates the unit of structure is the plugin group and the
system, as Bevy means them; a Bevy crate is an adapter because it binds the simulation to a
window, a GPU and a sound device. Do not build layers inside a Bevy system. Keep the rule it
applies in `nvsim`, and let the system only move values between the simulation and Bevy.

## Adding a crate

1. Pick the family from the name (plan 8.1) and the role from the table above. If one crate
   seems to need two roles, it is two crates, or a service with an edge.
2. Put the role in the manifest: `[package.metadata.raul] role = "..."`.
3. Put the crate in its folder (next section).
4. Run `cargo xtask deps` and `cargo xtask lint`. A refusal names the rule and this page.

## Where a crate goes

Every crate is one folder, named like its package: `crates/<package-name>/` in the root
workspace and `engine/crates/<package-name>/` in the engine workspace
([ADR 0047](adr/0047-flat-crates-folder.md)). `xtask` and `workspace-hack` stay at the
repository root. A new crate edits no shared file, because the workspaces list `crates/*`.
`cargo xtask lint` checks the folder, and that the package name has a known family prefix and
that only engine-family crates are in `engine/crates/`.

A component is the set of crates that share a name prefix: `nvmod-*`, `lodwright-*`, `loot-*`,
`ttwright-*`, `nvdata-*`, `nvbase-*`, `nvplay-*`, `nvsim-*`, `nvdev-*`, `raul` and `raul-*`,
`nvengine` and `nvengine-*`. `cargo xtask check <component>` selects by prefix, and areas and
code owners are per component (`areas.toml`). The role suffixes `-core`, `-contract`, `-api`,
`-cli`, `-testkit` and `-systest` are package names, not folders; the role itself is in the
manifest.

What belongs to a component and is not a crate:

| What | Where |
| --- | --- |
| The JSON schemas a contract produces | `crates/<component>-contract/schemas/`; for a component without a contract crate, the crate that owns the documents |
| Pinned copies of another producer's schemas | `crates/<consumer>/schemas/pinned/<producer>/`, with `SHA256SUMS` |
| A fuzz workspace of one crate | `crates/<package>/fuzz/` |
| A fuzz workspace of several crates | `fuzz/<component>/` |
| The tally catalogue of a product | `catalogue/<product>/` |
| Notices and provenance that came with ported code | `notices/<source>/`; a notice of one crate only may sit in that crate |
| The overview of a component | `docs/components/<component>.md` |

A fuzz workspace is its own workspace with its own lock file; it is not a member of the root
workspace. The reasons are in [ADR 0047](adr/0047-flat-crates-folder.md).

## Seeded crates

The crates that come from the owner's earlier repositories were written before this page. They
arrive unchanged, with `role = "seeded"`. Each gets a Task that sorts it: name its role, move
input and output to edge files or adapters, and replace direct calls to an outside system by a
seam. Behaviour does not change in such a Task; its tests are the proof.
