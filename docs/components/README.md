# Components

A component is the set of crates that share a name prefix ([ADR 0047](../adr/0047-flat-crates-folder.md)). It is not a folder: every crate is at `crates/<package-name>/`, and `cargo xtask check <component>` selects the crates by prefix. Each component has one overview here, `docs/components/<component>.md`.

| Component | Prefix | Holds | Comes from |
| --- | --- | --- | --- |
| [nvbase](nvbase.md) | `nvbase-*` | Foundation with no game knowledge: paths, files, processes, jobs, digests, fetching, keys. | New |
| [nvdata](nvdata.md) | `nvdata-*` | The game's file formats and their resolution. Headless. | New |
| [nvplay](nvplay.md) | `nvplay-*` | What both a launcher and an engine link: contract, ownership record, install discovery. | New |
| [nvdiag](nvdiag.md) | `nvdiag-*` | Diagnostics: run logs, benchmark and stability reports, support bundle. | New |
| [nvsim](nvsim.md) | `nvsim-*` | Game simulation. Never Bevy, never a GPU. | New |
| [nvmod](nvmod.md) | `nvmod-*` | Mod installs, deployment, conflicts, doctor. | The `nvmod-rs` repository |
| [loot](loot.md) | `loot-*` | Sorts the load order. | The `loot-rs` repository |
| [lodwright](lodwright.md) | `lodwright-*` | Generates LOD. | The `lodwright-rs` repository |
| [ttwright](ttwright.md) | `ttwright-*` | Builds Tale of Two Wastelands. | The `ttwright-rs` repository |
| [tally](tally.md) | `tally`, `tally-*` | Feature catalogue, typed test tags and progress reports. | The `tally` repository |
| [raul](raul.md) | `raul`, `raul-*` | The Raul app: its program, its command line and its window (`apps/raul-desktop/`). | New |
| [nvdev](nvdev.md) | `nvdev-*` | The lab, the test-control wire types and the cross-family tests. Nothing here is shipped. | New |
| [nvengine](nvengine.md) | `nvengine`, `nvengine-*` | The engine, in its own workspace in `engine/`. | New |
| [raul-ui](raul-ui.md) | `apps/raul-ui/` | The Vue front end of Raul: one package for the window, the demo, the judge page, the gallery and the site. Not a crate. | New |

The folders `loot/`, `lodwright/`, `nvmod/` and `ttwright/` hold the pages that came with the code from the old repositories.
An issue number such as #130 on such a page is one of the old repository, and so are its releases and downloads. A
change log, a dated decision and a page marked "History" are kept as they were written.

Which pieces of other projects go into which crate, and in which order: [port-map.md](../port-map.md).

Dependency rules between families are checked by `cargo xtask deps`. [where-things-go.md](../where-things-go.md) has the full map.
