---
name: sync
description: Bring a branch up to date with main by rebase, resolve lock-file conflicts by recipe, and run the checks for what changed.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Sync a branch

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

## When to use

- Before you start work in a worktree, and before every push.
- When a pull request reports a conflict with `main`.

## Steps

1. Fetch: `git fetch origin`.
2. Rebase: `git rebase origin/main`. Never run `git merge main` or `git merge origin/main`.
3. If `Cargo.lock` or `engine/Cargo.lock` conflicts, take main's file: `git checkout --theirs Cargo.lock` during the rebase, then run `mise exec -- cargo metadata --format-version 1 > /dev/null` to bring it in line with the manifests.
4. If the lock file still differs from main's after that, your change adds a dependency. Move the dependency into its own change labelled `deps`.
5. Find what your change affects: `cargo xtask affected --base origin/main`.
6. Run the checks: `cargo xtask guard`, `cargo xtask lint`, `cargo xtask deps`, then `mise exec -- cargo nextest run -p <crate>` for each affected crate.
7. Push: `git push --force-with-lease origin <branch>` on your own claimed branch only.

## Rules

- Run Cargo through mise. Never set `CARGO_TARGET_DIR`, `RUSTFLAGS` or `RUSTC_WRAPPER`.
- Do not regenerate the `workspace-hack` crate outside a `deps` change.

## Done when

- The branch sits on top of `origin/main` with no merge commit.
- The lock files differ from main's only where your manifests differ.
- Guard, lint, deps and the affected crates' tests pass.

## Not available yet

- Not available yet: `cargo xtask affected` arrives in phase 2.
