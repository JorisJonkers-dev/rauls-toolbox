# Ledger of ported pieces

Summary: record every piece taken from another project, and check the record against the repository.

Nothing is copied from another project without an entry in `ports/ledger/<source>/<id>.toml` (rule 4 of
[AGENTS.md](../../AGENTS.md)). One file holds one piece, so two ports never edit the same file. `cargo xtask ledger`
writes an entry, checks every entry against hard limits, and shows how far each piece has drifted from its source.

## State

Built. The entries from the seeded repositories are in `ports/ledger/` (one folder per source).

## How to use it

```sh
cargo xtask ledger add --source some-source --id steam-detect --kind adapted \
  --upstream-path src/steam.rs --upstream-commit <the full commit id> \
  --home crates/some-crate/src/steam_detect.rs --scan clear --license MIT --reason "library discovery"
cargo xtask ledger check
cargo xtask ledger status
```

`add` writes the file with the SPDX header and prints, as `still to fill in`, every problem the new entry still has. Add
`reviewed_by` (and `derived_note` for a tier B source) by hand.

## What happens

- Kinds: `direct` (taken as it is, with its notices), `adapted`, `reimplementation` (own code after reading a clear
  piece), `spec` (behaviour worth having; nothing is taken) and `reference` (nothing to take).
- `add` refuses an id that is not lower case letters, digits and hyphens, a source that is not in `ports/sources.toml`,
  and an id that exists already: an id is never reused.
- `check` exits non-zero and names each problem in each entry. A kind that lands code needs `upstream_path`, a full
  40-character `upstream_commit`, `scan`, `license`, `reason` and a `home` that exists inside the repository. A tier B
  source or a `review` piece needs `reviewed_by`, and every file of a tier B source is `review`, never `clear`. Unknown
  keys are refused. It also checks the marks: a file that holds ported code carries `Ported-From: <source>/<id>` in its first
  lines and names an entry of a kind that lands code, and each such entry has its mark in its `home`.
- `status` prints, for each piece, its kind, whether its home exists and whether its upstream files moved. When a source
  is not fetched it cannot say whether upstream moved.
- The behaviour specs under `specs/` have their own check, `cargo xtask specs check`; it runs inside `cargo xtask lint`.
  It refuses a claim with no tag or source, an observed claim with no finished observation, and a spec that holds code.

## Limits and known faults

- The check sees files only. It cannot see what someone read, or whether a reviewer looked.
- `status` needs the source in the [upstream cache](upstream-scan.md) to compare commits.

## Where it lives

- Task: `xtask/src/ledger.rs`, with `ported.rs`, `port_marks.rs` and `specs.rs`. Format and hard limits:
  [ports/ledger/README.md](../../ports/ledger/README.md). Sources: `ports/sources.toml`. Rules: [LEGAL.md](../../LEGAL.md).
- Tests: unit tests in these modules.
