# nvdata-testkit

Generators for synthetic game-format files, for tests.

Writes minimal valid files from code, with made-up names and values. Fixtures are generated at test time and never committed. Nothing here is copied from the game or from a mod.

This is the one testkit of the `nvdata` family.

| Module | Generates |
| --- | --- |
| `plugin` | The smallest plugin file `nvdata-esm` reads: a header with masters and a record count |
| `loadorder` | The text of `plugins.txt` and `loadorder.txt` for one list of plugins |
| `modfolder` | `ModFolder`: loose files written below a root inside a temporary folder the test provides |
| `archive` | A fake archive: a name and a list of file names |
| `nif` | Sets of shape blocks for the NIF reader and writer |
| `image`, `rng` | Gradient and noise images and a seeded random source |
| `golden` | Text expectations kept next to the tests |
| `pe` | PE files: `PeBuilder`, `ExportSpec` (moved from `nvmod-testkit`) |
| `bsa` | BSA archives: `BsaBuilder` (moved from `nvmod-testkit`) |
| `plugin_builder` | Plugin files as a tool wrote them, with an author field, masters and script records: `PluginBuilder`, `ScdaBuilder` (moved from `nvmod-testkit`) |
| `plugin_file` | Whole plugin files for the container reader: groups (nested), records, subrecords, size markers, compressed bodies with a good, missing or wrong checksum; a seeded random plugin (`generated`) |
| `menu` | Menu files: `Part`, one element after the other in code and as the text of a file; random menus with everything that the format has (`made_up`), and menus of a chosen size (`display`, `largest`, `list_of`) |
| `save` | Save files: `SaveBuilder` (moved from `nvmod-testkit`) |
| `case` | `case_sensitive`: whether a folder's file system tells names apart by case |
| `tempdir` | `TempDir`, a temporary folder removed on drop, and `write_file` |

Two pairs of modules look alike and are kept on purpose. `plugin::PluginBuilder` writes the smallest plugin that `nvdata-esm` reads, with a record count it controls; `plugin_builder::PluginBuilder` writes a plugin as a tool wrote it (author field, `master()` and `requires()`, script records). Their bytes differ (the `HEDR` version, the author field), so neither is a superset of the other. `tempdir::TempDir` is the scratch folder and `modfolder::ModFolder` fills a folder with loose files; a test uses a `ModFolder` inside a `TempDir`.

## Feature catalogue

`build.rs` generates `covers`, `ids` and `Id` from `catalogue/nvdata/` with the shared generator at `catalogue/tally_ids_gen.rs` (ADR 0033). A test of the family writes `use nvdata_testkit::{covers, ids};`. The catalogue holds the PE and BSA reading items (`formats.pe`, `formats.archives`, moved from `catalogue/nvmod/`) and the DDS and NIF items (`formats.meshes_and_images`, moved from `catalogue/lodwright/`). `lodwright-testkit` re-exports the `rng`, `image`, `golden` and `nif` generators and generates the ids of `catalogue/lodwright/` itself.

## Dependencies on the crates it serves

The testkit depends on a crate of the family only for an interface it must implement: `archive` implements `nvdata_vfs::ArchiveListing`. A crate that the testkit depends on uses the testkit from its `tests/` folder only, never from unit tests inside `src/`: there the crate is compiled a second time, and the testkit's types would belong to the other copy.

List the testkit under `[dev-dependencies]`, never as a normal dependency.

A whole fake install or a set that joins several families is built by [`nvdev-synth`](../nvdev-synth/README.md) on top of these helpers; see "Synthetic worlds" in `docs/testing.md`.
