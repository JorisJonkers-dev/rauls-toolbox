---
name: add-code-mod-interface
description: Add or change a function of the interface between the engine and code mods, with its permission, its version change and its host side. Use when a Task exposes an engine feature to mod authors.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Add a code-mod interface function

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

Role: builder.

## When to use

- You hold a claim on a Task that gives code mods access to something the engine already does.

## First: does the interface have to change?

Mostly not. Mods reach the engine through one function, `call`, for every row of the function table. To give mods something new:

- something to read or to change: add a row with its `needs` and its `effect` (skill `add-script-function`). `reads` answers at once, `writes` becomes a command, and a row that does both cannot be called by a mod;
- a new kind of event or of row, or a new hook: add it with its name and its permission to the `Offer` that whoever starts the host fills in.

Only what fits neither changes the interface.

## Steps

1. Read section 4 of [docs/extension-points.md](../../../docs/extension-points.md), `engine/crates/nvengine-modsdk/README.md` and `engine/crates/nvengine-codemod/README.md`.
2. Change `engine/crates/nvengine-modsdk/wit/mod.wit`. The comment of a host function names the permission it needs, or says that it needs none.
3. Change the version in the `package` line and `INTERFACE_VERSION` in `nvengine-modsdk/src/lib.rs` together: minor for a new function, major for a removal or a change. A new case of a `variant` or a new field of a `record` is a change.
4. For a host function: add the method to `HostCalls` in `nvengine-codemod/src/runtime.rs` and implement it in `src/call.rs`. It counts the call (`count`), then checks the permission, and only then does something. A call that is refused gives a reason (`Refused`), which is no failure of the mod.
5. For a function of the mod: add the method to `ModInstance`, and call it from `src/host.rs` through `enter`, which holds the limits and what happens after a failure. Every value it gives goes through `src/border.rs`.
6. A permission is a capability of the function table and a level, such as `world.read`. Add a word to `Capability` in `nvdata-script` only if none fits.
7. Teach both runtimes to use the function: `nvengine-codemod-wasm`, whose tests compare it with `mod.wit`, and the made-up one in `nvengine-codemod/tests/host/interpreter.rs`. Add it to `guest.rs` and `export_mod.txt` of `nvengine-modsdk`. Test the granted case, the refused case, and for a function of the mod every way to fail: add it to the table in `tests/host/failing.rs`.
8. In `engine/`: `mise exec -- cargo nextest run -p nvengine-modsdk -p nvengine-codemod -p nvengine-codemod-wasm`, then `cargo clippy --workspace --all-targets`.

## Rules

- The interface and the SDK are GPL-3.0-only. Keep the licence notice at the top of the WIT file.
- A host function passes plain values. It never hands out a reference into the engine.
- A host function never returns game text or asset bytes without a permission that the player granted for exactly that.
- Nothing is granted by default.
- Do not add a sandbox runtime as part of this change. A runtime is a dependency change with the label `deps`.

## Done when

- The version test in `nvengine-modsdk` passes.
- Every promise in the README of `nvengine-codemod` still holds and has a test in `tests/host.rs`.
- A mod without the permission gets `Refused::NotAllowed` for the new function.

## Not available yet

- Not available yet: `nvengine` starts no mods. The host's rules are tested with a made-up runtime and with the real one.
