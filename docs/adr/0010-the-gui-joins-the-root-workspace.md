# 0010: The GUI joins the root workspace; the lock boundary moves to the engine

- Status: Superseded for the window by the amendment of 2026-12-25 to
  [0052](0052-raul-desktop-app-with-a-shared-web-front-end.md), which has the measurement: the
  window has its own workspace in `apps/raul-desktop/`. The rest stands
- Date: 2026-12-13
- Supersedes old ADR-0004 of `rauls-trusty-toolbox`
- Plan: decision 27; section 8.9

## Context

Old ADR-0004 kept the GUI and engine lock out of the CLI lock through a nested GUI workspace,
because the GUI linked an engine and pulled a heavy closure into every CLI build.

## Decision

Old ADR-0004 is superseded. The GUI crates join the root workspace. The lock boundary moves to
`engine/`, which is where Bevy lives.

The measurement old ADR-0004 asks for is done once, when the GUI crates exist here: the root
lock size and the CLI-only cold build time, with and without the GUI crates. The supersession
is confirmed or revisited on that result.

## Consequences

- Raul no longer links an engine ([0009](0009-raul-is-the-only-launcher-we-ship.md)), so the
  heavy closure is on the engine side.
- Affected-only CI does not compile GUI dependencies for a CLI change.
- One lock file fewer on the Raul side, so fewer lock conflicts.
- A CLI-only cold build on a developer's machine does resolve the GUI's dependencies in the
  lock, though it does not compile them.
- `raul-gui` is the one recorded exemption that may resolve `wgpu` in the root workspace.

## Alternatives considered

- **Keep the nested GUI workspace.** Rejected: a third lock file, against the lock policy of
  [0007](0007-one-monorepo-two-workspaces-one-lock-policy.md).
- **Put the GUI in the engine workspace.** Rejected: the GUI would share a lock with Bevy.
