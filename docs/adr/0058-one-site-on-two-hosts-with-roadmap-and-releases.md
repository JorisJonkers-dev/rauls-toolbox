# 0058: One site is built once for two hosts; its roadmap and releases are read at build time

- Status: Accepted. Extends [0052](0052-raul-desktop-app-with-a-shared-web-front-end.md) point 5 (the one site build). Extends the deploy rule of [0016](0016-progress-with-tally-rendered-to-pages.md) and confirms its README and nothing-committed rules; see the note in 0016. Open points are listed below. Point 11 is settled: the legal review is done since 2027-01-01 ([0063](0063-the-legal-review-is-done.md)), and the Download section shows the first release when there is one.
- Date: 2026-12-15
- Plan: section 15 and decision 28 (progress on GitHub Pages); decision 68 (the shared front end). This record does not change the plan.
- Related: [0016](0016-progress-with-tally-rendered-to-pages.md), [0052](0052-raul-desktop-app-with-a-shared-web-front-end.md), [0057](0057-progress-tracks-capabilities-and-stages.md), [0056](0056-one-interface-raul.md). Tasks #89, #92 and #93 build on this record.

## Context

The state on `main` today:

- `pages.yml` renders tally's reports per catalogue as md, json and svg, and has no index page.
  Pages was not enabled when this was written. It is since 2026-12-15, and the site is
  published on every push to `main` and once a day
  ([#40](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/40)).
- `release.yml` opens one weekly release pull request through release-please and creates no
  tags and no GitHub releases (`skip-github-release`). Publishing is not built.
- There is no `apps/` folder on `main`. Pull request #105 adds `apps/raul-ui/`, the front end
  of [0052](0052-raul-desktop-app-with-a-shared-web-front-end.md).

Readers are players and mod authors. They want to know what Raul can do, what is planned next
and where to download it. A visitor's browser should not need to call GitHub to show that.

## Decision

1. **One build, two hosts.** The Vue package of [0052](0052-raul-desktop-app-with-a-shared-web-front-end.md)
   is built once and published to GitHub Pages and to the estate host. Only the base path
   differs. GitHub Pages goes live first.
2. **Sections:** Home, Progress, Roadmap, Guide and wiki, Live demo, Download and release notes.
3. **Static pages and Vue pages mirror each other.** The static pages that tally writes and the
   Vue pages are kept as close to each other as possible. Both read the same JSON. tally writes
   JSON, pictures and plain HTML.
4. **Progress page.** It shows a grid of capability cards per track. Each card has a plain
   title, a one-line summary, the four-stage bar of [0057](0057-progress-tracks-capabilities-and-stages.md)
   and "n of m". A card opens to its feature sets and features, with those not built listed first.
5. **README.** It embeds three track bars, one each for Raul, Engine and Foundations, by URL
   from the site.
6. **Roadmap source.** Each version of Raul and of the Engine is one milestone. A workflow
   mirrors the milestone to a label `release:<product>-<version>`, where the products are `raul`
   and `engine`. The milestone is the source; the label is the copy. Foundations has no version line.
7. **Tasks name their features.** A Task lists the catalogue ids it delivers in a Features field.
8. **Roadmap build.** At build time the site reads issues through the GitHub API and writes
   `roadmap.json`. A feature with no issue shows as "not planned yet", as a collapsed count and
   not as a list. The page shows the next release in detail and later releases short, without dates.
9. **Releases build.** At build time the site reads the repository's GitHub Releases into
   `releases.json`. Publishing a release triggers a rebuild. With no release the page says
   "no release yet" from the empty list alone.
10. **No visitor's browser calls GitHub.** All data the site shows is written into the build.
11. **Download is gated by the legal review.** No binary exists before the legal review tracked
    in issue #51. Until then the Download section offers nothing to fetch.
12. **Estate hosting comes later** through the shared deployment workflows: a container image, a
    project file under `deploy/`, a publish workflow, and an entry in the estate's participants list.
13. **Own design and text.** The site's design and text are the project's own. Nothing is copied
    from another project's site.
14. **Folder of the Vue package.** The front end package is `apps/raul-ui/`, as Task #62 names it
    and pull request #105 adds it.

## Consequences

- The Pages site is one build, so Pages and the estate host cannot show different content.
- Roadmap and release pages change when issues, milestones or releases change, through a rebuild,
  not through a commit. No pull request edits a roadmap or a release list.
- A release event triggers a rebuild.
- Tasks #89, #92 and #93, which this record blocks, build on it.

## Alternatives considered

- **Two builds, one per host.** Each host would have its own content and could drift apart.
- **The browser reads GitHub's API.** Needs no build step, but every visitor's browser would call
  GitHub. The owner decided that no visitor's browser calls GitHub.
- **Committed roadmap and release files.** Bot or manual commits to `main` for every change,
  which [0016](0016-progress-with-tally-rendered-to-pages.md) rules out.

## Open

These points are not decided here. None is chosen in this record.

1. **Estate host name.** The name of the estate host the site is published to is the owner's to name.
2. **Moment of estate publishing.** When the site goes to the estate host is the owner's to decide.
3. **The mirror workflow.** Which workflow copies milestones to `release:` labels, and when it runs,
   is not decided.
4. **Build token.** Which token the build uses to read issues, milestones and releases is not decided.
5. **Names of the progress JSON files.** Apart from `roadmap.json` and `releases.json`, the names of
   the files that tally writes for the site are not decided.
6. **Form of the Features field.** How the Features field is written in a Task issue (template,
   separator, id format) is not decided.
7. **Look and page addresses.** The palette, the page layout and the page addresses are open as
   [0057](0057-progress-tracks-capabilities-and-stages.md) point 6 says.
