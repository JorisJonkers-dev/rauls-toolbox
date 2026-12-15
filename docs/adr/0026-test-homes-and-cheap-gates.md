# 0026: Test homes, standard libraries and cheap gates

- Status: Accepted
- Date: 2026-12-13
- Plan: section 10, decision 42

## Context

The plan names test levels T0 to T4 and several practices, but not where T1 and T2 tests live,
which libraries are standard, or what CI enforces. Without that, each contributor and each
agent decides anew, and cross-crate tests pile up in product crates.

## Decision

- T0 in the file under test. T1 in the crate's `tests/`, public API and family testkit only.
  T2 in two test-only crates: `dev/nvdev-systest` and `engine/app/nvengine-systest`.
- Standard libraries: proptest, insta, cargo-fuzz, cargo-mutants. No mocking framework: fakes
  behind traits.
- `cargo xtask lint` enforces three cheap rules: every crate has a test or a stated reason;
  every crate marked `parser = true` has a fuzz target; game-data tests and game-data files go
  together.
- Coverage and mutation results are reported nightly and gate nothing. A per-crate ratchet on
  surviving mutants comes when crates have real code.
- The guide is [testing.md](../testing.md).

## Consequences

- Two more crates, with no product code.
- No third lock file: both systest crates are members of the existing workspaces.
- The rules are objective, so an agent can satisfy them without judgement; quality beyond
  them is review's job.

## Alternatives considered

- A coverage floor on pull requests: objective, but it invites tests written for the number
  and slows pull requests.
- T2 tests in the highest product crate they touch: wide dev-dependencies in product crates.
- A third workspace for tests: breaks the two-lock rule.
