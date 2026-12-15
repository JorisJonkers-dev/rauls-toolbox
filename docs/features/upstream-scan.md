# Upstream scan

Summary: fetch a source project into a cache outside the repository, and sort its files into clear, review or excluded.

Raul's Toolbox may take work from other projects, under rules. `cargo xtask upstream` is how a contributor reads such a
source safely: it clones the source into a cache outside the repository, says for every file whether it may be read and
ported (`clear`), may be read but needs a reviewer (`review`), or is never shown (`excluded`), and refuses any change that
holds a marker string of a source. The list of sources and their tiers is `ports/sources.toml`. The rules are in
[LEGAL.md](../../LEGAL.md).

## State

Built. Four commands exist: `fetch`, `scan`, `diff` and `scan-diff`. `scan-diff` runs on every pull request.

## How to use it

```sh
cargo xtask upstream fetch some-source       # or --all
cargo xtask upstream scan some-source        # counts: N clear, N review, N excluded
cargo xtask upstream scan some-source crates/some-part --list review
cargo xtask upstream diff some-source        # upstream files of ledger entries that changed since their commit
cargo xtask upstream scan-diff --base main   # refuse a change that holds a marker string
```

`some-source` is an id from `ports/sources.toml`. Fetch before you scan; read upstream code only where the scan said
`clear` or `review` (rule 4 of [AGENTS.md](../../AGENTS.md)).

## What happens

- The cache is `RAUL_UPSTREAM_CACHE` when set, else the `cache` of `ports/sources.toml`. It must be an absolute path
  outside the repository; a path inside it (or one that holds the repository) is refused.
- `fetch` makes a shallow clone, or updates an existing one, and prints the source id and the commit. A source of tier C
  (reference only, or no licence) is never fetched; with `--all` such sources are skipped, and one that fails to fetch
  is named and the task exits non-zero.
- `scan` prints one line per source, `<id>: N clear, N review, N excluded`. A source that is not fetched is an error;
  with `--all` it prints `not fetched`. `--list <result>` also prints the paths with that result. An excluded path is
  named, never shown.
- Results by tier: `home` and `A` are clear; `B` is review unless a path matches the source's excluded globs; `mixed`
  is excluded when a path matches an excluded glob or the file holds a marker string, review when it matches a review
  glob, otherwise clear; `C` is excluded. Only a mixed source has its file contents read.
- `diff` lists, for each ledger entry of the source, whether its upstream files changed since the entry's commit.
- `scan-diff` looks at every file changed since the base and exits non-zero naming each file that holds a marker string.
  Three files are exempt: `ports/sources.toml`, `LEGAL.md` and `docs/PLAN.md`. Single files may be exempted one string at
  a time in `ports/sources.toml`; an exemption whose file is gone, no longer holds the string or lacks a `Ported-From:`
  line is itself refused.

## Limits and known faults

- It needs `git` and, for `fetch`, network access to the source.
- The scan classifies by path, tier and marker strings. It cannot tell that a piece is derived from the game; for a
  tier B source every file is `review`, and a person confirms.
- Only text marker strings are looked for.

## Where it lives

- Task: `xtask/src/upstream/` (`mod.rs`, `sources.rs`). Data: `ports/sources.toml`. Component: the repository tooling in
  [xtask](../../xtask/README.md). The records of what was taken are under the [ledger](ledger.md).
- Tests: unit tests in `xtask/src/upstream/` on made-up sources and markers.
