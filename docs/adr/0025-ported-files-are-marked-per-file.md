# 0025: Ported files are marked per file

- Status: Accepted
- Date: 2026-12-13
- Plan: section 13, decision 40

## Context

The plan requires that every file of a ported crate has a ledger entry. It does not say what
makes a crate ported. Phase 7 will merge seed code into crates that already hold fresh code,
so many crates will be mixed.

## Decision

- A file that holds code taken from another project carries, in its first 12 lines, a comment
  `Ported-From: <source>/<ledger id>`.
- `cargo xtask ledger check` refuses a mark that names no ledger entry of a kind that lands
  code, and an entry whose `home` carries no such mark (the file itself, or at least one file
  under the folder).
- A file without the mark is the project's own work and needs no entry.
- A folder of brought documents under `docs/components/<component>/` is marked by a `SOURCE.txt` file in it, carrying the same comment, because its markdown files are not searched.

## Consequences

- Fresh and ported files can share a crate.
- The mark is a claim by the contributor. A ported file with no mark is not found by this
  check; the upstream scan, the clone check (phase 11) and review cover that.
- Markdown files and `ports/` are not searched, so that documents can name the mark.

## Alternatives considered

- Per crate, by a manifest flag: mixed crates would need entries for fresh files.
- Per folder, by ledger `home`: one entry would silently widen the rule to its neighbours.
