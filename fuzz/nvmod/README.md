# Fuzzing

Every parser of untrusted input has a target here (`fuzz_targets/`). The directory is its own Cargo workspace so
`libfuzzer-sys` stays out of the shipped crates. Pull requests only type-check the targets (`task fuzz:check`);
`.github/workflows/fuzz.yml` runs each one for ten minutes every Monday. Locally, with a nightly toolchain:

```sh
cargo +nightly fuzz run --fuzz-dir fuzz/nvmod pe_inspect -- -max_total_time=60 -rss_limit_mb=4096
```

Run it under `capped` (see docs/PRACTICES.md). Seeds are built in code, never taken from real game or mod files.

`seeds/<target>/` holds tiny hand-made inputs, one file per seed (`00`, `01`, ...): an empty file, one byte, and short
malformed headers or lines of the target's format. For `bsa_directory` and `pe_inspect` the first byte picks the mode,
so `\x01` alone is an unedited file made by the `nvdata-testkit` builder and the next seed edits one byte of it. The
pull request pipeline replays every seed through its target (`cargo xtask fuzz replay`), with no nightly toolchain.
