---
name: parity-loop
description: Replay a recording in the engine, diff it against the original game, and file the differences. For the observer role.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Parity loop

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

Role: observer.

## When to use

- On the nightly round on a machine that has the game.
- After a change to a system that has parity scenarios.

## Steps

1. Ask for the work list: `cargo xtask lab parity next`.
2. Replay a scenario: `cargo xtask lab parity replay <scenario>`, then `cargo xtask lab job wait <job_id>`.
3. Diff: `cargo xtask lab parity diff <run_id>`. It returns scores, the engine's value and the delta. Holdout details are hidden.
4. For each difference above tolerance, search for an existing issue with `gh issue list --search <scenario>`.
5. File a new Bug only when none exists. Give the scenario id, the step, the score and the delta. Attach nothing.
6. Do not change goldens, tolerances, comparators or baselines. If one looks wrong, set `needs-owner`.

## Rules

- A score is evidence. Your own reading of a frame is not.
- A fix is never tuned to a holdout. If a holdout fails, report that it fails and nothing more.

## Done when

- Every scenario on the work list has a run with a verdict.
- Every new difference has exactly one issue.
- No recording, frame or oracle file appears in any issue.

## Not available yet

- Not available yet: `cargo xtask lab parity` arrives in phase 10.
