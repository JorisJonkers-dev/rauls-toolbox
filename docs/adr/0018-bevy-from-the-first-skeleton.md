# 0018: The engine workspace depends on Bevy 0.20 from the first skeleton

- Status: Accepted; the part that was open (Bevy, or plain wgpu without Bevy) is closed by [0028](0028-bevy-is-the-engine-framework.md)
- Date: 2026-12-13
- Plan: decision 32; sections 6 and 8.4

## Context

The engine's framework is an open decision with Bevy 0.20 as the default. NVForever, openfnv
and NVRE use Bevy, so ports from them fit, and Mojave Native runs the stack on Apple silicon.
The first skeleton has only two stub engine crates. Adding Bevy now means a large lock file
and slower engine CI before any engine code exists.

## Decision

The engine workspace depends on Bevy 0.20 from the first skeleton.

## Consequences

- The two-workspace split of
  [0007](0007-one-monorepo-two-workspaces-one-lock-policy.md) is proven with real numbers from
  the start: the size of each lock file, and that no root crate resolves `bevy`.
- CI caching, the affected-crates logic and the build-cache bake-off are measured against a
  realistic engine build, not against stubs.
- Engine CI is slow from day one. Affected-only CI keeps that cost off changes that do not
  touch the engine or its dependencies.
- The 7-day registry cooldown applies to Bevy and its dependencies as well.
- This is not the framework decision. If plain wgpu is chosen later, the dependency is removed
  and the engine crates are stubs again.

## Alternatives considered

- **Bevy-free stub crates** until the first engine code. Rejected by the owner: the isolation
  would be untested until then.
- **No engine workspace yet.** Rejected: the dependency rules and the Bevy check need both
  workspaces.
