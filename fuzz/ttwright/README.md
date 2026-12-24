# Fuzzing

Three targets, each built on every pull request that touches them (`cargo xtask fuzz check`), run on its
committed seeds (`cargo xtask fuzz replay`) and fuzzed for a minute each night (`.github/workflows/nightly.yml`):

| Target | Reads |
| --- | --- |
| `mpi_package` | an MPI package (a TES4 archive) from memory, `MpiStore::from_bytes`. An odd first byte puts the archive signature in front of the rest |
| `bsa_archive` | a file from a game archive (BSA) in memory, `BsaHandler::extract_from_bytes` |
| `manifest` | an MPI manifest: assets, the profile choice, locations, variables and archive targets |

Run one locally with nightly Rust and cargo-fuzz:

```sh
cargo +nightly fuzz run --fuzz-dir fuzz/ttwright mpi_package -- -max_total_time=60
```

`seeds/<target>/` holds tiny hand-made inputs: an empty file, one byte and a short malformed header. A
seed that found a fault stays (`04`: a file table with a size that is too small, made by the fuzzer). No game data
or MPI package is used as a seed, and a seed never starts with a game file's signature (`cargo xtask guard`).
