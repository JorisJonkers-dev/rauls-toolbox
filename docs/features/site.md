# The site of the project

Summary: see how far Raul and the Engine are, what comes next, how to use it all, a live demo and what there is to download, on a site that is built from this repository.

The site is for players and mod authors. It shows numbers, text and pictures of this project only: no picture made from game data.

## State

Built. `pages.yml` publishes the site at <https://jorisjonkers-dev.github.io/rauls-toolbox/> on every push to `main`, once a day
and when a release changes. The estate host does not have it yet
([#95](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/95)).

## How to use it

| Page | Shows |
| --- | --- |
| Home | The two demos first, then what the project is, a card for each track, and what the next version brings |
| Progress | A card for each track and for each of its parts, with its percentage, "n of m" and its bar. A card opens to its groups, each with its bar and its features, those that are still to build first. A track has a page of its own with its progress over time, from the third day on |
| Script functions | At the foot of Progress: how many functions that the scripts of mods can call are built, of the game and of each script extender. They count for no track, so what is still to build here lowers no other number. The counts are those of [every documented function](../../crates/nvdata-script/EVERY-FUNCTION.md) |
| Where the code comes from | Reached from Progress: a card for each project that code of features came from and one for the project's own work, each with its licence, its "n of m" and its features behind it, which open. The stages and the totals are those of Progress, and the numbers there do not change. A feature says it in its catalogue ([feature catalogues](feature-catalogues.md)) |
| Roadmap | The next version of Raul and of the Engine with its features and its work, later versions in a line, and how many features are not planned yet |
| Guide | The feature pages of this folder and [the glossary](../../GLOSSARY.md), in groups, with a search in all their text |
| Live demo, the engine (`#/demo/engine`) | Pictures of [the demo town](demo-town.md#on-the-site): a large one, one place with an option off and on, and a row for each theme |
| Live demo, Raul (`#/demo/raul`) | [The demo](front-end-demo.md) with made-up data, inside the page or on a page of its own |
| Download | The releases with their files, the size and the hash of each, and their notes |

To see it with made-up data, run `pnpm dev:site` in `apps/raul-ui`. To build it with the real data, write the data first and
then the pages:

```sh
cd apps/raul-ui && SITE_DATA=../../target/site pnpm build:site     # into dist/site/, for a web server
```

A new feature page is in the guide by itself, in its last group. To put it in another one, name it in
`apps/raul-ui/src/site/guide.ts`.

The two files are written next to the progress, so `tally site` runs first:

```sh
cargo xtask catalogue prepare
cargo xtask tally site --out target/site --date 2026-12-25
cargo xtask site-data --out target/site     # roadmap.json and releases.json, from what GitHub answers
```

The command needs `curl` and works without a login. GitHub then allows 60 requests an hour, and one run needs one for
each hundred issues, pull requests, milestones and releases. With a token in `GH_TOKEN` or `GITHUB_TOKEN` it allows
more; a token that may read is enough. `--repo <owner>/<name>` reads another repository.

## What happens

- **The browser of a visitor asks nobody for anything**: no font, no script and no number comes from another host. The data is
  written into the page when the site is built. `pnpm build:site` reads the finished files and fails when one of them would ask
  another host, and the page tells the browser to refuse it. A link to GitHub is only followed by a click.
- Without a release the Download page says so and offers nothing. Without a version, a feature or test results the other pages
  say so too.
- The site follows the light or dark setting of the system.
- The line between the two states of an option moves with a pointer, a finger and the arrow keys. Without scripts the pictures
  of the engine stand below a short note, with the two states one above the other.
- A picture is loaded when it comes near, in one of two sizes. The flight is loaded only when somebody presses its button.
- Titles of issues are shown as text. The notes of a release and the pages of the guide are Markdown: their headings, lists,
  tables, code and links are drawn. HTML in any of them is text, and a picture is its description. A link to a page of
  the guide stays on the site, one to another file of this repository leads to GitHub, and any other scheme than `https`,
  `http` and `mailto` is no link.
- **The results** are those of the newest finished nightly run on `main` whose tests ran on all three systems, also when a test
  or another job of it failed. Without one, nothing counts as tested.
- **The history** of the counts is on the published site only. Each build fetches `progress/history.json` from there and adds its
  day. When the site is there and has no such file, a new history starts. When it cannot be fetched for any other reason, the
  build stops and the site stays as it was.
- `progress/` holds the static pages, the pictures and the data of [tally](feature-catalogues.md). They work without a script.
- The real site is never built from the made-up data: without `SITE_DATA` its build stops. With made-up data every page says so.
- **A version is a milestone.** Its name is the product and the number, such as `Raul 0.1` or `Engine 0.2.1`. The text
  of the milestone stands above the version. A closed milestone is a finished version. Any other milestone is left out.
- **An issue belongs to the version of its milestone.** One that was closed as not planned or as a duplicate counts
  nowhere. An issue without a milestone is not on the roadmap.
- The label `release:raul-0.1` is a copy of the milestone `Raul 0.1`, for a search in the issues. A workflow sets it when an issue
  gets or loses its milestone. Set the milestone and not the label.
- **An issue names its features.** The Task form asks for them. The heading `### Features` holds the ids of a catalogue, one on each line. An id with
  its catalogue in front, such as `raul.mods.install.zip`, names one feature. Without the catalogue it has to be the id
  of one feature only. The field may be empty.
- A feature that is not built and that no issue plans is not planned yet: neither one with a version nor an open one names
  it. The roadmap counts those for each track and does not list them.
- What does not fit is named on standard error and does not stop the command: an id that no catalogue has, a milestone
  that is no version, two milestones of one version, a `release:` label that does not follow the milestone.
- A draft of a release is not listed. A file of a release is listed only when it lies at the repository itself.
- When GitHub does not answer, the command fails and writes nothing.

### `roadmap.json`

| Key | Meaning |
| --- | --- |
| `schema` | `site-roadmap.v1` |
| `repository` | The address of the repository, for the links to its issues |
| `products[]` | `raul` and `engine`, each with its `versions[]` in the order of their numbers |
| `versions[]` | `version`, `summary` (optional), `finished`, `issues[]` with `number`, `title` and `done`, and `features[]` with `title` and `stage` as in `progress.json` |
| `tracks[]` | For each track, how many features that are not built are `not_planned` (no issue plans them) and `without_version` (an open issue names them, and it has no version) |

It holds no day, because the roadmap promises none.

### `releases.json`

A list, the newest release first, and an empty list when there is none. Each has `tag`, `title`, `product` and `version`
(when the tag is one of release-please, such as `raul-v0.1.0`), `prerelease`, `date`, `notes` in Markdown, and `files[]`
with `name`, `bytes`, `url` and `digest`.

## Limits and known faults

- An issue, a milestone or a release that changes is on the site after its next build.
- A milestone that gets another name keeps the old label on its issues. The site is right all the same, because it reads the
  milestone, and `cargo xtask site-data` names each such label.
- The titles of issues are shown as their authors wrote them.
- The demo needs a wide window. In a narrow one the page has only the link to it.
- The guide has no page that is not a file of this repository.

## Where it lives

- The pages: `apps/raul-ui/src/site/` ([raul-ui](../components/raul-ui.md)); the build and its check are
  `apps/raul-ui/scripts/site.ts` and `check-site.ts`. The guide is made by `guide.ts` and `markdown.ts` there.
- `.github/workflows/pages.yml` gathers the data, builds and publishes; `release-labels.yml` there copies a milestone to its label
  ([CI](../ci.md)). The rule for the name of a milestone stands in that file and in `xtask/src/site_data/version.rs`.
- `xtask/src/site_data.rs` and the folder `xtask/src/site_data/`, with the tests, which need no net.
- Decision: [ADR 0058](../adr/0058-one-site-on-two-hosts-with-roadmap-and-releases.md).
