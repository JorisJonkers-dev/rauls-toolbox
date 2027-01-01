# 0043: The repository may be public before the legal review, releases may not

- Status: Accepted; the owner chose this gate on 2026-12-13. The review is done since
  2027-01-01 and the gate is open; see
  [0063](0063-the-legal-review-is-done.md). The four firsts no longer wait for it. The
  repository variable named below was never used by a workflow and is not needed since
  0063.
- Date: 2026-12-13
- Plan: section 4; decision 55

## Context

The plan requires a lawyer's review "before the first public release". The owner wants the
repository public early, so that others can contribute. Those are two different moments, and
the plan does not say which one the review gates.

## Decision

The gate:

- **The repository may become public before the review.** At that point it holds rules,
  tooling, tests on synthetic data and original code. It holds no game data, no binary of ours,
  and no behaviour learned from analysis.
- **The review must be done before any of these:**
  1. the first release or pre-release with a binary, of Raul or of the engine;
  2. the first version of Raul that downloads game files or signs in to a store;
  3. the first approved analysis request (the register is at zero until then);
  4. the first published observation made through a script extender plugin.
- **What is reviewed:** the copyright rules in `LEGAL.md`; the research method, including
  observation through a script extender and the last-resort analysis process; the ownership
  check and what the project says about it; the store sign-in and download paths and the
  stores' terms; the wording about trademarks and affiliation; the mod SDK licence statement;
  the contributor sign-off.
- `release.yml` stays switched off by a repository variable that only the owner sets after the
  review. The checklist in [publication-checklist.md](../publication-checklist.md) carries the
  four gates.

## Consequences

- Contributors can start early.
- The riskiest steps are named and each waits for the review.
- Until the review, observation is limited to console and script probes and save comparison,
  which need no plugin of ours.

## Alternatives considered

- Review before the repository is public: safest, and it delays every outside contribution.
- Review only before the first engine release: leaves store sign-in and observation unreviewed
  while they are already in use.
