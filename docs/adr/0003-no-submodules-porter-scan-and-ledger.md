# 0003: No submodules and no fork; a porter, a scan and a ledger

- Status: Accepted
- Date: 2026-12-13
- Plan: decisions 3 and 15; sections 5 and 13

## Context

The project draws on more than twenty sources with different licences and different amounts of
game-derived material. The old toolbox held its components as git submodules. Earlier drafts
proposed mirrors of the sources inside the repository and automated imports.

## Decision

The repository is not a fork of any project and holds no submodules and no mirrors.

Work from a source comes in piece by piece:

1. `cargo xtask upstream fetch` keeps a clone of each source in a cache outside the repository,
   pinned to a commit.
2. `cargo xtask upstream scan` classifies every file as clear, review or excluded, from
   `ports/sources.toml`: the source's tier, its licence, its excluded paths and its markers.
3. A porter agent reads only clear and review files and decides per piece: direct port, adapted
   port, reimplementation, spec only, reference only, or skip.
4. Every port has one ledger file, `ports/ledger/<source>/<id>.toml`, and keeps its notices.

The hard limits are checked by CI and never by the agent's judgement: a ledger entry for every
ported file, a clear or review scan result for every upstream file used, no marker anywhere in
a diff, the clone check, and licences that match the tier rules.

The owner's own repositories are seeded the same way.

## Consequences

- Nothing is copied automatically. Each port is a reviewed pull request with a port report.
- One file per port means parallel ports never edit the same file.
- The ledger can show, per piece, how far it has drifted from its source and whether the source
  has moved.
- There is no way to pull a source's update with one command. That is intended: a merge from a
  Mixed source could carry translated code.
- History of the sources is not kept here. The ledger's commit ids are the link.

## Alternatives considered

- **Submodules**, as in the old toolbox. Rejected: pointer bumps, detached heads, and no way to
  exclude part of a source.
- **Mirrors in `upstream/` with vendir or Copybara.** Rejected: a mirror of a Mixed source puts
  translated code in the repository.
- **Fork one project and merge the others in.** Rejected by decision 3.
