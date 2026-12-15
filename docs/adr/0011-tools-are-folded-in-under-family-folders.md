# 0011: The owner's tools are folded in, in folders named like their package

- Status: Accepted. Changes old proposed ADR-0033 of `rauls-trusty-toolbox`.
- Date: 2026-12-13
- Plan: decisions 3, 12 and 27; section 8.9

## Context

Old ADR-0033, still proposed, folded loot-rs and lodwright into the toolbox as unversioned,
unpublished crates, kept ttwright as a submodule, and laid folders out flat, named like the
package.

## Decision

Kept from old ADR-0033: loot-rs and lodwright keep their names and stop separate releases.
Existing crates.io versions of loot-rs stay; no new ones are published.

Changed:

- ttwright is also folded in, with no submodule. Its licence was checked first: GPL-3.0-only.
- Folders are `crates/<family>/<package-name>/` and `tools/<package-name>/`. The folder is still
  named like the package, and no two folders are called `core` or `api`.

tally also moves in, to `tools/tally`, and keeps its own release so that its binaries stay
available to other repositories.

## Consequences

- No submodules at all ([0003](0003-no-submodules-porter-scan-and-ledger.md)).
- Each seeded file gets a ledger entry, tier A.
- A folder name is unique across the repository, so a search or an agent finds one place.
- Paths are one level deeper than a flat layout.
- loot-rs's plugin reader is replaced by `nvdata-esm` only behind its libloot oracle.

## Alternatives considered

- **ttwright stays a submodule** (old ADR-0033). Rejected by decision 3.
- **Short folder names inside a family folder** (`crates/data/esm/`). Rejected: short names are
  hard to search and easy to confuse.
- **A flat `crates/` folder.** Rejected: around a hundred crates in one folder hides the
  families.
