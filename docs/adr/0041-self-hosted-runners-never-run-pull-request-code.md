# 0041: Self-hosted runners never run pull request code

- Status: Accepted
- Date: 2026-12-13
- Plan: sections 11 and 14; decision 53

## Context

The repository will be public. Test levels T3 and T4 need the game and a GPU, which only
the owner's machines have. GitHub's guidance, read on 2026-12-13, is that self-hosted runners
should almost never be used with public repositories, because a pull request from a fork can
run code on the runner, and a runner that is reused can stay compromised. A runner that holds a
game copy and sits in a home network is exactly what must not run a stranger's code.

## Decision

- Every job triggered by `pull_request` or `merge_group` runs on GitHub-hosted runners. No
  exception, no label that changes it.
- Self-hosted runners serve only `schedule` and `workflow_dispatch` runs of `main`.
- A job that uses one names the environment `game-data` or `gpu`. Both environments allow only
  the branch `main` and require the owner's approval.
- Each runner registers with `--ephemeral`, inside a virtual machine or container that is
  thrown away after one job. It has no access to the home network beyond GitHub, no cluster
  credentials and no secrets. The game folder is mounted read-only.
- Runners are registered at repository level, in no group shared with other repositories.
- No workflow uses `pull_request_target`.
- Repository settings: approval required for workflows from all outside collaborators and
  first-time contributors; default workflow token permissions read-only; Actions may not create
  or approve pull requests; allowed actions limited to GitHub's own and a named list, pinned by
  commit.
- The home cluster gets no game copy. The only game copy outside the owner's laptop is on the
  capture machine of [ADR 0040](0040-oracle-classes-for-original-game-capture.md), which may
  also be the one `game-data` runner.
- No cache bucket for now. CI uses GitHub's cache. A bucket is added only when a measured
  build time asks for it, and then it is written only by runs of `main`.

## Consequences

- A pull request never gets T3 or T4 results. It gets them the night after it merges. A
  regression found there is fixed forward or reverted.
- The i686 build of the capture plugin runs on a GitHub-hosted Windows runner, so it needs no
  machine of the owner.
- `cargo xtask lint` refuses a workflow that combines a `pull_request` trigger with a
  self-hosted runner, and any workflow that uses `pull_request_target`.

## Alternatives considered

- Self-hosted runners for pull requests after approval: approval is a click, and the code
  still runs on the owner's machine.
- Only GitHub-hosted runners, no T3 or T4 in CI at all: safest, but real-data checks would then
  depend on someone remembering to run them.
