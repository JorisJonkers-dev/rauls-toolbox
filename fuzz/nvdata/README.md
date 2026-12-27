# Fuzzing nvdata

The parsers of the `nvdata` component that read untrusted bytes have a target here (`fuzz_targets/`). The directory is its own Cargo workspace so `libfuzzer-sys` stays out of the shipped crates; its `Cargo.lock` holds the same versions as the root lock for every package both resolve. Pull requests type-check the targets (`cargo xtask fuzz check`) and replay the seeds (`cargo xtask fuzz replay`); the scheduled run fuzzes each target for a while. Locally, with a nightly toolchain:

```sh
cargo +nightly fuzz run --fuzz-dir fuzz/nvdata read_header -- -max_total_time=60 -rss_limit_mb=4096
```

| Target | Calls | Beyond "does not panic" |
| --- | --- | --- |
| `read_header` | `nvdata_esm::read_header` | A header that reads reports a master count that fits the input: 24 bytes of record header and 6 for each master. An odd first byte puts the plugin signature in front, so that no seed has to start with it |
| `plugin_file` | `nvdata_esm::Plugin`, `container::{parse_nodes, write_nodes}`, `scripts::visit_compiled_scripts`, `script_units::visit_units` | A file that reads as a plugin writes back to exactly the input; every record's payload and subrecords are walked without a panic. Limits are lowered so that a bomb costs little. The scan of the compiled scripts keeps to its limits, and names a place inside the file for what it left out. An odd first byte puts `TES4` in front |
| `font_files` | `nvdata_font::{Font, Sheet}` | Every letter of a text stands in one line, once and in its order, and what is left out between two lines is blank; every place is a number; a sheet has four bytes for each pixel of its size. An even first byte is followed by a sheet, an odd one by the head of a table, up to four letters that fill it, and a text |
| `zlib_stream` | `nvdata_inflate::zlib_decompress_ex`, `zlib_prefix`, `zlib_store` | A stream that reads with a declared size has exactly that size; a verified trailer is the Adler-32 of the output at the place the report says; the strict call accepts exactly the verified and the extra-bytes streams; the prefix reader agrees with the whole decoder; stored data reads back. Bit 0 of the first byte gives the stream a declared size (the next two bytes), bit 1 puts a plain zlib header in front |
| `text_decode` | `nvdata_text::decode` | Valid UTF-8 comes back unchanged (less a byte order mark); anything else is one character per byte and encodes back to the same bytes |
| `text_lines` | `nvdata_text::lines` | One line more than there are line feeds, none holds a line feed, and the lines are no longer together than the text |
| `script_group` | `nvdata_script::parse_group` | A group that reads carries its name, and every row carries the group's name and origin, has that origin among its own, and begins on a line of the text that is not before the row ahead of it. The first byte is the length of the name |
| `vfs_read_limited` | `nvdata_vfs::limited::read_limited_from` | The input is given back whole; an input that starts with a zero byte also reads a reader of a length within three bytes of the limit, which is read up to the limit and refused beyond it |
| `far_land` | `nvdata_lod`: `files`, `names::parse`, `settings`, `trees`, `kinds`, `block` | The first byte picks the kind of file. A name that is taken gives itself back, what stays after the strays are out lies on one grid, and the four finer blocks of each lie in it; settings write back to the input; every tree of a list is either there or counted; a block that reads has what it is there for |
| `record_table` | `nvdata_records::table`, `nvdata_resolve::RecordTable` | Three plugins of one load order give the same table and the same problems in two orders of reading; the versions of a record are in load order and the last one counts; the limits hold; every version that was kept is there to read. For each plugin a byte for the mode, two for the length and then its bytes; an odd mode puts `TES4` in front |

`seeds/<target>/` holds tiny hand-made inputs, one file per seed (`00`, `01`, ...): an empty file, one byte, and short malformed inputs of the target's format. Seeds are written by hand, never taken from real game or mod files, and none starts with a game file's signature.
