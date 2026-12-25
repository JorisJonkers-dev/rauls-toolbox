---
name: fix-issue
description: Fix one Bug or audit finding: reproduce it with a failing test, fix it in one area, and prove it.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Fix an issue

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

## When to use

- You want to fix a Bug that somebody reported, or a finding filed by an audit.

## Steps

1. Read the issue and its linked runs. Restate the fault in one sentence before you touch code.
2. Get the Task for the fix. A Bug has no Area, Lane or Paths, because the person who reports it cannot know them, so the bot refuses a claim on it.
   - Look for a Task that names the Bug already: `gh issue list --state open --search '"#<n>" in:body'`. Use it when there is one.
   - Otherwise find the area and the files that hold the fault, by reading only. Then file a Task with the Task form (`.github/ISSUE_TEMPLATE/task.yml`): the goal names the Bug as `#<n>`, the Lane is `agent`, and the Paths hold the fix and its test.
   - A fix of at most 25 lines in one area with no new file needs no Task and no claim. Its pull request carries the label `no-task` and links the Bug alone, with `Fixes #<bug>`. Skip step 3. When the fix grows past those limits, stop and file the Task then.
3. Claim the Task, not the Bug, with the `claim` skill. Write no code before the thumbs up.
4. Reproduce the fault with a test at the lowest test level that shows it. The test fails now.
5. If you cannot reproduce it, say so on the Bug with what you tried, release the claim, close the Task and stop.
6. Fix the cause in one area. If the cause sits in another area, say so on the Bug, release the claim and change the Task or file another one. Do not reach across.
7. Run `cargo xtask guard`, `cargo xtask lint`, `cargo xtask deps` and `mise exec -- cargo nextest run -p <crate>`.
8. Open the pull request. The first line that links an issue is `Fixes #<task>`, because CI reads the claim and the Paths there. `Fixes #<bug>` stands below it, so the merge closes both. Add the test's result before and after the fix.

## Rules

- A parity difference is fixed from the diff and the spec. Never from the original program's code.
- If the fix needs behaviour that no spec describes, the next step is a spec, not code.

## Done when

- The new test failed before the fix and passes after it.
- The change stays inside the Task's Paths and one area.
- The pull request closes the Task and the Bug.
- No golden, tolerance, comparator or baseline was changed to make a check pass.
