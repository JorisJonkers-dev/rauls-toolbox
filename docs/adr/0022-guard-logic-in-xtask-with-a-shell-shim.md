# 0022: Guard logic lives in `cargo xtask guard`; the git hook is a shell shim

- Status: Accepted
- Date: 2026-12-13
- Plan: decision 38; rule 1; section 17.2

## Context

The game-data guard refuses game file types by extension and magic bytes, oversized files, and
every image that is not on the allow-list. It must run in three places: as a pre-commit hook,
in CI, and from agent hooks. It must work on a fresh clone and on Windows. Rules that exist in
two implementations drift apart.

## Decision

The guard's logic lives in the `xtask` crate, as `cargo xtask guard`, with unit tests in Rust.

The git hook is a small shell shim. It calls the built `xtask` binary, or `cargo run -p xtask`
when that is missing, and then chains to any hook the developer already has, so a personal or
machine-wide hook keeps running.

CI and the agent hooks call the same command.

## Consequences

- One implementation, tested, the same on every platform and in every place.
- The first commit on a fresh clone compiles `xtask`, which takes a while. Later commits use
  the built binary.
- `xtask` must stay small and quick to build, with few dependencies.
- The hook is client-side and can be skipped. CI is the real enforcement.
- A developer whose git already uses a hooks path outside the repository needs the shim wired
  into that chain; `cargo xtask dev setup` handles the installation.

## Alternatives considered

- **A standalone shell script.** Rejected: hard to test, weak on Windows, and magic-byte checks
  are awkward in shell.
- **Shell for the cheap checks and Rust for the rest.** Rejected: two implementations to keep
  in step.
