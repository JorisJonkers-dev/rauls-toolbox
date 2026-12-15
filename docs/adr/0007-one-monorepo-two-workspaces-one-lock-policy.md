# 0007: One monorepo, two Cargo workspaces, one lock policy

- Status: Accepted, with an open part (confirm against the churn research's "one lock")
- Date: 2026-12-13
- Plan: decisions 11 and 33; sections 8.4 and 11

## Context

Raul and the engine are separate products that share format, contract and simulation crates.
The engine links Bevy, whose dependency closure is large: NVForever has 627 packages in its
root lock and 906 in its engine lock; the old toolbox has 394 in its root lock and 795 in its
nested GUI lock. The owner's repositories also show how often lock files conflict: 18% to 44%
of merged units touched one.

## Decision

Both products live in one repository, as the default. `josh` keeps a later split possible.

There are two Cargo workspaces:

- the **root** workspace holds every Bevy-free crate (`crates/`, `tools/`, `dev/`, `xtask/`)
  with `Cargo.lock`;
- the **engine** workspace under `engine/` holds the `nvengine-*` crates with
  `engine/Cargo.lock`, and path-depends on root crates.

One policy governs both lock files. No third lock file is allowed. Only Renovate (weekly,
grouped) and pull requests labelled `deps` may change a lock. CI fails any other pull request
whose lock diff is not explained by its `Cargo.toml` diff. A dependency is added in its own
small pull request.

cargo-hakari keeps a `workspace-hack` crate in the root workspace from day one, regenerated
only in `deps` pull requests and verified in CI.

## Consequences

- Format, simulation and manager crates and their CI never compile Bevy.
- `[workspace.dependencies]` and lints are not shared between workspaces.
  `cargo xtask sync-workspace --check` compares them in CI.
- cargo-deny runs twice, and target folders are separate.
- `cargo xtask affected` walks reverse dependencies in both workspaces, because a root change
  can break the engine.
- One `rust-toolchain.toml` serves both. Bevy sets the floor.
- Root `Cargo.toml` uses member globs, so adding a crate edits no existing file.
- `workspace-hack` is a generated file in the tree. With only stub crates it unifies little at
  first; it is there so that affected-only CI runs share cache entries once real dependencies
  arrive.

## Alternatives considered

- **One workspace, one lock**, as the churn research advised. Rejected for now: every root crate
  would resolve against Bevy's closure. This stays listed as an open decision.
- **Separate repositories.** Rejected: shared crates would need releases or submodules.
- **hakari later.** Rejected by decision 33.
- **Bazel, Buck2 or similar.** Rejected: a second build graph every agent would have to know.
