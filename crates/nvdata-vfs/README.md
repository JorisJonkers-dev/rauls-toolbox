# nvdata-vfs

The single source of file precedence. Given mod folders and archives, it says which one provides each game path. The engine's asset loading, the deployment of files for other engines and the conflict view all take their winners from here, so they cannot disagree.

This crate decides who wins. It does not read file contents, and it does not read archives: an archive is anything that implements `ArchiveListing` and gives its file names.

| Item | Purpose |
| --- | --- |
| `VPath` | A game path in its one folded form |
| `VfsBuilder` | Collects sources: loose folders, archives, the overwrite folder |
| `Vfs` | `winner(path)`, `providers(path)`, `write_target(path)`, `problems()` |
| `ArchiveListing` | What an archive reader must offer |

## The order

Lowest first; a later source wins.

1. Archives of the INI list, in list order.
2. The patch archive.
3. Archives that belong to plugins, in load order.
4. Loose folders, in mod priority order.
5. The overwrite folder.

- `[documented: mod manager behaviour]` Any loose file beats any archive.
- `[documented: mod manager behaviour]` Among loose folders, the mod with the higher priority wins.
- `[documented: mod manager behaviour]` Files written at run time go to an overwrite folder, which is read above every mod.
- `[hypothesis]` Among archives of the INI list, a later entry wins over an earlier one.
- `[hypothesis]` The patch archive sits above the INI list and below every plugin archive.
- `[hypothesis]` Among plugin archives, the archive of a later plugin wins.

Each hypothesis needs a capture from the original game before code outside this crate relies on it (docs/PLAN.md, section 8.6, item 8). Each is one line in `ArchiveTier` and in the tests, so a correction is one change.

## The third ordering input: override ranks

`VfsBuilder::override_ranks` takes a function the caller writes: for each file of each source it may answer an `OverrideRank` (a plain number, smaller is stronger). The caller computes it, for example from the picks of a Profile ([ADR 0054](../../docs/adr/0054-asset-groups-and-picks.md)); this crate knows nothing of what a rank means and depends on no `nvmod` crate. The tie rules:

1. A copy in the overwrite folder always wins; a rank on it is ignored.
2. A ranked copy beats every unranked copy, whatever kind of source holds either.
3. Of two ranked copies the smaller rank wins.
4. Copies of one rank, or both unranked, keep the order above: any loose file beats any archive, and later beats earlier inside one kind.

With no function, or one that answers `None` everywhere, nothing changes: the tests `with_every_rank_absent_the_winners_are_the_unranked_ones` (a property test against the old rule) and every older test hold. `Provider::rank` shows the rank a copy was given.

## Who asks

`nvmod-conflicts` (the conflict report, the virtual Data tree and the archive axes), `nvmod-deploy` (the Staging plan), `nvmod-plugins` (which Mod provides a plugin) and `nvmod-doctor` (the winner of a plugin DLL) take every winner and the order of the copies that lose from here; none keeps a rule of its own (plan section 8.6, [ADR 0054](../../docs/adr/0054-asset-groups-and-picks.md) point 5). They need four general inputs, none of which knows what an `nvmod` is:

| Input | Meaning |
| --- | --- |
| `loose_files`, `overwrite_files`, `overwrite_listing` | A loose folder or the overwrite folder given as a listing, with or without the place of each file on disk, for a caller that has already walked it and knows which files are game files. A listing for the overwrite folder replaces the walk of the folder given to `overwrite_folder`. |
| `pin_on_top(names)` | The sources named stay above every rank and every unpinned source, loose or archive; only the overwrite folder is above them; among themselves the usual order holds (a loose file beats an archive, a later source beats an earlier one). A generated mod is pinned. |
| `keep_native_plugins` | `.dll` files of loose folders are mounted like any other file instead of being ignored and reported, for callers that list or deploy files and never load them. |
| `Vfs::paths` | Every path with every copy, weakest first. |

The full order of strength of the copies of one path, weakest first: unranked copies in the usual order, ranked copies by rank (larger first), pinned copies in the usual order, the overwrite folder.

## The folding rule

A path is folded once, in `VPath::new`, and compared only in folded form:

1. `\` becomes `/`.
2. Empty parts and `.` parts are dropped.
3. Every character is replaced by its Unicode lower-case form (`str::to_lowercase`).

Refused: an empty path, an absolute path (leading separator or a drive letter), a part `..`, and control characters.

## Requirements of the plan, section 8.6

| # | Requirement | State |
| --- | --- | --- |
| 1 | Two orderings at once; loose beats archive | Done, tested |
| 2 | One folding rule; case collisions inside one mod reported | Done, tested |
| 2 | Unicode normalisation on macOS | Not done: needs normalisation tables, so a dependency |
| 2 | Windows-1252 names inside archives | Not here: the archive reader decodes names before it lists them |
| 3 | Refuse `..`, absolute paths, symlinks that leave the mod folder | Done, tested |
| 4 | Runtime writes go to an overwrite folder | Done, tested |
| 5 | A file index written with the plan; no full walk per start | Not done. `Vfs::winners` gives the data an index needs. |
| 6 | Opaque ids for Bevy asset paths | Engine side (`nvengine-assets`) |
| 7 | DLL plugins in mod folders ignored and reported | Done, tested |
| 8 | Unverified precedence tagged, captured before use | Tagged above; captures are not possible yet |

## Module moved from `lodwright-assets`

`lod_resolve` is the loose-over-archive resolver of lodwright: given what is on disk (loose files and archive listings) and the plugin list, which source supplies a game path, with the rule for archives that hold the same path (`ConflictRule`). It is a pure function of its inputs and it is not merged with `Vfs` yet: `docs/components/nvdata.md` (section "Readers that overlap") says where the two agree. `lod_resolve::vfs_order` returns the archives in the order a `Vfs` is given them to supply every path from the archive the resolver supplies it from (the load order of plugins, and under `ConflictRule::OverrideMarker` the `.override` rule: archives without the marker last-loaded first, then those with it in load order); `tests/readers_overlap.rs` checks that for any listing. It takes an opened archive from `nvdata_bsa::lod_reader`. Its unit tests use `nvdata_testkit` for `covers`, `ids` and the bytes of an archive (`lod_bsa`) only, so no type of this crate crosses into the testkit.

## Modules moved from `nvmod-formats`

`limited` reads a whole file with a size limit (edge file); `read_limited_from` is the same read of any reader, for tests and fuzzing. `subtree` lists the files a mod provides under one subtree, with bounded depth and count, without following symbolic links (edge file). Both are separate from `scan`, the walk of the mount sources.

## Fuzzing

The bounded read takes untrusted files. The target `vfs_read_limited` of [`fuzz/nvdata`](../../fuzz/nvdata/) calls it; `parser = true` in the manifest says so.
