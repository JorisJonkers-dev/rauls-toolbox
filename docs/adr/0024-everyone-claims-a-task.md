# 0024: Everyone claims a Task

- Status: Accepted
- Date: 2026-12-13
- Plan: decision 37, section 16.3; supersedes the claim part of [0021](0021-light-path-for-people-claims-for-agents.md)

## Context

ADR 0021 made the claim optional for people and required for agents. Two things were wrong
with that. CI cannot tell an agent's pull request from a person's, so the rule could not be
checked. And the split suggested that agents are treated as a separate class. The owner's
position is simpler: agents are allowed, not required and not restricted, and most
contributors will use one. Duplicate work is the larger risk.

## Decision

- Every pull request links a Task that its author has claimed, and stays inside the Task's
  paths. The rule is the same for people and agents.
- Exempt: pull requests of the dependency and release bots.
- Exempt: a small fix with the label `no-task`. CI requires at most 25 changed lines, one area
  and no new file.
- The decision logic is `cargo xtask claim-scope`. The workflow reads the claim from the Task
  issue and passes it in.

## Consequences

- A first contribution costs one extra comment (`/claim`). `CONTRIBUTING.md` says so in its
  short path.
- No rule and no check asks whether an agent was used.
- The limits that differ by `agent=<id>` in the claim command (one live claim, shorter expiry)
  stay: they are chosen by the claimant, not detected.
- The local hooks still enforce paths only where a worktree has a `.claim.json`; the
  requirement itself is enforced in CI.

## Alternatives considered

- Keep the split and detect agents by label or checkbox: easy to bypass, and it singles out
  agent use.
- Claim optional for all: least friction, weakest against duplicate work.
- `no-task` granted only by the owner: a bottleneck for typo fixes.
