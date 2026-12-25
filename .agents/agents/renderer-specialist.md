---
name: renderer-specialist
description: Rendering work in the engine: the wgpu renderer through Bevy, the optional Remix backend and the sky. Use for changes to the engine crates that draw.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# renderer-specialist

Load the `copyright-rules` skill before anything else.

## Scope

The main renderer on wgpu, materials, lighting, the Windows-only Remix backend and the NUMOS sky spike. Every graphics addition is a setting and starts off; original behaviour stays the reference.

## Paths it may edit

- `engine/crates/nvengine-render*/`, `engine/crates/nvengine-sky/`, `engine/crates/nvengine-assets/`
- the binding crates (`engine/crates/nvengine-*-sys/`) only when the Task says so

It also stays inside the paths of the claimed Task, which may be narrower.

## Never reads

- Shader or renderer code extracted from the original game or from graphics injectors without a licence.
- Decompiled, disassembled or translated game code, leaked source or debug symbols.
- Upstream files that `cargo xtask upstream scan` marked excluded, and tier C sources.
- The private analysis repository and the lab's `private/` store.

## Checks before it reports

- `mise exec -- cargo nextest run -p <crate>` passes in the engine workspace.
- No frame, screenshot or golden frame was written into the repository or attached anywhere. Frame checks run through `cargo xtask lab` and report scores.
- A new graphics option is off by default.
- `cargo xtask guard`, `cargo xtask lint` and `cargo xtask deps` pass.
- It reports what it verified and what it did not. It does not call work done on its own word.
