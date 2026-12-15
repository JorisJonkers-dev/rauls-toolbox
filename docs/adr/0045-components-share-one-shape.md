# 0045: Components share one shape, and files keep their licence

- Status: Accepted; the layout (points 1 and 2 and the amendment) is superseded by [ADR 0047](0047-flat-crates-folder.md) of the same day, the rest stands; the owner chose on 2026-12-14: the shape holds for every group, loot splits into `loot-core`, `-contract`, `-api`, `-cli` and `-testkit`, incoming code keeps its licence while own code and the whole stay GPL-3.0-only, catalogue and schemas sit inside the component, and the move happens once after all seeds are on `main`
- Date: 2026-12-14
- Plan: sections 8.1, 8.3, 9 and 10; rule 4 of section 4; decision 62

## Context

The first seeds landed as flat folders: `tools/loot-rs` is one crate, `tools/lodwright-*` are
ten folders plus a fuzz folder and a notices folder, and their catalogues and schemas sit in two
more top-level folders. The mod manager's crates go to `crates/mod/`. Each of the earlier
repositories is built its own way inside, and a change to one tool touches up to three areas.

The owner asked for one structure for all of them, one folder per project, a shared pattern for
architecture and tests, and for more of the other sources to come in with their licences
attached, not only under GPL-3.0.

[The design note](../research/project-shape-2026-12-14.md) holds the trees, the mapping of
every current crate, the test shape, the checks and the migration steps.

## Decision

1. **Component** is the word for one named part of the project and for its folder. Components
   sit in groups: `kernel/` (nvbase, nvdata, nvplay, nvsim), `mods/` (loot, lodwright,
   ttwright, nvmod), `apps/` (raul), `dev/` (lab, tally) and, in the engine workspace,
   `engine/` (app, client, modding, net, ffi).
2. Every component has the same folders, each with one meaning: `crates/<package>/`,
   `catalogue/`, `schemas/` (with `pinned/<producer>/` for contracts it reads), `fuzz/`,
   `notices/`, `docs/`, and the files `README.md` and `component.toml`. This replaces
   `crates/<family>/<package>/`, `tools/`, and the top-level `catalogue/` and `schemas/`.
3. A tool or app component names its crates by role: `-core` (domain), `-contract`, `-api`
   (service), `-<system>` (adapter), `-cli` (app), `-testkit`, `-systest`. A library component
   names its crates by concern. A crate still needs a caller to exist. Readers of game file
   formats live in `nvdata`, never in a tool.
4. Other components use a tool through its `-api` and `-contract` crates only.
5. Tests have the same homes in every component. One fuzz workspace per component replaces one
   per crate. Contracts are tested on both sides: the producer against its schema, the consumer
   against a pinned copy with a checksum.
6. Every file keeps the licence line its source gave it. Code written here is GPL-3.0-only, and
   the whole is distributed under GPL-3.0-only. Licence texts are in `LICENSES/`; a crate states
   the `AND` of its files' licences; the notice files of a source are copied into the
   component's `notices/<source>/`; `cargo xtask licenses check` proves all of it.
7. Seeds keep landing in today's layout. They move by `git mv` once the tooling accepts both
   layouts, and a seeded crate is sorted into its role afterwards, in a Task that changes
   structure and not behaviour.

## Amendment of 2026-12-14: folders are named by role

The owner asked for short folders inside a component: `nvdiag/api`, `nvdiag/testkit`. Point 2
above said `crates/<package>/`. It is replaced by this:

```
<group>/<component>/
  core/  contract/  api/  cli/  testkit/  systest/    one crate each; the folder is the role
  adapters/<system>/                                   one crate per outside system
  parts/<concern>/                                     further crates, named by concern
  catalogue/  schemas/  fuzz/  notices/  docs/
  README.md  component.toml
```

- The package name stays `<component>-<role>`, `<component>-<system>` or
  `<component>-<concern>` (`nvdiag-api`, `nvmod-deploy`, `nvdata-esm`), because Cargo needs
  unique names. Only the folder is short.
- The role folders are a closed set. `core` is domain, `contract` is contract, `api` is
  service, `cli` is app or driver, `testkit` and `systest` are what they say. A crate under
  `adapters/` is an adapter. A crate under `parts/` names its role in its manifest, and is a
  domain or service crate.
- A library component such as `nvdata` has most of its crates under `parts/`.
- The workspace lists members by these fixed patterns (`kernel/*/core`, `kernel/*/adapters/*`,
  and so on), so a folder that does not fit the shape is not built, and the folders
  `catalogue`, `schemas`, `fuzz`, `notices` and `docs` need no exclude entry.
- This reverses the earlier rule that a folder is named like its package (plan 8.9, row 0033).
  The reason then was search: many folders called `core`. The component folder above it now
  says which core.

## Consequences

- A change to one tool is a change in one area.
- A component can be split out with its history, because everything of it is under one folder.
- Adding a component edits no shared file: areas and code owners are derived from the folders.
- Paths get one level deeper, and every manifest path changes once.
- `mods` means the group of mod tools. The engine's code-mod folder is renamed `modding`.
- loot stops being one crate; five targets are named, and three of its readers are due to move
  to `nvdata`.
- The plan's "one fuzz folder per format crate" and ADR 0026's fuzz location change to one
  workspace per component.
- Non-GPL files are a normal case with a check, not an exception handled by hand. The combined
  licence statement and the rule that edits follow the file's licence go to the legal review.

## Alternatives considered

- **Keep families as folders and only rename the tools.** It leaves catalogue, schemas, fuzz
  and notices spread over five top-level folders.
- **One crate per tool, with roles as modules.** Fewer crates, but Raul would link a tool's
  command line and its archive libraries to call its rules, and nothing would check the
  direction inside the crate.
- **Every tool gets all seven crates.** Uniform on paper; it creates crates without callers.
- **Relicense everything that comes in to GPL-3.0-only.** Not ours to do for MPL files, and it
  loses the notices that MIT, Zlib and Apache-2.0 require to be kept.
- **A separate folder for third-party code.** It splits one reader over two places and hides
  which code is in use; the ledger and the file marks already say what came from where.
