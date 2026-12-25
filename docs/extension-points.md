# Extension points

How the engine is extended, and the one pattern to follow for each kind of extension. The
reasons are in section 8.8 of [PLAN.md](PLAN.md). The design that comes next is in
[design/](design/README.md).

Part of what this page describes is decided and not built yet. Such a part is marked **Decided,
not built**. Do not look for it in the code, and do not build it on the way to something else: it
has a Task of its own.

There are five seams. A new function, system, plugin or mod interface goes through one of
them. If none fits, stop and ask before inventing a sixth.

| # | Seam | You add | Where | Skill |
| --- | --- | --- | --- | --- |
| 1 | Script function table | A row and a body | `crates/nvdata-script/catalogue/`, then `crates/nvsim-*/src/functions/` or `engine/crates/nvengine-extenders/src/functions/` | `add-script-function` |
| 2 | Capability traits of the simulation | A small trait for one domain, or a new `nvsim` crate with its own | `crates/nvsim-*/` | `implement-system` |
| 3 | Engine plugin groups | A crate that exports one plugin group | `engine/crates/nvengine-*`, one line in `nvengine-app` | `add-engine-plugin` |
| 4 | Code mods | A function of the mod interface | `engine/crates/nvengine-modsdk/wit/mod.wit`, `engine/crates/nvengine-codemod` | `add-code-mod-interface` |
| 5 | Data mods | Nothing in the engine: a mod is files | `crates/nvdata-vfs` decides which file wins; `crates/nvdata-resolve` holds the load order and the ids, and gets the table that decides which record wins | none |

Three rules hold for all of them.

- **One file per entry, found by the build.** Nobody edits a list. `nvbase-discover` is the one
  implementation: a build script calls `data_files` (embed every data file of a folder) or
  `modules` (declare every Rust file of a folder and call one function of each).
- **Evidence first.** Anything that states how the game or an extender behaves names its
  source: public documentation, an observation, or an approved analysis request
  ([research-method.md](research-method.md)). Names, numbers and parameter lists never come
  from decompiled code or from a project that translated the game.
- **The simulation stays headless.** Code outside `engine/` never links Bevy. Only `engine/`
  does, and `cargo xtask deps` checks it.

## The way in and out of the simulation

The simulation (`nvsim`) owns the state of the game. Everything else asks it for changes and reads
what came of them, by these four things. The whole design is in
[engine-extension.md](design/engine-extension.md).

| | What it is | Who uses it |
| --- | --- | --- |
| Command | A request to change something, in an envelope that says who sent it. It is checked in one place and applied at the start of a tick. | Input, the console, code mods, plugin DLLs, co-op, the lab |
| Event | A record of something that happened, with its cause, in one ordered log | The engine, mods, co-op, tests |
| Projection | A copy of the rows somebody subscribed to; after the first delivery only what changed | The engine, mods, co-op, tests |
| `Mirror` | The trait by which an engine crate turns the rows of one domain into Bevy entities | Engine crates only |

