# nvbase-digest

SHA-256 of bytes and of anything that implements `std::io::Read`, as one digest type.

`Sha256` prints as 64 lower-case hex digits, parses from hex (either case) and is written as a hex string by serde. `Sha256Hasher` takes the bytes a piece at a time, for a caller that copies or cancels while it reads. The crate opens no files: a caller opens its own file and passes the reader.

No game knowledge. The only dependencies are the audited `sha2` and `serde`.
