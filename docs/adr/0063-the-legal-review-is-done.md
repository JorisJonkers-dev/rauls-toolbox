# 0063: The legal review is done, the gate of ADR 0043 is open

- Status: Accepted; the owner decided this on 2027-01-01
- Date: 2027-01-01
- Plan: section 4; decision 55. Closes the open part of
  [0043](0043-the-repository-may-be-public-before-the-legal-review.md) and of
  [0002](0002-clean-room-engine-with-two-sides.md) and
  [0006](0006-the-engine-starts-only-after-an-ownership-check.md).

## Context

ADR 0043 lets the repository be public before the legal review and gates four firsts on it:
the first binary release, the first version that downloads game files or signs in to a store,
the first approved analysis request, and the first published observation made through a script
extender plugin. The review itself was tracked in
[#51](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/51).

## Decision

The owner decided on 2027-01-01 that the legal review is done: the project as it is set up now
is sufficient, and the rule against direct ports is sufficient. The gate of ADR 0043 is open;
nothing waits for a legal review any more.

Two things do not change with this:

- The copyright rules of `LEGAL.md` stand as they are, word for word.
- Every analysis request still needs the owner's own written approval, one question at a
  time (rule 7). An open gate is not an approval.

## Consequences

- The four firsts of ADR 0043 no longer wait for a review. `release.yml` keeps a
  release pull request open, which is merged only on the owner's word; a binary also waits for
  the owner's test of a local build. No workflow reads a release variable.
- The closed kits of the upscalers of NVIDIA and Intel stay as decided in P50: not built.
- The living documents say that the review is done; the records of earlier decisions keep
  their text, and some carry a line at their status. Where an older record says that something
  goes to the legal review or needs one, such as [0001](0001-founding-decisions.md) (decision
  16), 0027, 0045 and 0053, this record answers it.

## Alternatives considered

- **Another review before each release.** Rejected: the owner found the setup sufficient, and
  each analysis request already has its own approval step.
- **Read the decision as an approval of analysis.** Rejected: rule 7 keeps its per-request
  approval, so the register can still go to zero.
