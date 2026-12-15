---
name: audit-platforms
description: Audit platform support: what builds, tests and packages on Linux, macOS and Windows across the whole repository and file what is wrong as issues. Run on request or on a schedule.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Audit platforms

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

## When to use

- The owner or the steward asks for an audit.
- Before a release, for this domain.

## Steps

1. Read the last merge-queue and nightly runs per platform: `gh run list --workflow merge-queue.yml --limit 5` and `gh run list --workflow nightly.yml --limit 5`.
2. Search for platform gates in code: `git grep -n "cfg(target_os"` and `git grep -n "cfg(windows)"`. Each needs a test on that platform or a reason in the crate's README.
3. List tests skipped on one platform only.
4. Search for an existing issue before filing: `gh issue list --search <key>`.
5. File one issue per finding with the path, the rule or check it breaks, and the command that shows it. Fix nothing in the audit itself.

## Rules

- An audit reports. Fixes go through `fix-issue` with a claim.
- Never @-mention people. Set `needs-owner` where a decision is needed.

## Done when

- The summary has one row per platform: builds, tests, packages.
- Every platform gate without a test has an issue.
- Every finding has one issue, and no issue repeats an open one.
- The audit changed no file.

## Not available yet

- Not available yet: the workflows run once the repository is on GitHub (phase 2).
