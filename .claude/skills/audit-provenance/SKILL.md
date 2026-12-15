---
name: audit-provenance
description: Audit provenance: ledger entries, notices, markers and tags across the whole repository and file what is wrong as issues. Run on request or on a schedule.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Audit provenance

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

## When to use

- The owner or the steward asks for an audit.
- Before a release, for this domain.

## Steps

1. Run `cargo xtask ledger check` and `cargo xtask ledger status`.
2. Run `cargo xtask guard` (no flag checks every tracked file) over the whole tree, not only the staged change.
3. Run `cargo xtask lint` for SPDX headers and untagged spec claims.
4. Sample ten ledger entries and compare each with its file by hand: kind, notices, licence.
5. Search for an existing issue before filing: `gh issue list --search <key>`.
6. File one issue per finding with the path, the rule or check it breaks, and the command that shows it. Fix nothing in the audit itself.

## Rules

- An audit reports. Fixes go through `fix-issue` with a claim.
- Never @-mention people. Set `needs-owner` where a decision is needed.

## Done when

- The three commands' results are recorded in the audit summary.
- Every finding has one issue, and no issue repeats an open one.
- The audit changed no file.

## Not available yet

- Not available yet: `cargo xtask ledger` arrives in phase 6.
