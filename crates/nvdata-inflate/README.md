# nvdata-inflate

zlib decoding with a report of the trailer, a reader of the first bytes of a stream, and an encoder that stores without
compressing. The streams in the game's plugins (a compressed record body), archives and saves are zlib streams.

Role `domain`: bytes or a reader in, bytes or an error out; no file access. The stream layout is in
[`specs/inflate/zlib-streams.md`](../../specs/inflate/zlib-streams.md).

| Function | Does |
| --- | --- |
| `zlib_decompress_ex(input, expected_len)` | Inflates, and returns a `Trailer`: `Verified`, `Missing` (no Adler-32), `Mismatch` (a wrong one, tolerated only when the size is right) or `Extra` (bytes after the checksum) |
| `zlib_decompress(input, expected_len)` | The same, but a missing or wrong trailer is an error |
| `zlib_prefix(reader, out)` | Fills `out` with the first decoded bytes; reads the reader in 4 KiB chunks |
| `zlib_store(data)` | A zlib stream of stored blocks, for writing a changed record back |
| `inflate_raw`, `adler32` | The raw deflate step and the checksum |

## Limits on untrusted input

- The output is limited by the declared size (`expected_len`), or by `MAX_UNSIZED_OUTPUT` (256 MiB) when none is given. A declared size reserves memory only as far as the input could plausibly expand (64 to 1), so a stream that claims 4 GiB costs nothing.
- No input panics: every cut of a stream, noise after a valid header and every flipped byte are tests.
- A header with another method, a window above 32 KiB, a failing check value or a preset dictionary is refused.

## Where it comes from

Ported from NVForever's `fnv-inflate` (GPL-3.0-or-later; commit in `ports/ledger/nvforever/nvforever-inflate.toml`, notices in `notices/nvforever/`), kind `adapted`. What changed: errors are this crate's own enum with a hand-written `Display` (no `thiserror`); the Adler-32 is computed in `adler.rs` (no `adler2`); the size of an unsized stream is capped at 256 MiB instead of 2 GiB; limits and sizes are checked conversions; the reference vectors are generated at test time instead of read from files. The `license` field is `GPL-3.0-only AND GPL-3.0-or-later`: the files that carry NVForever's code say so in their header, `adler.rs` and `tests.rs`'s additions are this repository's.

## Other zlib code in this repository

Four other places inflate zlib streams, each with its own limits: `nvdata-esm` (`scripts`, `flate2`), `nvdata-bsa` (`lod_reader`, `miniz_oxide`, claimed size checked), `lodwright-core` (`plugin`, `miniz_oxide`, tolerates a wrong checksum) and `raul-drivers` (`addons/plugin`, `flate2`). This crate is the better base: it is the one that tells a missing or wrong trailer from damage. Moving the callers is follow-up work, one crate at a time (listed in the port report of the pull request).

## Fuzzing

`parser = true`. The target `zlib_stream` of [`fuzz/nvdata`](../../fuzz/nvdata/) checks the trailer report against the checksum, the prefix reader against the whole decoder, and the stored encoder against the decoder.
