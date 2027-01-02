# Writing a code mod

Summary: write a program in Rust that the engine runs in a sandbox: it calls functions of the game, keeps values in the save and hears what happened.

A code mod is a program next to the plugins of a mod. The engine runs it inside limits, and it reaches nothing of the computer. It is a new kind of mod: scripts and plugins of the game work as before, and so do the plugin DLLs of a script extender.

## State

Partly built. A mod can be written in Rust, and tests play two in small made-up games. **No player can use one yet.** These parts are missing:

- **The engine loads no mods.** The parts are there, and `nvengine` does not start them.
- **The functions of the game answer no mod.** The SDK has the eight functions for the data that a mod keeps, and one for each function of the game that has code behind it ([FUNCTIONS.md](../../crates/nvdata-script/FUNCTIONS.md) has the list) and either reads or writes. The bridge from there to the game comes with the start in `nvengine`.
- **Functions that are called on something.** A script changes the lamp that hangs somewhere with `Lamp.SetRadius 200`. A mod cannot do that yet, because it can give only the parameters, and the one of `SetRadius` is a kind of lamp. In the test of the example below it is the lamp itself.
- **No event says that somebody used a thing,** and no engine offers an event yet. The lamp below is told when it is switched on, by the made-up game of its test.
- **Nobody asks the player** whether a mod may do what it wants to.
- **Mods that are only text**, in Luau, Python or Ruby, cannot run yet. The sandbox can take an interpreter and a mod beside it, and [the limits are known](#mods-that-are-only-text). No interpreter is there: Luau is the first that is planned.
- Raul installs a code mod like any other files. It does not know what one is.

## How to use it

A mod is a crate with three files. This one counts visits, and is [the first sample of the SDK](../../engine/crates/nvengine-modsdk/examples/visits.rs) in short.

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
"nvengine:code-mod" = "0.5"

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

[Playing a mod in a test](playing-a-mod-in-a-test.md) shows how to try it without the game.

### Things of the world

A lamp, a door or a person is a value too: a `FormId`. This mod makes the light of a lamp wider by half each time the lamp is used, three times at most. It is [the second sample](../../engine/crates/nvengine-modsdk/examples/lamps.rs) in short:

```rust
fn widen(engine: &mut dyn Engine, lamp: FormId) -> Result<(), String> {
    let radius = get_radius(engine, Some(lamp))?;
    let steps = mod_data_int(engine, "steps", Some(lamp))?;
    if steps < 3 {
        set_mod_data_int(engine, "steps", steps + 1, Some(lamp))?;
        set_radius(engine, radius * 1.5, Some(lamp))?;
    }
    Ok(())
}
```

`steps` is kept for each lamp, and the manifest says so with `steps = { kind = "int", each = "form" }`. The lamp comes from an event, as `event.about`. A function of the mod can take and give forms as well, with the type `form` in the manifest.

What a mod can do with a form is the same for every mod and on every computer:

| The form | What happens |
| --- | --- |
| is gone, or is a number that the mod made up | The function gives the reason and the mod goes on. A hook or a function of the mod that gives such a form has failed. What the mod kept for the form it can still read and remove |
| was given to the mod in this call | The mod can give it back, also when it is gone by now |
| belongs to a plugin that is not loaded | `form_named("Lamps.esp:000801")` says that the plugin is not loaded. What the mod kept for the forms of that plugin waits, and is there when the plugin is back |
| has another number after a change of the load order | The mod does not notice: what it kept for the form is still with it. For a single form it keeps the name that `form_name` gives, as a text |
| was made in play | It has no name. The mod can keep values for it, and cannot keep the form itself |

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
| was built for another version of the interface than this engine has, or than its manifest says | build it again with the SDK of this engine, and name that version in the manifest |
| has code that runs when it is loaded | use a language without it. C++ and Go have it, Rust has not |
| is made of several components with code | build one |
| has more than 32 MiB, 20,000 functions, 4 MiB of code or very large functions | make it smaller. A mod with a few common libraries is far below that |

### Mods that are only text

This is what is ready for them, and what they will cost. No such mod runs today.

The author writes a text file and a manifest, and builds nothing. The engine brings the interpreter of the language, in one version that is the same for all players. When a mod is installed, the interpreter reads its text once, and what it then has in its memory is kept as a picture on this computer. A mistake in the text shows then, with the words of the interpreter. In the game the text is not read again.

Such a mod has the same rules, permissions and limits as every other. Two things are different:

- **Its own work costs more steps.** An interpreter needs many instructions for one line of a script, so a step of such a mod is a number of instructions, fixed for each language.
- **What the interpreter needs is not charged to the mod.** Every tick in which the mod is called begins with a new instance, and that has a limit of its own.

What each language needed in [the trials](../research/languages-in-the-sandbox-2026-12-26.md), on an AMD Ryzen 7 5800X3D:

| Language | The interpreter is ready after | A tick with a call | Instructions, compared with Rust: with texts / in a loop |
| --- | --- | --- | --- |
| Luau | 1.4 s | 0.14 ms | 1.8 / 23 times |
| Ruby, by mruby | 1.6 s | 0.14 ms | 5 / 173 times |
| Python, by RustPython without its library | 13 s | 1.0 ms | 5 / 221 times |
| Ruby, by CRuby | 11 s | 1.4 ms | 5 / 102 times |

The first column is needed once at each start of the game today. The largest limits that the engine can give an interpreter are 3 million steps for a new instance, 32 MiB of memory of its own, 8 MiB for the picture of a mod, and 221 instructions for a step.

A picture is refused by name, and is made again from the text of the mod, when it is damaged or too large, or when another interpreter made it.

## Limits and known faults

- The licence of a code mod has to be compatible with GPL-3.0, because the SDK is GPL-3.0-only.
- The version of the interface is below 1.0, and it still changes. An engine runs the mods for its own version and for the one before it. This one has 0.5, and a mod for 0.4 runs as it did: it gets nothing in the place of a form. [CHANGES.md](../../engine/crates/nvengine-modsdk/CHANGES.md) says how to move a mod.
- How deep functions can call each other differs between kinds of processors: 128 KiB of stack hold more calls on one than on another. No mod should come near it.
- Most mods cost about 0.02 ms in a tick in which they are called, and one with 12 MiB of memory 0.14 ms.
- This repository does not build a mod for WebAssembly in its checks. The samples run there as ordinary Rust, and components written by hand run in the real runtime. The samples as real programs were tried by hand.

## Where it lives

- [`nvengine-modsdk`](../../engine/crates/nvengine-modsdk/README.md): the interface `mod.wit` and what a mod is written with.
- [`nvengine-codemod`](../../engine/crates/nvengine-codemod/README.md): the manifest, the permissions, the limits and all promises.
- [`nvengine-codemod-wasm`](../../engine/crates/nvengine-codemod-wasm/README.md): runs the program with Wasmtime.
- [`nvengine-playground`](../../engine/crates/nvengine-playground/README.md): a made-up room for the tests of a mod.
- [The design](../design/code-mods.md), and [how to add something for mods](../extension-points.md#4-code-mods).
