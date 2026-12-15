# Extension points

How the engine is extended, and the one pattern to follow for each kind of extension. The
reasons are in section 8.8 of [PLAN.md](PLAN.md).

There are five seams. A new function, system, plugin or mod interface goes through one of
them. If none fits, stop and ask before inventing a sixth.

| # | Seam | You add | Where | Skill |
| --- | --- | --- | --- | --- |
| 1 | Script function table | A row and a body | `crates/nvdata-script/catalogue/`, then `crates/nvsim-*/src/functions/` or `engine/crates/nvengine-extenders/src/functions/` | `add-script-function` |
| 2 | Host traits of the simulation | A method on a host trait, or a new `nvsim` crate with its own | `crates/nvsim-*/` | `implement-system` |
| 3 | Engine plugin groups | A crate that exports one plugin group | `engine/crates/nvengine-*`, one line in `nvengine-app` | `add-engine-plugin` |
| 4 | Code mods | A function of the mod interface | `engine/crates/nvengine-modsdk/wit/mod.wit`, `engine/crates/nvengine-codemod` | `add-code-mod-interface` |
| 5 | Data mods | Nothing in the engine: a mod is files | `crates/nvdata-vfs` decides which file wins; `nvdata-resolve` (not here yet) will decide which record wins | none |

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

What exists today is the mechanism of each seam with synthetic examples. The examples are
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
group's `origin`. The engine never loads a DLL
([ADR 0042](adr/0042-no-windows-plugin-loading-in-the-engine.md)).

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
4. A body reaches the outside only through its `Host`. A client-side body asks for its part
   with `extension::<T>(host)` and returns `CallError::HostLacks` when the host has none.
5. Test the body next to it, including what it refuses. Format the file with
   `rustfmt --edition 2024 <file>`: `cargo fmt` does not find modules that only generated
   code declares.
6. Run `cargo nextest run -p nvdata-script -p nvsim-script` and, in `engine/`,
   `cargo nextest run --workspace`. The engine test
   `the_engine_starts_with_every_row_bound_to_a_body` fails when a row has no body.

A crate other than `nvsim-script` that holds bodies copies its `build.rs` (three lines) and
gets one call in `nvengine_extenders::build_table`. That call is the only hand-written line
per crate.

## 2. Host traits of the simulation

Every `nvsim` crate owns a small trait for what it needs from the outside. Whoever runs the
crate implements the trait: the engine with real parts, a test with a recording fake. The
crate never reaches for a global, a window or the engine. `nvsim_script::Host` is the model.

How to extend:

1. A body or system needs something new from the outside. Check that a spec describes it.
2. Add one method to the crate's host trait, with a default where a sensible one exists, so
   that existing hosts keep compiling.
3. Implement it in the crate's recording fake and in the engine's host.
4. If only some bodies need a part and it exists only in the client, do not add a method:
   give the part its own type and reach it through `Host::extension`.

A new game system is a new `nvsim-<system>` crate with its own host trait, created by the
pull request that brings its spec and first caller (`implement-system` skill).

## 3. Engine plugin groups

Each engine crate exports exactly one Bevy plugin group. `nvengine-app::EnginePlugins` lists
groups and nothing else. `nvengine-extenders::ExtenderPlugins` is the model.

How to add an engine crate:

1. Create `engine/crates/nvengine-<name>/` with a README, `#![forbid(unsafe_code)]`
   and at least one test.
2. Put the crate's behaviour in plugins. State goes in resources and components that the
   crate owns; other crates read them, they do not reach into its systems.
3. Export one `PluginGroup` that adds the crate's plugins.
4. Add one `.add_group(<Name>Plugins)` line to `EnginePlugins` in
   `engine/crates/nvengine-app/src/lib.rs`.
5. Add a T2 test in `engine/crates/nvengine-systest/tests/` only for what needs the whole plugin
   list. Everything else is a unit test in the crate, on an `App` with only its own group.
6. A graphics addition is a setting and starts off.

## 4. Code mods

A code mod is a program by a mod author that the engine runs in a sandbox. The interface is
the WIT file `engine/crates/nvengine-modsdk/wit/mod.wit`. `nvengine-codemod` is the host:
manifest rules, permissions, budgets, and the `ModRuntime` trait that a sandbox technology
implements. No real runtime is linked yet; the host's tests use a fake.

The interface and the SDK are GPL-3.0-only. A code mod must state a GPL-3.0-compatible
licence in its manifest, and the host refuses any other.

How to add a function to the interface:

1. Add the function to `mod.wit`, with a comment that names the permission it needs.
2. Change the version in the `package` line and `INTERFACE_VERSION` in `nvengine-modsdk`
   together: minor for an addition, major for a removal or a change. A test compares them.
3. For a host function: add a method to `HostCalls` in `nvengine-codemod`, implement it in
   the gate in `host.rs` with its permission check first, and add the permission to
   `Permission` if it is new.
4. Teach the fake runtime in `tests/host.rs` to call it, and test both the granted and the
   refused case.
5. A host function gives a mod plain values, never a reference into the engine, and never
   game text or asset bytes that the mod could send elsewhere.

## 5. Data mods

A data mod is files: plugins, archives and loose files in a mod folder. Nothing in the engine
changes when one is added. The launch plan lists the folders in priority order and
`nvdata-vfs` decides every winner; the engine, the conflict viewer and deployment all take
winners from it. Record overrides will be resolved once by `nvdata-resolve`, which does not
exist yet.

A new precedence case is a change to `nvdata-vfs` with a unit test, after an observation has
confirmed the case. DLL files in a mod folder are ignored and reported.
