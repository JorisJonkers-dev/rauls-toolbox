---
name: provenance-check
description: Review a pull request against the copyright rules: the port report against the diff, the ledger, the notices and the tags. For the reviewer role.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Provenance check

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

Role: reviewer.

## When to use

- On every pull request, as part of review.
- Before the owner merges an Import pull request.

## Steps

1. Read the diff: `gh pr diff <n>`.
2. Run the hard limits locally on the branch: `cargo xtask guard`, `cargo xtask ledger check`, `cargo xtask lint`.
3. For each new or changed file under a ported crate, find its ledger entry and compare `kind`, `upstream_commit` and `home` with the diff.
4. Check that licence notices came along and that the `license` field fits the source's tier.
5. For a tier B piece, read it for anything derived from the game: tables of game values, names that look like decompiler output, comments that cite the original program. Write the reviewer's note or refuse.
6. Check that every new behaviour claim in `specs/` and in comments carries a tag.
7. Post one review with `gh pr review <n>`: approve, or request changes with the rule number for each finding.

## Rules

- You are a different agent from the author, and where possible a model from another lab.
- You never merge. Agents never merge engine changes.
- When unsure, request changes and set `needs-owner`. A wrong refusal costs a day. A wrong approval may cost the project.

## Done when

- Every finding cites a rule number from LEGAL.md.
- The port report and the diff agree, or the review requests changes.
- You did not open an excluded upstream file to check a claim.

## Not available yet

- Not available yet: `cargo xtask ledger check` arrives in phase 6.
