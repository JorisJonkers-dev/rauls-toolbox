# Fuzzing nvsim-save

The directory is its own Cargo workspace, so `libfuzzer-sys` stays out of the shipped crates. Pull requests type-check the targets (`cargo xtask fuzz check`) and replay the seeds (`cargo xtask fuzz replay`). Locally, with a nightly toolchain:

```sh
cargo +nightly fuzz run --fuzz-dir crates/nvsim-save/fuzz save_file -- -max_total_time=60 -rss_limit_mb=4096
```

| Target | Calls | Beyond "does not panic" |
| --- | --- | --- |
| `save_file` | `SaveFile::read`, and `SaveFile::read_without` for the sections that it refuses | A file of the present version that reads is written again byte for byte, and one of version 1 is written in the present version with the same content. A section that is left out is in the list of those, and the save with that list can be read. After an odd first byte the target puts the head in a frame with the right digest, because no fuzzer finds a SHA-256 |
| `section` | `SectionReader`, through a section with a value of every kind | A section that reads is written again byte for byte, also after two steps from an older version that only move a number about, and every form in it has the same key again after a trip through a session id |

`seeds/<target>/` is made by the test `the_committed_fuzz_seeds_are_the_generated_ones` of `nvsim-save`. `UPDATE_GOLDEN=1` writes the files anew.
