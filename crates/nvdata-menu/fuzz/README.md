# Fuzzing nvdata-menu

The directory is its own Cargo workspace, so `libfuzzer-sys` stays out of the shipped crates. Pull requests type-check the target (`cargo xtask fuzz check`) and replay the seeds (`cargo xtask fuzz replay`). Locally, with a nightly toolchain:

```sh
cargo +nightly fuzz run --fuzz-dir crates/nvdata-menu/fuzz menu_file -- -max_total_time=60 -rss_limit_mb=4096
```

| Target | Calls | Beyond "does not panic" |
| --- | --- | --- |
| `menu_file` | `MenuDoc::read` and `MenuDoc::read_piece` for a menu with the files that it puts in, and `Inventory::add` | No limit is passed. Every element is reached once from the one around it, and lies no deeper than the document says |

`seeds/<target>/` is made by the test `the_committed_fuzz_seeds_are_the_generated_ones` of `nvdata-menu`. `UPDATE_GOLDEN=1` writes the files anew.
