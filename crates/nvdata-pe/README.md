# nvdata-pe

Bounded, read-only inspector of PE files (NVSE plugin DLLs, game executables) that never executes them.

Role: service. It inspects PE files from bytes or a reader; only `src/source.rs` (the file reader) does input and output.

Edge files: `src/source.rs`.

## To tighten

- The crate would become a domain crate. `FileSource` and `inspect_file` would move to the callers (`nvmod-doctor`, `raul-jobs`) or an adapter, which leaves `inspect_bytes` and `inspect` over a `ReadAt`.

Seeded from the `nvmod-rs` repository (ledger `ports/ledger/nvmod-rs/nvmod-pe.toml`). Moved to the data family from `nvmod-*`. See [docs/components/nvdata.md](../../docs/components/nvdata.md).

## A name that cannot be read

The export table and the import table are read name by name. A name that is longer than `MAX_NAME` bytes, that is not closed, that lies outside the file, or whose ordinal is out of range is left out, and the other names stay. One line of `PeReport::issues` says how many of how many names were left out, and why. An import list that ends before its closing entry, or that is longer than `MAX_IMPORT_DLLS`, keeps the names before that place, and a line says after how many entries it ended. A table whose directory cannot be read, or that declares more than `MAX_EXPORT_NAMES` names, is reported as a whole and reads as empty.

## The version resource, read two ways

`inspect` is lenient: a version resource it cannot read adds a line to `PeReport::issues`, and the rest of the report stays valid. `PeReport::product_version_string` is the `ProductVersion` string of the resource up to its first zero (the text the game's own tools show; not part of the JSON the tools print), where `product_version` is the fixed part.

`version_block` is strict: the raw, validated `VS_VERSIONINFO` block of an image, or a refusal with the reason as a sentence. It is for a caller that hands the block to another parser: `loot-api` writes it into a minimal image (`PeSpec`) and gives that to `loot-condition-interpreter`, whose own PE reader trusts the file. Every size is checked against fixed limits and against the file. `product_version_string(block)` is the walk to the string, refusing lengths that do not fit. The two ways share the resource walk and the address mapping. The strict one reads the headers by its own, stricter rules (a PE offset below 64 is allowed there, an optional header of any size, a section with no virtual size holds nothing); those rules are what the loot conditions had, and are kept so that no image that was read before is read differently.

`PeSpec` and `version_block_bytes` build small images with a version resource, for tests and for that one caller. The code of `version_block`, `product_version_string` and `PeSpec` came from `loot-core` (`exe_version`, ledger `loot-rs`); `inspect` is the reader of `nvmod-pe`.