A script body is the one exception: it runs inside a tick and calls the functions of the domain
directly ([section 1](#1-script-function-table)). They are the same functions that apply commands,
so a script passes the same check and leaves the same events, with the script as their origin.

The envelope, the event log, the gate and the clock are types in `crates/nvsim-core` today.
**Decided, not built**: the world that steps, projections, and the `Mirror` trait
([The engine mirror](design/engine-extension.md#the-engine-mirror-d15)). Until they are there, an
engine crate keeps to section 3 and holds no state of the game.

## What exists today

Each seam exists as a mechanism with synthetic examples. The examples are
marked `SYNTHETIC` and describe nothing of the game. Do not model a real entry on their names
or numbers.

## 1. Script function table

A script function has two halves.

- The **row** says the function exists: name, opcode, parameters, return type, origin and
  source. Rows are data in `crates/nvdata-script/catalogue/<group>.toml`.
- The **body** is the Rust function that runs. It lives in the crate of its domain.
  `nvsim-script::FunctionTable` joins rows and bodies by name, checks every call against the
  row, and reports a row without a body and a body without a row.

Functions of script extenders are more rows of the same table, with the extender's id as the
group's `origin`.

A plugin DLL of a mod can add rows too. The engine does not load it into itself: a program of its
own, `nvengine-dllhost`, runs the DLL in a sandbox, and each script function that the DLL
registers becomes one more row. A call waits for the answer up to a deadline. What such a function
changes in the game goes through a command, as for a code mod
([The DLL host](design/code-mods.md#the-dll-host)). A row that this repository has a body for
always goes before the row of a DLL ([ADR 0050](adr/0050-plugin-dlls-in-a-sandboxed-host.md),
which replaces the part of [ADR 0042](adr/0042-no-windows-plugin-loading-in-the-engine.md) that
ruled DLLs out).
**Decided, not built.**

Where a body goes:

| The body needs | It goes in |
| --- | --- |
| Only values and the simulation | `crates/nvsim-<domain>/src/functions/<group>.rs` |
| The client: UI, input, sound, rendering | `engine/crates/nvengine-extenders/src/functions/<group>.rs` |

How to add a function:

1. Find the public page that documents it, or write an observation request. Without one of
   the two there is no row.
2. Add the row to the group file, or create `catalogue/<group>.toml` with an `origin` line.
   Fill `source` with the page's `https://` address or `observation:<id>`.
3. Add the body to a file of the right `src/functions/` folder: a function of type
   `nvsim_script::Body`, and one `table.register("<Name>", <body>)` line in that file's
   `register` function. A new file needs only `pub fn register(table: &mut FunctionTable)`;
   the build finds it.
4. A body reaches the outside only through the `BodyCtx` it is given: the log, and the
   capabilities that its row names in `needs`. A capability that the program does not offer is
   found when the table is built, and not in the middle of a call
   ([section 2](#2-capability-traits-of-the-simulation)).
5. Test the body next to it, including what it refuses. Format the file with
   `rustfmt --edition 2024 <file>`: `cargo fmt` does not find modules that only generated
   code declares.
6. Run `cargo nextest run -p nvdata-script -p nvsim-script` and, in `engine/`,
   `cargo nextest run --workspace`. The engine test
   `the_engine_starts_with_every_row_bound_to_a_body` fails when a row has no body.

A crate other than `nvsim-script` that holds bodies copies its `build.rs` (three lines) and
gets one call in `nvengine_extenders::build_table`. That call is the only hand-written line
per crate.

## 2. Capability traits of the simulation

What script bodies need from the outside is a small trait each, in
`crates/nvsim-script/src/capabilities/`, one file for one trait. A trait that is about the state of
the game is implemented by the crate of its domain. A body never reaches for a global, a window or
the engine.

One trait serves one domain and one purpose, such as writing to the log, playing a sound or
showing a message. A body or a system asks for the traits it needs and for no others. Each trait
has three implementations and no more:

- a **null fake** that does nothing, for a headless run;
- a **recording fake** that keeps what was asked, for tests;
- **one bridge** to the real thing.

The traits of today are `Log`, `Ui`, `Sound` and `World`. The bridges of `Ui` and `Sound` write an event
into the event log, which the engine reads like any other. The bridge of `World` is in `nvsim-game` and
calls the functions of `nvsim-world`. The other words of `needs` get their trait
with the first body that needs it
([Capability traits](design/engine-extension.md#capability-traits-d11)).

How to extend:

1. A body or system needs something new from the outside. Check that a spec describes it.
2. See whether it changes the state of the game. Then it is no new way out: a body calls the
   functions of the domain, which it is given as a trait too, and everyone else sends a command.
3. Otherwise add a method to the trait of that domain, or a trait when the domain has none, and
   add its word to `WITH_A_TRAIT`.
4. Write the null fake, the recording fake and the bridge in the same change, and a test that
   uses the recording fake.

A new game system is a new `nvsim-<system>` crate with its own traits, created by the
pull request that brings its spec and first caller (`implement-system` skill).

## 3. Engine plugin groups

Each engine crate exports exactly one Bevy plugin group. `nvengine-app::EnginePlugins` lists
groups and nothing else. `nvengine-extenders::ExtenderPlugins` is the model.

How to add an engine crate:

1. Create `engine/crates/nvengine-<name>/` with a README, `#![forbid(unsafe_code)]`
   and at least one test.
2. Put the crate's behaviour in plugins. State goes in resources and components that the
   crate owns; other crates read them, they do not reach into its systems. State of the game is
   not among them: it belongs to the simulation, and a `Mirror` shows it (see
   [The way in and out of the simulation](#the-way-in-and-out-of-the-simulation)).
3. Export one `PluginGroup` that adds the crate's plugins.
4. Add one `.add_group(<Name>Plugins)` line to `EnginePlugins` in
   `engine/crates/nvengine-app/src/lib.rs`.
5. Add a T2 test in `engine/crates/nvengine-systest/tests/` only for what needs the whole plugin
   list. Everything else is a unit test in the crate, on an `App` with only its own group.
6. A graphics addition is a setting and starts off.

## 4. Code mods

A code mod is a program by a mod author that the engine runs in a sandbox. The interface is
the WIT file `engine/crates/nvengine-modsdk/wit/mod.wit`. `nvengine-codemod` is the host. It
reads the manifest, puts the mods in their order, checks what the player granted, hands over
events and rows, takes commands, keeps the limits, and goes on when a mod fails. The
`ModRuntime` trait is what a sandbox technology implements. `nvengine-codemod-wasm` does it for
WebAssembly components, with Wasmtime. The tests of the host run with it and with a made-up one. No
game loads a mod yet. How an author writes one: [code-mods.md](features/code-mods.md).

The interface and the SDK are GPL-3.0-only. A code mod must state a GPL-3.0-compatible
licence in its manifest, and the host refuses any other.

Most additions do not change the interface, because a mod reaches the engine through one
function, `call`, for every row of the function table:

- **Something to read or to change:** add a row to the function table
  ([section 1](#1-script-function-table)) with its `needs` and its `effect`. A row that reads
  answers at once. A row that writes becomes a command, and a later delivery says what became of
  it. A mod cannot call a row that does both. The SDK makes a typed function for every row that has a
  body, by itself. A row whose `needs` no permission covers yet comes with a new word in
  `Capability` of `nvdata-script`.
- **A kind of event or of row to follow, or a hook:** add it with its name and its permission to
  the `Offer` that starts the host.

Only what fits neither changes the interface:

1. Change `mod.wit`. The comment of a host function names the permission it needs, or says that
   it needs none.
2. Change the version in the `package` line and `INTERFACE_VERSION` in `nvengine-modsdk`
   together: minor for a new function, major for a removal or a change. A test compares them.
3. For a function of the host: add a method to `HostCalls` in `runtime.rs` and implement it in
   `call.rs`. It counts the call, then checks the permission, and only then does something.
4. For a function of the mod: add a method to `ModInstance` and call it from `host.rs` through
   `enter`, which holds the limits and what follows a failure.
5. Teach both runtimes to use it: the real one in `nvengine-codemod-wasm`, and the made-up one in
   `tests/host/interpreter.rs` of the host. The guest side is `guest.rs` and `export_mod.txt` in
   the SDK.
6. Test it with the permission, without it, and each way in which a function of a mod can fail.
   The programs in `tests/host/compiled.rs` of `nvengine-codemod-wasm` run the same tests.

A function passes plain values: never a reference into the engine, and never game text or asset
bytes that the mod could send elsewhere. The skill `add-code-mod-interface` has the same steps
with the commands.

## 5. Data mods

A data mod is files: plugins, archives and loose files in a mod folder. Nothing in the engine
changes when one is added. The launch plan lists the folders in priority order and
`nvdata-vfs` decides every winner; the engine, the conflict viewer and deployment all take
winners from it.

Which version of a record counts is decided in one place too, `nvdata-resolve`. The crate holds
the load order, the ids and the map from the ids of a file to those of a session today.
**Decided, not built**: its table of all versions of every record, with the winner of each
([data-and-identity.md](design/data-and-identity.md#forms-and-state)). The rule is in
[specs/records/record-winner.md](../specs/records/record-winner.md).

A new precedence case is a change with a unit test, after an observation has confirmed the case: to
`nvdata-vfs` when it is about files, and to `nvdata-resolve` when it is about records.

A DLL in a mod folder does nothing by lying there. It is reported, and it runs only when the
player's profile lists it, in the host of [section 1](#1-script-function-table) (ADR 0050).
