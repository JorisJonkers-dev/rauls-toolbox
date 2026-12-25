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
- The Task may ask for the row alone. A row without a body is allowed: stop after step 3 and go to step 8.

## Steps

1. Read section 1 of [docs/extension-points.md](../../../docs/extension-points.md).
2. Write down the source: the `https://` address of the public page, or `observation:<id>`. If you have neither, stop and use the `observe-behaviour` skill.
3. Add the row to `crates/nvdata-script/catalogue/<group>.toml`: `name`, `params`, `returns`, `source`, `summary`, and `alias`, `needs` and `effect` where they apply. The crate's README explains each key. A new group file starts with `origin = "<vanilla or the extender's id>"`. Leave `opcode` out unless a public page or a finished observation states the number; then give it with `opcode_source`.
4. Choose the home of the body. Pure simulation: `crates/nvsim-<domain>/src/functions/<group>.rs`. Needs the client: `engine/crates/nvengine-extenders/src/functions/<group>.rs`.
5. Write the tests of the body first, in the same file: what it returns, what it refuses.
6. Write the body with the type `nvsim_script::Body`, add `table.register("<Name>", <body>)` to the file's `register` function, and set `built = true` on the row.
7. Format the file with `rustfmt --edition 2024 <file>`.
8. Write the overview page again with `UPDATE_GOLDEN=1 mise exec -- cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`. Then run `mise exec -- cargo nextest run -p nvdata-script -p nvsim-script`, and `mise exec -- cargo nextest run --workspace` in `engine/`.
9. Run `cargo xtask guard`, `cargo xtask lint` and `cargo xtask deps`.

## Rules

- Never take a name, an opcode, a parameter list or behaviour from decompiled code, debug symbols, an extender's source code without a compatible licence, or a project that translated the game.
- Never use `source = "synthetic"` for a real function, and never copy the synthetic examples' names or numbers.
- Never guess an opcode. A row without one is complete.
- Write the summary in your own words. Where the page leaves a part of the row open, or states it in two ways, leave that part out of the row, write the question into `specs/script/function-rows.md` with a claim tagged `hypothesis`, and add no row when the open part is one a row must state.
- `built = true` goes on a row only together with its body. Without a body the key is left out.
- A body reaches the outside only through its `BodyCtx`, and gets the capabilities that its row names in `needs`. It reads no global and opens no file.
- Text shown to the player comes from the player's data files at run time, never from the body.
- Edit no list: the build finds the group file and the body file.

## Done when

- The row parses and `Catalogue::problems()` is empty.
- `crates/nvdata-script/FUNCTIONS.md` lists the row, with `yes` under Body only when it has one.
- The engine tests `the_engine_starts_with_every_row_bound_to_a_body` and `no_row_counts_as_built_without_a_body_in_the_engine` pass.
- A body, when there is one, has a test that fails when the body is broken on purpose.
