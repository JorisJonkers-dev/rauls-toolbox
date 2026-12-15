# 0047: Crates sit flat in one folder, named like their package

- Status: Accepted
- Date: 2026-12-14
- Plan: section 9; decision 64
- Supersedes: the layout of [ADR 0045](0045-components-share-one-shape.md) (its points 1 and 2
  and its amendment). The rest of 0045 stands.

## Context

ADR 0045 and its amendment put crates three to four levels deep, in group and component
folders, with folders named by role (`mods/loot/api` for the package `loot-api`) and the slots
`parts/` and `adapters/`. The tree was moved that way the same day. The owner then asked
whether that is how Rust projects are usually organised, and asked to follow common practice
over a layout of our own.

It is not common practice. The widely cited guidance for workspaces between ten thousand and a
million lines is a flat layout: every crate one level under `crates/`, the folder named like
the package, one root manifest with `members = ["crates/*"]`, and grouping shown by a name
prefix. The reasons given are that Cargo's namespace is flat, so a folder tree drifts from the
names; that a flat list is easier to scan than a tree; and that adding or splitting a crate
touches nothing else. Sources: matklad, "Large Rust Workspaces" (2021), and the Microsoft Rust
guidelines, rule M-CRATES-FLAT-FOLDER. This repository holds about 175,000 lines today.

## Decision

1. Every crate of the root workspace is at `crates/<package-name>/`. Every crate of the engine
   workspace is at `engine/crates/<package-name>/`. The folder is named exactly like the
   package.
2. The root workspace lists `members = ["crates/*", "workspace-hack", "xtask"]`; the engine
   workspace lists `["crates/*"]`. A new crate edits no shared file.
3. A **component** is the set of crates that share a name prefix: `nvmod-*`, `lodwright-*`,
   `loot-*`, `ttwright-*`, `nvdata-*`, `raul` and `raul-*`, and so on. It is not a folder.
   `cargo xtask check <component>` selects by prefix. Areas and code owners are per component,
   by prefix.
4. What belongs to a component and is not a crate:
   - A contract's schemas are inside its `-contract` crate: `crates/<c>-contract/schemas/`.
     Pinned copies of another producer's schemas are inside the crate that reads them:
     `crates/<consumer>/schemas/pinned/<producer>/`, with `SHA256SUMS`.
   - A fuzz workspace that covers one crate is inside it (`crates/<package>/fuzz/`, where
     `cargo fuzz` puts it). One that covers several crates of a component is at
     `fuzz/<component>/`.
   - The tally catalogue of a product is at `catalogue/<product>/`.
   - Notice and provenance files that came with ported code are at `notices/<source>/`;
     licence texts are in `LICENSES/`. A notice that concerns one crate only may sit in it.
   - A component's overview is `docs/components/<component>.md`.
5. The role suffixes of ADR 0045 stay as package names: `-core`, `-contract`, `-api`, `-cli`,
   `-testkit`, `-systest`, and a concern or system name otherwise. Roles, seams, edge files and
   the dependency rules ([ADR 0044](0044-every-crate-has-a-role.md)) are unchanged; they never
   depended on folders. The shape check becomes: the folder is named like the package, and it
   sits in the `crates/` folder of the workspace its family belongs to.
6. The groups `kernel/`, `mods/`, `apps/` and `dev/`, the slots `parts/` and `adapters/`, the
   role-named folders and `component.toml` are dropped.

## Consequences

- The layout is what a Rust contributor expects, and what tools and error messages show: a
  package name is also a path.
- The tree moves a second time. It is a mechanical move, done once the crates are sorted into
  roles, before anything is published.
- A flat list of 75 crates, later more, is long. Prefixes keep a component together in the
  listing.
- An adapter is no longer visible from its folder; its role is in its manifest and
  `cargo xtask lint` reports it.
- A component cannot be split out as one folder any more; a split takes the list of its
  crates.

## Alternatives considered

- **One level of groups, flat inside** (`mods/lodwright-api/`): keeps a visible grouping, and
  still needs a rule for which group a crate is in.
- **Keep the tree of ADR 0045**: no further move, and every contributor has to learn a layout
  that exists nowhere else.
