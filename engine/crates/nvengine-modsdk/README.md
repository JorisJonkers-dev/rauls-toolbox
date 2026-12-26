# nvengine-modsdk

What a code mod is built with: the interface between the engine and code mods, and the guest side of it for Rust.

How to write a mod, from the first line to the program: [docs/features/code-mods.md](../../../docs/features/code-mods.md).

| Item | Purpose |
| --- | --- |
| `wit/mod.wit`, `WIT`, `INTERFACE_VERSION`, `PREVIOUS_VERSION` | The interface, its version and the one before it |
| `guest::Mod` | What a mod has. An author writes the functions that the manifest names |
| `guest::Engine` | What the engine offers |
| `guest::Value`, `News`, `Answer`, `Ticket` ... | The types of the interface as those of Rust |
| `rows` | A function for each row of the function table that a mod can call |
| `export_mod!` | Makes the program out of a mod |
| `examples/visits.rs` | A small mod |

## Licence rule

This crate and the interface are **GPL-3.0-only**. A code mod built with them must be
distributed under a licence compatible with GPL-3.0 (decision 26 in `docs/PLAN.md`). The host
refuses a mod whose manifest states another licence.

## The interface

It has the shape that [code-mods.md](../../../docs/design/code-mods.md) decided:

- one function `call` for every row of the function table. A new row changes the table and never the
  interface. A row that reads is answered at once, one that writes gives a ticket;
- `log`, functions that give the number behind a name, and two that turn the lasting name of a form into the form and back;
- four functions of the mod: `on-events` with what happened, `on-hook` for a value inside a rule,
  `call-function` for its own rows, and `migrate` to bring its data to a new schema.

It is one sample package. It is split into one for each capability when the first real one is added.

## The functions for the rows

`build.rs` makes them from the function table and from the rows for the data of a mod. Nobody keeps a list here, and a new row changes no file of this crate. A row that reads gives its value, and one that writes gives a `Ticket`, so an author sees the difference in the type.

A row has no function here when a mod could not call it: it has no body yet, it reads and writes, nobody sorted it, or it takes or gives a form, for which there is no value yet.

The build script reads files of two other crates. That has to change before this crate is published.

## The guest side

Nothing in this crate belongs to WebAssembly, so a mod is tested like any other Rust code, with an `Engine` of its own. `export_mod!` makes the program: it runs `wit-bindgen`, version 0.64, in the crate of the mod, and turns its types into those of `guest`. This repository does not have `wit-bindgen` among its own packages.

The sample mod runs in two tests of the host, [`tests/host/sample.rs`](../nvengine-codemod/tests/host/sample.rs):

- compiled into the test, always;
- as a real program, when somebody built it. No check does that, because the compiler for WebAssembly is not among the tools of this repository. It takes a crate with this `src/lib.rs`, built as the page above says:

  ```rust,ignore
  include!("<clone>/engine/crates/nvengine-modsdk/examples/visits.rs");
  nvengine_modsdk::export_mod!(Visits);
  ```

  and then, in `engine/`:

  ```sh
  VISITS_WASM=<crate>/target/wasm32-unknown-unknown/release/visits.wasm \
      mise exec -- cargo nextest run -p nvengine-codemod-wasm --run-ignored only
  ```

## Versioning

`INTERFACE_VERSION` and the `package` line of the WIT file state the same version; a test
compares them.

- Adding a function is a minor change. A host accepts a mod built for the same major version
  and the same or an older minor version.
- Removing or changing a function is a major change. So is a new case of a `variant` or a new field
  of a `record`, because a mod that was built before does not know it.
- While the major version is 0, every change of the minor version counts as a major one.

An engine runs the mods of its own version and those of the one before it. A change that is no
addition therefore keeps the types of the version before in the runtime, and `PREVIOUS_VERSION` moves
along. A mod of that version sees everything as it was: in version 0.4 it gets nothing in the place of
a form. [CHANGES.md](CHANGES.md) says for each version what an author has to do.

## Publishing

This is the one crate that will be published. It stays `publish = false` until the engine has
its final name.

How to change the interface: [docs/extension-points.md](../../../docs/extension-points.md).
