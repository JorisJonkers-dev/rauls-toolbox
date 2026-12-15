# nvdata-text

Decodes the text files that mods and tools wrote: UTF-8 when valid, else Windows-1252, with a leading byte order mark dropped; the inverse for Windows-1252; and a line splitter that drops a trailing carriage return.

Role: domain. Bytes and text in, text out; no input and output. The bounded read of a file is `nvdata_vfs::limited`.

Moved from `nvmod-formats` (`text.rs`), which was split by what is general (ledger `ports/ledger/nvmod-rs/nvmod-formats.toml`). Used by `nvdata-ini`, `nvdata-fos`, `nvdata-loadorder` and the mod manager. See [docs/components/nvdata.md](../../docs/components/nvdata.md).

## Fuzzing

Decoding and line splitting take untrusted bytes. The targets `text_decode` and `text_lines` of [`fuzz/nvdata`](../../fuzz/nvdata/) call it; `parser = true` in the manifest says so.
