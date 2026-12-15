---
name: audit-imports
description: Audit imports: how far each source has moved and which Import issues are stale across the whole repository and file what is wrong as issues. Run on request or on a schedule.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Audit imports

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

## When to use

- The owner or the steward asks for an audit.
- Before a release, for this domain.

## Steps

1. Run `cargo xtask upstream fetch <source>` and `cargo xtask upstream diff <source>` for each source.
2. List open Import issues: `gh issue list --search "type:Import" --state open`.
3. Mark Import issues whose upstream commit is no longer the newest.
4. Search for an existing issue before filing: `gh issue list --search <key>`.
5. File one issue per finding with the path, the rule or check it breaks, and the command that shows it. Fix nothing in the audit itself.

## Rules

- An audit reports. Fixes go through `fix-issue` with a claim.
- Never @-mention people. Set `needs-owner` where a decision is needed.

## Done when

- Every source in `ports/sources.toml` has a line in the summary: commits behind, open Import issues.
- Every finding has one issue, and no issue repeats an open one.
- The audit changed no file.

## Not available yet

- Not available yet: `cargo xtask upstream` arrives in phase 6.
