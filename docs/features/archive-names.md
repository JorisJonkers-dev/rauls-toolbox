# Names in an archive

Summary: one rule spells the path of every file of a BSA archive, in every reader of `nvdata-bsa`, and `get_bsa_file_sizes` reads through the same reader.

Every reader of the directory of an archive is a view of one parse (`lod_reader::read_index`). Until the owner's
decision of 2026-12-15 the views spelled names three ways. Now one function (`lod_path::fold_into`, with `join` for a
whole path) is the only place that decides.

## State

Built.

## How to use it

Nothing to call: `read_bytes`, `lod_reader::Archive`, `sorter_index` and the size query of the installer
(`installer_archive::get_bsa_file_sizes`) give the spelling below. `lod_path::normalise` applies the rule to a path a
caller supplies, so that a lookup finds what the archive lists.

## What happens

The rule, applied to a folder name and to a file name each on its own, then joined by `\` (and `/` in `read_bytes`,
which spells paths for the prepared mods):

1. Slashes (`/` and `\`) at both ends of the name are dropped. A part that is empty after that (the root folder, which
   an archive may store as an empty name) is left out with its separator.
2. Every other `/` becomes `\`.
3. ASCII letters become lower case. Every other byte, a non-ASCII one included, stays as it is. Names that are not
   text are read lossily after this step, so the result never depends on it.

The choice of ASCII only is `[hypothesis]`: the format documentation names lower-case names and says nothing of other
letters.

`get_bsa_file_sizes` opens the archive with the shared reader (versions 103, 104 and 105), looks each wanted path up
by this rule (and, as before, in the folder `.` where the installer's builder files a root file), and returns the stored
size without an embedded path; for a compressed file the stream (without its 4-byte length word) times three, as before.
A wanted path that is not in the archive, or whose entry lies outside the archive, is left out.

### Results that changed

For every archive the family writes and the game's own archives nothing changed (the oracle test compares the new query
with the `ba2` one on generated archives). It changed for these inputs, each a bug of the old difference:

| Reader or query | Input | Before | Now |
| --- | --- | --- | --- |
| `read_bytes` | a name with a slash at the end of a folder name | kept the slash | trimmed |
| `read_bytes` | a non-ASCII upper-case letter | folded to lower case | kept |
| `lod_reader::Archive` | slashes at the ends of the folder or file name, inside the joined path | trimmed only at the ends of the whole path | trimmed at both ends of each part |
| `get_bsa_file_sizes` | an archive whose name hashes are zero (tables-only archives written by generators) | found nothing | finds the files |
| `get_bsa_file_sizes` | the path `./top.txt` of a root file | found nothing (only `top.txt` found it) | found, like `top.txt` |
| `get_bsa_file_sizes` | a name that differs only by a non-ASCII case | folded by Unicode | not folded |
| `get_bsa_file_sizes` | an archive `ba2` refuses and the directory reader takes | sizes counted an embedded path | sizes do not count it, as on the `ba2` path |
| `get_bsa_file_sizes` | an entry with an embedded path longer than the entry | a size | left out |
| `sorter_index` | none | | none |

## Limits and known faults

- Windows paths with drive letters or `..` are not an archive's business and are not touched.
- The installer's builders still write through `ba2` (`BsaBuilder`, `StreamingBsaBuilder`), which stays a dependency of
  `nvdata-bsa`.

## Where it lives

- Crate [`nvdata-bsa`](../../crates/nvdata-bsa/): `src/lod_path.rs`, `src/lod_reader.rs`, `src/installer_archive/sizes.rs`.
  Component [nvdata](../components/nvdata.md), section "Readers that overlap".
- Tests: the unit tests of `lod_path`, `crates/nvdata-bsa/tests/readers_overlap.rs`.
