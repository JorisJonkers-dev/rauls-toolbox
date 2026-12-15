---
name: fix-issue
description: Fix one Bug or audit finding: reproduce it with a failing test, fix it in one area, and prove it.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Fix an issue

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

## When to use

- You hold a claim on a Bug, or on a finding filed by an audit.
- A person fixing a small bug may use the same steps without a claim.

## Steps

1. Read the issue and its linked runs. Restate the fault in one sentence before you touch code.
2. Reproduce it with a test at the lowest test level that shows it. The test fails now.
3. If you cannot reproduce it, say so on the issue with what you tried, and stop.
4. Fix the cause in one area. If the cause sits in another area, hand the issue back with a note and do not reach across.
5. Run `cargo xtask guard`, `cargo xtask lint`, `cargo xtask deps` and `mise exec -- cargo nextest run -p <crate>`.
6. Open the pull request with `Fixes #<n>` and the test's before and after result.

## Rules

- A parity difference is fixed from the diff and the spec. Never from the original program's code.
- If the fix needs behaviour that no spec describes, the next step is a spec, not code.

## Done when

- The new test failed before the fix and passes after it.
- The change stays inside the Task's Paths and one area.
- No golden, tolerance, comparator or baseline was changed to make a check pass.
