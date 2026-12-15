# 0051: Tests run without retries, with one named exception

- Status: Accepted
- Date: 2026-12-14
- Related: [docs/testing.md](../testing.md), [ADR 0026](0026-test-homes-and-cheap-gates.md),
  [docs/research/test-build-cost-2026-12-14.md](../research/test-build-cost-2026-12-14.md)

## Context

The four repositories the monorepo was seeded from (loot-rs, lodwright-rs, ttwright-rs, nvmod-rs)
and tally wrote the same test rule in their agent instructions: each test checks one behaviour
and is named as that behaviour; tests run with no retries; a flaky test is fixed, or quarantined
with an issue for at most 14 days. Their nextest configuration checked the middle part
(`retries = 0`, `flaky-result = "fail"`). Here the configuration has one retry, for one test
that writes two thousand files and times their listing against a ten second bound: under a
whole workspace of tests running at once the listing can take longer although nothing is wrong.

## Decision

- Tests run without retries. The one exception is the override for
  `two_thousand_archives_list_quickly_without_hashing` in `.config/nextest.toml`: one retry, kept
  because the failure is load and not a defect, and named here so that it is a decision.
- Any other `retries` in an override needs a comment above it that starts with `Retries:`,
  a date and the reason, and either is at most 14 days old or names a record (this one or
  another file under `docs/adr/`, or an issue as `#<number>`). `cargo xtask lint` checks it.
- A flaky test is fixed, or quarantined with `#[ignore = "<reason>, #<issue>"]` for at most 14
  days. Every `#[ignore]` has a reason string; `cargo xtask lint` counts them.
- One behaviour per test stays a review rule. It cannot be checked by a program.

## Consequences

- A second retry is a pull request that edits this record or names a new one.
- The 14 days of a quarantine are not checked by a program: the reason carries the issue.

## Alternatives considered

- No retry at all: the load-sensitive test would fail pull requests that did nothing wrong.
- Raise the bound of that test: its bound is the thing it checks.
