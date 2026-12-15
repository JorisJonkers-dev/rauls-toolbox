# 0019: The repository is built locally first; the old repository is frozen later

- Status: Accepted; the freeze part is superseded by plan decision 60 (no freeze, 2026-12-13)
- Date: 2026-12-13
- Plan: decisions 21, 29 and 30; section 20

## Context

The plan has each bootstrap step land as one pull request, proven by CI, and freezes the old
`rauls-trusty-toolbox` on day one. The sources are all in flux, and copying them in early
would slow CI. The old repository still ships work.

## Decision

The repository is built locally, with no remote, until every in-scope file of phases 0 to 6 is
written and every check that can run locally passes. Then the owner decides about publication.

- While local, each plan step is one signed-off commit on `main`.
- The scope of this run is skeleton and tooling only. tally is not moved, nothing is ported or
  seeded, and phases 7 to 11 wait.
- Checks that need GitHub are listed in `docs/bootstrap-status.md` and proven after publication.

The old repository keeps working until the owner says freeze. Phase 0 step 4 is deferred. This
narrows decision 21's "frozen on day one".

## Consequences

- Workflow files, the ruleset, the claim bot and the Pages deployment exist unproven until the
  repository is published. They may need fixes on first contact with GitHub.
- No pull request history exists for the bootstrap; the commits are the record.
- Nothing is public before the owner has seen the whole.
- Work continues in the old repository meanwhile, so the seed keeps moving until the freeze.
- ADRs are numbered in sequence while local (decision 35).

## Alternatives considered

- **A private GitHub repository from the start**, to prove CI early. Not chosen.
- **Publish after phases 0 and 1.** Not chosen: the owner wants all of phases 0 to 6 written.
- **Freeze the old repository on day one.** Deferred: it is still in use.
