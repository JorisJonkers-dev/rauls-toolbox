---
name: release
description: Weekly stewardship: ledger health, stale claims and the release pull request. For the steward role.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Release and stewardship

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

Role: steward.

## When to use

- On the weekly round.
- Before a release pull request is merged by the owner.

## Steps

1. Check the ledger: `cargo xtask ledger status`. List pieces whose upstream has moved and pieces that drifted.
2. List stale claims from the Project's "Stale claims" view: `gh issue list --search "claim expired"`.
3. Check `main`: `gh run list --branch main --limit 10`. Report a red run in the digest.
4. Read the release pull request that release-please opened: `gh pr list --label "autorelease: pending"`.
5. Check its notes against the merged titles. Fix a wrong line by correcting the pull request title it came from, not by editing a changelog.
6. Leave one status comment on the release pull request and edit it on later rounds. Set `needs-owner` when it is ready.

## Rules

- The owner merges release pull requests and nothing else publishes.
- No bot or agent pushes to `main`.
- A release contains no game content and no frames.

## Done when

- The digest names every drifted ledger entry and every stale claim.
- The release pull request's notes match the merged changes.
- Nothing was merged, tagged or published by you.

## Not available yet

- Not available yet: `cargo xtask ledger status` arrives in phase 6; release-please arrives in phase 2.
