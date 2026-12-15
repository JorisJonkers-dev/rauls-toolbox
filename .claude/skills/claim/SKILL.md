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
3. Comment the claim: `gh issue comment <n> --body "/claim branch=<type>/<n>-<slug> agent=<id>"`.
4. Wait for the bot's reply. Work starts only after the reply. If the reply refuses the claim, pick another Task.
5. Create the worktree and branch: `cargo xtask agent new <slug> --base origin/main --issue <n> --paths '<glob>'`, with one `--paths` for each of the Task's Paths. It writes `.claim.json` with the issue number, branch and path globs.
6. Open a draft pull request with `Fixes #<n>` within two hours: `gh pr create --draft`.
7. Push at least once a day. Each push extends the expiry by 24 hours.

## Rules

- An agent holds one claim at a time. A person may hold three.
- A claim lasts 24 hours for an agent and 7 days for a person.
- Stay inside the Task's Paths. `cargo xtask claim-scope` in CI fails a pull request that leaves them, that links no Task, or whose author does not hold the claim.
- Write `Fixes #<n>` in the pull request body. That line is how CI finds the Task.
- Never @-mention people. Set `needs-owner` instead.

## Done when

- The bot's reply names you as the holder and gives an expiry.
- `.claim.json` in the worktree matches the Task's Paths.
- A draft pull request links the Task.

## Not available yet

- Not available yet: the claim bot (`claims.yml`) answers once the repository is on GitHub (phase 3).
