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

## Steps

1. Read section 4 of [docs/extension-points.md](../../../docs/extension-points.md) and `engine/crates/nvengine-modsdk/README.md`.
2. Add the function to `engine/crates/nvengine-modsdk/wit/mod.wit`. Its comment names the permission it needs.
3. Change the version in the `package` line and `INTERFACE_VERSION` in `nvengine-modsdk/src/lib.rs` together: minor for an addition, major for a removal or a change.
4. For a host function: add the method to `HostCalls` in `nvengine-codemod/src/runtime.rs` and implement it in the gate in `src/host.rs`. The permission check is the first statement.
5. The permission is a capability of the function table and a level, such as `world.read`. Add a word to `Capability` in `nvdata-script` only if none fits.
6. Teach the fake runtime in `nvengine-codemod/tests/host.rs` to call the function. Test the granted case and the refused case.
7. In `engine/`: `mise exec -- cargo nextest run -p nvengine-modsdk -p nvengine-codemod`, then `cargo clippy --workspace --all-targets`.

## Rules

- The interface and the SDK are GPL-3.0-only. Keep the licence notice at the top of the WIT file.
- A host function passes plain values. It never hands out a reference into the engine.
- A host function never returns game text or asset bytes without a permission that the player granted for exactly that.
- Nothing is granted by default.
- Do not add a sandbox runtime as part of this change. A runtime is a dependency change with the label `deps`.

## Done when

- The version test in `nvengine-modsdk` passes.
- Every promise in `nvengine-codemod/tests/host.rs` still holds.
- A mod without the permission gets `Trap::Denied` for the new function.

## Not available yet

- Not available yet: no real runtime is linked, so no mod runs in the engine. The host's rules are tested with a fake runtime.
