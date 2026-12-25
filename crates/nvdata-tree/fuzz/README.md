# Fuzzing nvdata-tree

The directory is its own Cargo workspace, so `libfuzzer-sys` stays out of the shipped crates. Pull requests type-check the targets (`cargo xtask fuzz check`) and replay the seeds (`cargo xtask fuzz replay`). Locally, with a nightly toolchain:

```sh
cargo +nightly fuzz run --fuzz-dir crates/nvdata-tree/fuzz tree_file -- -max_total_time=60 -rss_limit_mb=2048
```

| Target | Calls | Beyond "does not panic" |
| --- | --- | --- |
| `tree_file` | `section::read`, `section::write` and `Tree::of` | The sections come back byte for byte, and every section without a meaning is where `left_out` says |

`seeds/` is made by the test `the_committed_fuzz_seeds_are_the_generated_ones` of `nvdata-tree`. `UPDATE_GOLDEN=1` writes the files anew.
