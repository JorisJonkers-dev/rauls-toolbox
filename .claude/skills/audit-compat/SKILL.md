---
name: audit-compat
description: Audit mod compatibility: verdicts per mod list and missing extender functions across the whole repository and file what is wrong as issues. Run on request or on a schedule.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Audit compatibility

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

## When to use

- The owner or the steward asks for an audit.
- Before a release, for this domain.

## Steps

1. Run `raul compat static <list>` for each list in the compatibility corpus.
2. Collect missing extender functions and group them by extender.
3. Compare the verdicts with the previous audit.
4. Search for an existing issue before filing: `gh issue list --search <key>`.
5. File one issue per finding with the path, the rule or check it breaks, and the command that shows it. Fix nothing in the audit itself.

## Rules

- An audit reports. Fixes go through `fix-issue` with a claim.
- Never @-mention people. Set `needs-owner` where a decision is needed.

## Done when

- The summary gives a verdict per list and the count of missing functions per extender.
- No mod file or mod text is attached anywhere.
- Every finding has one issue, and no issue repeats an open one.
- The audit changed no file.

## Not available yet

- Not available yet: `raul compat` arrives in phase 7.
