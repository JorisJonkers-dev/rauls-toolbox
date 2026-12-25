---
name: claim
description: Claim a Task before starting work, so that two workers never take the same one. Required for everyone, people and agents.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Claim a Task

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

## When to use

- You are about to start work on an issue, as an agent or for a person. Everyone must hold a claim before changing anything.
- Exception: a fix of at most 25 changed lines in one area that adds no file. It needs no Task; its pull request carries the label `no-task`.

## Steps

1. Pick a Task whose Lane is `agent`, with no open blockers and no live claim: `gh issue list --label good-first-task --state open` or the Project's table by Area.
2. Read the Task form: Goal, Area, Paths, Done when, Blocked by, Sources and provenance, Out of scope.
3. Look before you claim: `cargo xtask claim overlap <n>` says whether its Paths meet those of a live claim or the files of an open pull request, and exits 1 when they do. Name all Tasks that will be worked on at the same time: `cargo xtask claim overlap <n> <m>`. `cargo xtask claim list` shows who holds what.
4. Run `cargo xtask claim <n> --agent <id>` (leave out `--agent` for a person; `--type` sets the branch type, default `feat`). It posts `/claim branch=<type>/<n>-<slug> agent=<id>`, waits for the bot's reaction to that comment, and on a thumbs up creates the worktree with `.claim.json` (the issue number, branch and the Task's Paths, read from the issue).
5. On a refusal the command prints the bot's reason and exits non-zero. Work starts only after the thumbs up. Pick another Task, or wait. The bot also refuses a claim whose Paths overlap those of another live claim and names that issue.
6. The worktree is `worktrees/<repo>/<name>` next to the clone; the command prints its path. Work only there. Without `.claim.json` (and without the `no-task` mark from `cargo xtask agent new <name> --no-task`, for a fix of at most 25 lines in one area with no new file) the write hook refuses every edit.
7. Open a draft pull request with `Fixes #<n>` within two hours: `gh pr create --draft`.
8. Push at least once a day. Each push extends the expiry by 24 hours.

## Rules

- Before you file an issue, run `cargo xtask claim duplicates <words of its title>`, and use the issue that is there already.
- Two Tasks that each add a numbered file (an ADR, a spec) get their numbers when they are filed, in their Paths. Otherwise both take the next free one.
- Whoever starts workers (a person or an orchestrating session) opens and claims one Task per worker first, then hands each worker its worktree. A worker never claims for another and never posts `/claim` itself when it was handed a worktree.
- The git `pre-commit` hook refuses a commit on a branch other than the claim's, and one with a file outside the Paths. The `pre-push` hook asks GitHub whether the claim is still live and refuses the push when it is not. With no network it refuses too; only the owner sets `RAUL_ALLOW_OFFLINE_PUSH=1` to push anyway.
- An agent holds one claim at a time. A person may hold three.
- A claim lasts 24 hours for an agent and 7 days for a person.
- Stay inside the Task's Paths. `cargo xtask claim-scope` in CI fails a pull request that leaves them, that links no Task, or whose author does not hold the claim.
- To widen the Paths of a claimed Task: ask `cargo xtask claim overlap <n> --with <path>…` first, and go on only when nothing meets. Then edit the Task, comment `/release`, wait for the bot's reaction, comment `/claim` again with the same branch and agent id, then change `paths` in `.claim.json`. The bot refuses a second `/claim` while the first is live, and it compares Paths only when it answers a claim.
- Write `Fixes #<n>` in the pull request body. That line is how CI finds the Task.
- Never @-mention people. Set `needs-owner` instead.

## Done when

- The bot's reply names you as the holder and gives an expiry.
- `.claim.json` in the worktree matches the Task's Paths.
- A draft pull request links the Task.
