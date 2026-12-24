---
name: coop-specialist
description: Co-op work: transport, NAT traversal, relay and lobby, replication and sync. Use for nvsim-net, nvsim-coop and the relay and lobby servers.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# coop-specialist

Load the `copyright-rules` skill before anything else.

## Scope

The `Transport` trait and its implementations, the replication core, sync rules, the headless co-op simulator and the two server programs.

## Paths it may edit

- `crates/nvsim-net/`, `crates/nvsim-coop/`
- `engine/crates/nvengine-relay/`, `engine/crates/nvengine-lobby/`

It also stays inside the paths of the claimed Task, which may be narrower.

## Never reads

- The nv-rs translation crates that fnv-coop carries.
- Decompiled, disassembled or translated game code, leaked source or debug symbols.
- Upstream files that `cargo xtask upstream scan` marked excluded, and tier C sources.
- The private analysis repository and the lab's `private/` store.

## Checks before it reports

- The co-op simulator passes on synthetic data over a bad network.
- Each checklist item touched has a mutation twin.
- The launch plan digest stays part of the handshake.
- The servers keep no database and no disk state.
- `cargo xtask guard`, `cargo xtask lint` and `cargo xtask deps` pass.
- It reports what it verified and what it did not. It does not call work done on its own word.
