# Fuzzing nvsim-menu

The directory is its own Cargo workspace, so `libfuzzer-sys` stays out of the shipped crates. Pull requests type-check the target (`cargo xtask fuzz check`) and replay the seeds (`cargo xtask fuzz replay`). Locally, with a nightly toolchain:

```sh
cargo +nightly fuzz run --fuzz-dir crates/nvsim-menu/fuzz tiles -- -max_total_time=60 -rss_limit_mb=4096
```

| Target | Calls | Beyond "does not panic" |
| --- | --- | --- |
| `tiles` | `TileTree` made from a menu file, then values, rows, pieces, clicks and paths in any order | The tree stays within its limits, every place is a number, every path that is given leads back to its tile, and it settles after a bounded number of steps |

`seeds/<target>/` is made by the test `the_committed_fuzz_seeds_are_the_generated_ones` of `nvsim-menu`. `UPDATE_GOLDEN=1` writes the files anew.
