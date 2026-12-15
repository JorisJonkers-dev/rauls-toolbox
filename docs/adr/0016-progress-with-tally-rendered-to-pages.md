# 0016: Progress is tracked with tally and rendered to GitHub Pages

- Status: Accepted; the part that was open (typed ids for several catalogues; the source field) is closed by [0033](0033-tally-ids-from-the-family-testkit.md). Partly superseded by [0057](0057-progress-tracks-capabilities-and-stages.md): the bars per kind of work and per source in the Decision (the `ported_from` field stays, see 0033). Its history storage is confirmed by 0057, not superseded. [0058](0058-one-site-on-two-hosts-with-roadmap-and-releases.md) confirms the rule that nothing is committed and no bot pushes to `main`, and the README embedding pictures by URL (three track bars). It extends the deploy rule: the site is one build of the Vue package, published to GitHub Pages and later to the estate host, and the Vue pages read the JSON that tally writes.
- Date: 2026-12-13
- Plan: decisions 4 and 28; section 15

## Context

The sources track progress in files that every pull request edits. In nv-rs, 21.6% of pull
requests edited `README.md` for progress numbers. The owner's fork had a bot push 62
`[skip ci]` commits of progress files to `main`. The owner's own tool, tally, already tracks
features in loot-rs, nvmod-rs, lodwright-rs, ttwright-rs and the old toolbox.

## Decision

Progress is tracked with tally. It moves into the monorepo at `tools/tally`, keeping its name
and its release.

- There is one catalogue per product under `catalogue/<product>/`, one TOML file per group.
- Tests tag what they prove with typed ids; a wrong or removed id does not compile.
- An item is covered only when a tagged test passed on Linux, Windows and macOS.
- Each item gets a field that names its source, so the site draws bars per kind of work and per
  source (decision 4).
- Reports are rendered in CI by `pages.yml` and deployed to GitHub Pages. Nothing is committed.
  No bot pushes to `main`.

The fork's progress generator is retired.

## Consequences

- No pull request edits a status page or a progress picture.
- The README embeds the site's pictures by URL.
- History is the JSON series kept with the Pages deployment, not git history.
- `tally check --base` blocks removed ids, and the ratchet blocks falling counts.
- Reference lists come only from public sources (rule 6), each pinned with its source.
- How typed ids are generated for several catalogues in one workspace is settled during the
  move of tally. The move itself is outside the first bootstrap run (decision 29).

## Alternatives considered

- **The fork's generator** (`fork-progress.json` and pictures committed by a bot). Retired.
- **mantra, OpenFastTrace with cargo-ovft, trace-doc.** Rejected: none has typed ids, the
  three-OS rule or the ratchet.
- **Commit rendered reports**, as loot-rs does today. Rejected: generated files and bot commits
  on `main`.
