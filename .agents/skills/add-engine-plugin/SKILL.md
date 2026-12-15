---
name: add-engine-plugin
description: Add an engine crate, or a plugin to one, so that it joins the engine through one plugin group. Use when a Task adds client-side behaviour such as rendering, UI, audio or input.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Add an engine plugin

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

Role: builder.

## When to use

- You hold a claim on a Task in an `engine-*` area.
- The behaviour needs Bevy, a window, a GPU or a device. If it does not, it belongs in an `nvsim` crate: use `implement-system`.

## Steps

1. Read section 3 of [docs/extension-points.md](../../../docs/extension-points.md).
2. Find the crate from section 8.3 of `docs/PLAN.md`. Create it only if this change brings its first caller: `engine/<group>/nvengine-<name>/` with `Cargo.toml`, `README.md` and `src/lib.rs` that starts with `#![forbid(unsafe_code)]`.
3. Write the test first: an `App` with only this crate's plugin group, one `update`, then assert on the crate's resources.
4. Write the plugin. State goes in resources and components the crate owns.
5. Export exactly one `PluginGroup` from the crate and add every plugin of the crate to it.
6. For a new crate, add one `.add_group(<Name>Plugins)` line to `EnginePlugins` in `engine/crates/nvengine-app/src/lib.rs`.
7. Add a test to `engine/crates/nvengine-systest/tests/` only if it needs the whole plugin list. Say in a comment what no lower level could show.
8. In `engine/`: `cargo fmt --check`, `cargo clippy --workspace --all-targets`, `mise exec -- cargo nextest run --workspace`.
9. At the root: `cargo xtask guard`, `cargo xtask lint`, `cargo xtask deps`, `cargo xtask sync-workspace --check`.

## Rules

- `nvengine-app` lists plugin groups and nothing else.
- An engine crate depends on `nvbase`, `nvdata`, `nvplay` and `nvsim` only. Never on `nvmod`, `raul` or a tool.
- A new dependency goes in its own pull request with the label `deps`.
- A graphics addition is a setting and starts off.
- No frame rendered from game data leaves the machine.

## Done when

- The crate's tests pass headless, with no window and no game files.
- `cargo xtask deps` passes.
- The engine starts with the group in `EnginePlugins`.
