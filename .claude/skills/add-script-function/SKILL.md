---
name: add-script-function
description: Add one script function, of the game or of a script extender, as a catalogue row with a public source and a body bound to it. Use when a Task asks for a function that scripts call.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Add a script function

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

Role: builder.

## When to use

- You hold a claim on a Task that names one function or one function group.
- A public page documents the function, or an observation request about it has status `done`.

## Steps

1. Read section 1 of [docs/extension-points.md](../../../docs/extension-points.md).
2. Write down the source: the `https://` address of the public page, or `observation:<id>`. If you have neither, stop and use the `observe-behaviour` skill.
3. Add the row to `crates/nvdata-script/catalogue/<group>.toml`: `name`, `opcode`, `params`, `returns`, `source`, `summary`. A new group file starts with `origin = "<vanilla or the extender's id>"`.
4. Choose the home of the body. Pure simulation: `crates/nvsim-<domain>/src/functions/<group>.rs`. Needs the client: `engine/crates/nvengine-extenders/src/functions/<group>.rs`.
5. Write the tests of the body first, in the same file: what it returns, what it refuses.
6. Write the body with the type `nvsim_script::Body` and add `table.register("<Name>", <body>)` to the file's `register` function.
7. Format the file with `rustfmt --edition 2024 <file>`.
8. Run `mise exec -- cargo nextest run -p nvdata-script -p nvsim-script`, then `mise exec -- cargo nextest run --workspace` in `engine/`.
9. Run `cargo xtask guard`, `cargo xtask lint` and `cargo xtask deps`.

## Rules

- Never take a name, an opcode, a parameter list or behaviour from decompiled code, debug symbols, an extender's source code without a compatible licence, or a project that translated the game.
- Never use `source = "synthetic"` for a real function, and never copy the synthetic examples' names or numbers.
- A body reaches the outside only through its `Host`. It reads no global and opens no file.
- Text shown to the player comes from the player's data files at run time, never from the body.
- Edit no list: the build finds the group file and the body file.

## Done when

- The row parses and `Catalogue::problems()` is empty.
- The engine test `the_engine_starts_with_every_row_bound_to_a_body` passes.
- The body has a test that fails when the body is broken on purpose.
