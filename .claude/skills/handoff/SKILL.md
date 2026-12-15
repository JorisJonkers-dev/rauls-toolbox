---
name: handoff
description: Leave a state note and release or keep a claim when a session ends, so that the next worker can continue without guessing.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Hand off

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

## When to use

- At the end of a session that holds a claim.
- When you are blocked and cannot finish the Task.

## Steps

1. Commit your work in progress with a sign-off and push it: `git commit -s`, then `git push origin <branch>`.
2. Write a state note with four parts: what is done, what is left, what you tried that did not work, and which checks pass now.
3. If you will not continue, release the claim with the note: `gh issue comment <n> --body "/release <note>"`.
4. If the session only ends and the Task stays yours, post the note with `/handoff`: `gh issue comment <n> --body "/handoff <note>"`. If commits cannot be pushed, also record the note in the worktree: `cargo xtask agent handoff "<note>"`. The stop hook asks for it.
5. If the block needs a decision, add the label: `gh issue edit <n> --add-label needs-owner`.
6. Remove the worktree when the claim is released: `cargo xtask agent rm <slug>`.

## Rules

- The note states facts. It does not say work is done unless the Task's Done-when commands pass.
- No acknowledgement comments. One note, not a thread.

## Done when

- Nothing is unpushed: `git status` is clean and `git log origin/<branch>..HEAD` is empty.
- The Task issue carries the state note.
- The claim is released, or its expiry is in the future.

## Not available yet

- Not available yet: `/release` and `/handoff` are answered by `claims.yml` once the repository is on GitHub (phase 3).
