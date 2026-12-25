# Writing a code mod

Summary: write a program in Rust that the engine runs in a sandbox: it calls functions of the game, keeps values in the save and hears what happened.

A code mod is a program next to the plugins of a mod. The engine runs it inside limits, and it reaches nothing of the computer. It is a new kind of mod: scripts and plugins of the game work as before, and so do the plugin DLLs of a script extender.

## State

Partly built. A mod can be written in Rust, and a test plays one in a small made-up game. **No player can use one yet.** These parts are missing:

- **The engine loads no mods.** The parts are there, and `nvengine` does not start them.
- **Few functions.** A mod can call the eight functions for the data that it keeps, and nothing of the game itself. Some functions of the game have code behind them ([FUNCTIONS.md](../../crates/nvdata-script/FUNCTIONS.md) has the list), but each of them takes a form, and a mod has no value for a form yet. Those of the script extenders have none. A row gets its function in the SDK when it has code and a mod has a value for all that it takes and gives.
- **Nobody asks the player** whether a mod may do what it wants to.
- **Luau scripts** are planned and cannot run.
- Raul installs a code mod like any other files. It does not know what one is.

## How to use it

A mod is a crate with three files. This one counts visits, and is [the sample of the SDK](../../engine/crates/nvengine-modsdk/examples/visits.rs) in short.

`Cargo.toml`:

```toml
[package]
name = "visits"
version = "1.0.0"
edition = "2024"
license = "GPL-3.0-only"

[lib]
crate-type = ["cdylib"]

[dependencies]
nvengine-modsdk = { path = "../rauls-toolbox/engine/crates/nvengine-modsdk" }
wit-bindgen = "0.64"
```

The SDK is not published, so the path is that of a clone of this repository.

`src/lib.rs`:

```rust
use nvengine_modsdk::guest::{Engine, Mod, Value};
use nvengine_modsdk::rows::{mod_data_int, set_mod_data_int};

struct Visits;

impl Mod for Visits {
    fn call_function(engine: &mut dyn Engine, _: u32, _: Vec<Value>) -> Value {
        let before = mod_data_int(engine, "visits", None).unwrap_or(0);
        let _ = set_mod_data_int(engine, "visits", before + 1, None);
        before.into()
    }
}

nvengine_modsdk::export_mod!(Visits);
```

`mod.toml`, the manifest:

```toml
schema_version = 2
id = "visits"
name = "Visits"
version = "1.0.0"
license = "GPL-3.0-only"
runtime = "component"
program = "visits.wasm"
permissions = ["mod_data.read", "mod_data.write"]

[requires]
"nvengine:code-mod" = "0.4"

[[function]]
name = "Visit"
summary = "Counts one more visit, and gives how many there were before."
returns = "int"

[data]
schema = 1

[data.values]
visits = { kind = "int" }
```

The program is built with the compiler of Rust and one more tool, [`wasm-tools`](https://github.com/bytecodealliance/wasm-tools). Version 1.254 fits this engine:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/visits.wasm -o visits.wasm
```

A script would call the function as `visits:Visit`. The manifest has more: events and rows to be told about, hooks, other mods that this one needs, and smaller limits. The [README of the host](../../engine/crates/nvengine-codemod/README.md#the-manifest) shows all of it.

## What happens

- **It only runs when it is called:** for a script, for a hook, and after a tick that brought news.
- **It remembers nothing** from one tick to the next. What has to last is kept through the functions for its data. That is in the save, and is there after a load.
- **A function that reads gives its value at once.** One that writes gives a ticket. The change comes with the next tick, and `on_events` is told under that ticket whether it was made. Until then the mod reads the old value.
- **It gets what its manifest asks for** and the player agreed to. A call without permission is refused with a reason, and the mod goes on.
- **It has limits for one call:** a million steps, which take at most 5 ms here, 16 MiB of memory, 64 commands and 4096 calls to the engine.
- **A mod that goes wrong costs the game nothing.** A program that never ends, calls itself without end, wants ever more memory or panics is stopped. What it sent in that call is dropped, the log names the reason, and the mod is called again later. One that fails too often is off until the game is started again.
- **The same calls give the same result on every computer,** also what they cost.

A program is refused before it runs, with the reason in words, when

| The program | What to do |
| --- | --- |
| is a WebAssembly module | make a component of it with `wasm-tools component new` |
| wants something that the engine does not offer, such as a file or a clock | take out what needs it. The target `wasm32-unknown-unknown` has none of it, and `wasm32-wasip2` has |
| was built for another version of the interface | build it again with the SDK of this engine |
| has code that runs when it is loaded | use a language without it. C++ and Go have it, Rust has not |
| is made of several components with code | build one |
| has more than 32 MiB, 20,000 functions, 4 MiB of code or very large functions | make it smaller. A mod with a few common libraries is far below that |

## Limits and known faults

- The licence of a code mod has to be compatible with GPL-3.0, because the SDK is GPL-3.0-only.
- The version of the interface is below 1.0, so every change of it needs a new build of a mod.
- How deep functions can call each other differs between kinds of processors: 128 KiB of stack hold more calls on one than on another. No mod should come near it.
- Most mods cost about 0.02 ms in a tick in which they are called, and one with 12 MiB of memory 0.14 ms.
- This repository does not build a mod for WebAssembly in its checks. The sample runs there as ordinary Rust, and components written by hand run in the real runtime. The sample as a real program was tried by hand.

## Where it lives

- [`nvengine-modsdk`](../../engine/crates/nvengine-modsdk/README.md): the interface `mod.wit` and what a mod is written with.
- [`nvengine-codemod`](../../engine/crates/nvengine-codemod/README.md): the manifest, the permissions, the limits and all promises.
- [`nvengine-codemod-wasm`](../../engine/crates/nvengine-codemod-wasm/README.md): runs the program with Wasmtime.
- [The design](../design/code-mods.md), and [how to add something for mods](../extension-points.md#4-code-mods).
