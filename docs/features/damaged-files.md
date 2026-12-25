# Damaged files

Summary: what the readers of game files, plugins, saves, textures, meshes and lists do with a file that is damaged, cut off or made to do harm.

Files come from the game, from mods and from programs that stopped halfway. The readers of the `nvdata` crates treat
each one as if a stranger made it. A damaged file never stops a program and never makes it use much memory or time.

## State

Built for the kinds of file in the table below.

## How to use it

Nothing to call. Raul, the Doctor, the sorter and the LOD tools read every file this way. An example: the Doctor on a
DLL with one export name it cannot read.

```text
exports: 1 of 4 names could not be read: name is longer than 256 bytes (1)
```

The DLL is still known as an NVSE plugin, because the other three names were read.

## What happens

Three rules hold for every reader:

1. **What can be read is given, and what is left out is said.** Where the parts of a file do not depend on each other,
   one bad part does not hide the others.
2. **A size in a file is a claim.** It is compared with the bytes that are there, and with a limit of the reader, before
   memory is used for it.
3. **A message names the place and not the content.** It gives the field, the line or the offset, and what was
   expected. It never repeats bytes or text from the file.

| File | When it is damaged |
| --- | --- |
| Program files (`.exe`, `.dll`) | A name in the export or import table that cannot be read is left out and counted, with the reason. An import list with no end keeps the names before the place where it breaks. The product version ends at its first zero. |
| INI files and plugin lists (`loadorder.txt`, `plugins.txt`) | A line that is not a header, a key or a name is passed over; the plugin lists report it with its line number. A file of some megabytes is read in the time its length needs: twice the length, twice the time. |
| The list of locked plugins (`lockedorder.txt`) | The file is refused, so that the next write drops no lock. The message gives the line number and what was expected, and does not repeat the line. |
| Scripts of a plugin | A damaged record is passed over and counted; a record or group whose size does not fit ends the group around it. The report says how many scripts were read, how many records were not, and at which byte the scan ended early. All records together may unpack to 4 GiB, and 64 MiB of compiled scripts are kept. |
| Fields of a record | A subrecord that does not fit its layout, or that would give more than 1 048 576 values, is an error that names the field and the element. Its bytes are kept and the other subrecords are read. One record gives at most twice as many values. |
| Meshes (`.nif`) | The mesh is refused. The message names the block, its place in the file and the place inside it. A mesh with more than 65 536 blocks is refused, and so is an object LOD mesh that names a shape or its vertices twice. |
| Textures (`.dds`) | A tool that needs the largest level only, such as the LOD generator, reads it when a smaller level is cut off or the level count is wrong. What needs every level refuses the file. The message names the part that is missing or the field that is wrong, with its place. See [reading textures](texture-reading.md). |
| Header of a plugin | The plugin is refused, and the message says whether the file is no plugin, ends inside its header, or has a header larger than the 4 MiB that are read. |
| Saves (`.fos`) | The header and the plugin list are not read. The message names the field: where a divider is missing, which size is over its limit, or in which part the file ends. Only the first 16 MiB are read, and a part that ends after them is not called cut off. |

## Limits and known faults

- The older `nvmod nvse-usage` does not show which plugins could not be read whole; its counts are then too low. `raul
  inspect nvse-usage` names each of them.
- The plugin sorter keeps the words of LOOT for a plugin header it cannot read. They show the first four characters of
  the file, and do not tell a header over the limit from one that is cut off.
- A limit can refuse a sound file that is larger than any file seen so far. The message then names the limit, so that
  it can be raised.

## Where it lives

- Component [nvdata](../components/nvdata.md); every limit is a named constant of the crate, with the reason for its
  size.
- `crates/nvdata-pe` (program files), `crates/nvdata-ini`, `crates/nvdata-loadorder` (plugin lists and locks),
  `crates/nvdata-esm` (plugins and their scripts), `crates/nvdata-records` (the fields of a record),
  `crates/nvdata-nif` (meshes), `crates/nvdata-dds` (textures), `crates/nvdata-fos` (saves).
- Fuzz targets: `fuzz/nvdata/`, `fuzz/lodwright/` and `fuzz/nvmod/`, with seeds that `cargo xtask fuzz replay` runs.
