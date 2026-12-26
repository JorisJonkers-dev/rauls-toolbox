# Fuzzing nvdata-face

The directory is its own Cargo workspace, so `libfuzzer-sys` stays out of the shipped crates. Pull requests type-check the targets (`cargo xtask fuzz check`) and replay the seeds (`cargo xtask fuzz replay`). Locally, with a nightly toolchain:

```sh
cargo +nightly fuzz run --fuzz-dir crates/nvdata-face/fuzz face_files -- -max_total_time=60 -rss_limit_mb=2048
```

| Target | Calls | Beyond "does not panic" |
| --- | --- | --- |
| `face_files` | `FaceMesh::read`, `Shapes::read`, `Colours::read` or `Controls::read`; the first byte picks which | Every corner names a vertex or a point that is there, every move is finite, and what reads comes back the same from a file of its own |

`seeds/` is made by the test `the_committed_fuzz_seeds_are_the_generated_ones` of `nvdata-face`. `UPDATE_GOLDEN=1` writes the files anew.
