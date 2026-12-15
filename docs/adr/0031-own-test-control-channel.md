# 0031: The engine test-control channel is our own protocol

- Status: Accepted
- Date: 2026-12-13
- Plan: sections 8.3 (nvdev table), 14

## Context

The lab must drive a running engine in tests: load a scene, step, read state, stop. Two ways
were open: Bevy's remote protocol (`bevy_remote`) or our own wire types in
`nvdev-testctl-proto`. Facts ([research note](../research/technical-decisions-2026-12-13.md), section 6):

- `bevy_remote` 0.20.1 implements the Bevy Remote Protocol: JSON-RPC 2.0, with an HTTP
  transport as a second plugin. Its methods inspect and alter the ECS world by component type
  path (`world.query`, `world.get_components`, `world.insert_components`).
- Component type paths are Rust paths. They change when a crate or a type is renamed and when
  Bevy changes its own types.

## Decision

The contract between the lab and the engine is `nvdev-testctl-proto`: versioned serde types
that name game-level operations. `nvengine-testctl` implements it behind the feature `testctl`.

- `bevy_remote` may be enabled in the same feature as a debugging aid for people. No test, no
  lab request and no scenario depends on it.
- Neither is compiled into a release build. A test asserts that the release feature set does
  not include `testctl`.

## Consequences

- Scenarios survive Bevy upgrades and internal renames.
- The channel can refuse by design what must not leave the engine (text and assets from game
  data), which a generic world query cannot.
- We write and version a small protocol ourselves.

## Alternatives considered

- `bevy_remote` as the contract: nothing to write, but scenarios would be tied to Rust type
  paths and to Bevy's release schedule, and any component could be read out.

## What would reopen this

Bevy offering stable, typed, access-controlled remote methods that cover stepping and scene
loading.
