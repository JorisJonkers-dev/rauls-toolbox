# Fuzzing nvdata-shapes

The directory is its own Cargo workspace, so `libfuzzer-sys` stays out of the shipped crates. Pull requests type-check the targets (`cargo xtask fuzz check`) and replay the seeds (`cargo xtask fuzz replay`). Locally, with a nightly toolchain:

```sh
cargo +nightly fuzz run --fuzz-dir crates/nvdata-shapes/fuzz plant_picture -- -max_total_time=60 -rss_limit_mb=2048 -timeout=10
```

| Target | Calls | Beyond "does not panic" |
| --- | --- | --- |
| `plant_picture` | `tuft`, `bent_card` and `tree` with the same picture | The limits of triangles stay, every number is finite and in its range, every triangle has corners that exist, and a tuft covers 95 of 100 parts of what is seen |

`seeds/` is made by the test `the_committed_fuzz_seeds_are_the_generated_ones` of `nvdata-shapes`: plants that code draws, a net, a maze and noise. `UPDATE_GOLDEN=1` writes the files anew.
