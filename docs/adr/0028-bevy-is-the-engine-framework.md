# 0028: Bevy is the engine framework

- Status: Accepted
- Date: 2026-12-13
- Plan: section 6; closes the open part of [0018](0018-bevy-from-the-first-skeleton.md)

## Context

ADR 0018 put Bevy 0.20 into the engine workspace and left open whether the engine should use
plain wgpu instead. Facts checked on 2026-12-13 ([research note](../research/technical-decisions-2026-12-13.md), section 1):

- Bevy 0.20.1 was published on 2026-10-28; 0.20.0 on 2026-10-08. Its minimum Rust is 1.97.1,
  below the pinned 1.100.1.
- Bevy's release process describes development cycles of about three months.
- `bevy_render` 0.20.1 requires wgpu `^30`. The newest wgpu is 31.0.1 (2026-12-05). Bevy is one
  wgpu major behind, by eight days.
- With `default-features = false`, the engine skeleton builds and its tests run an `App`
  with no window and no GPU.
- The plan records that NVForever, openfnv and NVRE use Bevy and that Mojave Native runs the
  stack on Apple silicon. Their exact Bevy versions were not read again for this ADR.

## Decision

Bevy stays. The engine is built on Bevy's ECS, scheduling, asset system and wgpu renderer.

- Only `nvengine-*` crates link Bevy (`cargo xtask deps` checks it). Simulation stays in
  `nvsim-*`, with no Bevy.
- Bevy is taken with `default-features = false`; each engine crate enables what it uses.
- A new Bevy minor is adopted within one release cycle, in a pull request labelled `deps`.
- The renderer uses Bevy's render graph. Where the original look needs it, `nvengine-render`
  adds its own render nodes and materials; it does not replace Bevy's renderer wholesale.

## Consequences

- An upgrade about every three months, with breaking changes. The cost falls on
  `engine/` only, because simulation and data crates do not link Bevy.
- wgpu features arrive one Bevy release late.
- Ports from the Bevy-based seeds fit without a rewrite of their plumbing.

## Alternatives considered

- Plain wgpu with winit and our own ECS glue: full control and no upgrade treadmill, but
  every seed's plumbing would be rewritten, and scheduling, assets, input, UI and headless
  running would be ours to build.
- Another engine framework: no seed uses one.

## What would reopen this

Two Bevy minors in a row that the engine cannot adopt within a cycle, or a renderer need
that Bevy's render graph cannot meet and that is shown by a failing spike.
