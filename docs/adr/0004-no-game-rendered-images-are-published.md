# 0004: No image rendered from game data is published

- Status: Accepted. Amended by [0062](0062-private-pictures-of-the-real-games.md): pictures that the project's engine draws from the owner's copy may stand on a private page of the owner, and captures of the original program may not
- Date: 2026-12-13
- Plan: decision 14 as amended; rule 1

## Context

The first version of decision 14 allowed screenshots and frames rendered from game data in
documents, issues, pull requests, the progress site, CI artifacts and as golden frames in the
repository. A frame rendered from the game's data shows the game's textures, meshes and
interface art. NVForever forbids publishing such frames at all. The owner wants no room for
trouble with the game's publisher.

## Decision

NVForever's rule is adopted and replaces the earlier decision.

- No screenshot or frame rendered from game data is published: not in the repository, documents,
  issues, pull requests, the progress site, releases or CI artifacts.
- Goldens, captures, recordings and reference screenshots are made by each developer from their
  own copy and stay private, in a folder outside the repository.
- The guard refuses every image file unless its path is on the allow-list of the project's own
  images in `guard.toml`.
- Lab tools may return frames to local development sessions. Those frames are never published.

NVForever's further rule against copying game text and record values is not adopted by this
decision. Rule 6 of the copyright rules already covers text embedded in the game's program.

## Consequences

- There is no `testdata/frames/` folder and no Git LFS.
- The progress site shows numbers and scores only.
- Golden-frame checks run on machines that have the game, against the private lab store. The
  image stays there for the owner to look at; CI sees a score.
- The project cannot show the engine running the game in its README or on its site. It can show
  its own images, and scenes built only from synthetic fixtures.
- An image of the project's own is added to the allow-list by path, in the change that adds it.
- A frame returned to a local development session is sent to that session's model provider.
  The owner has accepted this for development.

## Alternatives considered

- **The earlier decision 14**: share frames, limited to what illustrates the project. Rejected
  as an avoidable risk.
- **No game-rendered images in the repository only**, still allowed in issues and on the site.
  Rejected: those are published too.
- **Lab tools return numbers only.** Rejected by the owner: frames are needed for development.
