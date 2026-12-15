# 0015: Agent attribution is allowed and optional

- Status: Accepted
- Date: 2026-12-13
- Plan: decision 24; section 17.2

## Context

The owner's other repositories carry "Agent Attribution Guard" style checks and hooks that
refuse commits naming an agent. This repository invites outside contributors, who use agents
in their own way and whose tools add trailers by default.

## Decision

Anyone may use agents. Attribution trailers such as `Co-authored-by` are allowed and optional.
No hook, git hook or CI job requires, adds or strips them. The old attribution checks are not
seeded.

Every commit carries a DCO sign-off. The sign-off is a contributor's statement about the right
to submit the change and about the copyright rules. It is not an attribution check, and no
check reads agent trailers.

## Consequences

- A contributor's default tool settings do not make their pull request fail.
- The history will show a mix of commits with and without agent trailers.
- Responsibility stays with the person who signs off, whatever wrote the change.
- A developer's own machine may still have a personal hook that refuses such trailers. That is
  the developer's choice and is not part of this repository.

## Alternatives considered

- **Forbid agent trailers**, as the old repositories do. Rejected by decision 24.
- **Require a trailer when an agent was used.** Rejected: it cannot be checked.
