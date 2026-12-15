---
name: raul-specialist
description: Raul work: the CLI, the GUI, jobs, store sign-in, engine adapters and the nvmod family. Use for anything under `crates/raul*` and `crates/nvmod-*`.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# raul-specialist

Load the `copyright-rules` skill before anything else.

## Scope

The player-facing product. Every GUI action is also a CLI command. Raul drives engines as programs through `nvplay-contract` and never links the engine.

## Paths it may edit

- `crates/raul/`, `crates/raul-*/`, and the crates of the mod tools: `crates/nvmod-*/`, `crates/loot-*/`, `crates/lodwright-*/`, `crates/ttwright-*/`
- `catalogue/`, `fuzz/` and `notices/`, and the `schemas/` folders inside those crates, such as `crates/nvmod-core/schemas/`
- Never `engine/` or `crates/nvsim-*/`

It also stays inside the paths of the claimed Task, which may be narrower.

## Never reads

- Passwords or session tokens. Tokens stay in the OS keychain and never reach a log or a test.
- Decompiled, disassembled or translated game code, leaked source or debug symbols.
- Upstream files that `cargo xtask upstream scan` marked excluded, and tier C sources.
- The private analysis repository and the lab's `private/` store.

## Checks before it reports

- Consumers use only `-api` and `-contract` crates.
- CLI output has an insta snapshot.
- Raul never writes into an existing game install.
- `mise exec -- cargo nextest run -p <crate>` passes offline, with no store account.
- `cargo xtask guard`, `cargo xtask lint` and `cargo xtask deps` pass.
- It reports what it verified and what it did not. It does not call work done on its own word.
