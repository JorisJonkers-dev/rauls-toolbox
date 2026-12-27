# Fuzzing nvdata-script-compile

The directory is its own Cargo workspace, so `libfuzzer-sys` stays out of the shipped crates. Pull requests type-check the targets (`cargo xtask fuzz check`) and replay the seeds (`cargo xtask fuzz replay`). Locally, with a nightly toolchain:

```sh
cargo +nightly fuzz run --fuzz-dir crates/nvdata-script-compile/fuzz script_text -- -max_total_time=60 -rss_limit_mb=2048
```

| Target | Calls | Beyond "does not panic" |
| --- | --- | --- |
| `script_text` | `Compiler::compile`, with the real catalogue and a few made-up forms | The problems stand in the order of the text and inside it, one alone when the script is in the extended language; a program names no variable and no entry of the reference list that is not there |

The first byte of an input says what kind of script it is, and the rest is its text. `seeds/` holds made-up scripts, written by hand.
