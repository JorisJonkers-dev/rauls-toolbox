# 0023: No `build-dir` template in the Cargo configuration

- Status: Accepted
- Date: 2026-12-13
- Plan: section 12.3, amended

## Context

The plan put a `build-dir` template in `.cargo/config.toml`, as a fallback that gives every
worktree its own intermediate build files when mbx is not in use.

The bake-off of 2026-12-13 measured it ([parallel-development.md](../parallel-development.md)).
With the template set, mbx looked nothing up and a second worktree took 30.9 s, slower than
plain Cargo at 21.4 s. Without it, the same build took 6.5 s. The template also left about
270 MB per removed worktree under `~/.cargo/build/`, which nothing collects.

## Decision

The committed Cargo configuration sets no `build-dir`.

## Consequences

- mbx shares compiled dependencies between worktrees.
- Without mbx, each worktree still has its own `target/` folder, so parallel builds do not wait
  on one lock. Nothing is lost.
- Nobody sets `build-dir` or `CARGO_TARGET_DIR` locally either; `AGENTS.md` says so.

## Alternatives considered

- Keep the template and switch it off only where mbx runs: two configurations to explain, and
  the leftover folders stay a problem.
