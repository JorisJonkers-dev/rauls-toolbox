---
name: audit-parity
description: Audit parity: scenarios without recordings, systems without scenarios, and score trends across the whole repository and file what is wrong as issues. Run on request or on a schedule.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Audit parity

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

## When to use

- The owner or the steward asks for an audit.
- Before a release, for this domain.

## Steps

1. Query trends: `cargo xtask lab history query --metric parity`.
2. List scenarios under `registry/scenarios/` and compare with the lab's list: `cargo xtask lab queue status` and `cargo xtask lab parity next`.
3. List `nvsim` crates that have a spec but no scenario.
4. Search for an existing issue before filing: `gh issue list --search <key>`.
5. File one issue per finding with the path, the rule or check it breaks, and the command that shows it. Fix nothing in the audit itself.

## Rules

- An audit reports. Fixes go through `fix-issue` with a claim.
- Never @-mention people. Set `needs-owner` where a decision is needed.

## Done when

- The summary gives a score per system and names every system without a scenario.
- No holdout detail appears in the summary.
- Every finding has one issue, and no issue repeats an open one.
- The audit changed no file.

## Not available yet

- Not available yet: jobs, logs and history of the lab arrive in phase 9; parity tools in phase 10.
