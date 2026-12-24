<!-- Ported-From: ttwright-rs@4316ba5e5df69375bc9e3ea06934f7064f448820 docs/OVERVIEW.md -->
# ttwright in more detail

The [README](README.md) is the short version. This page has where ttwright comes from, why it is its own
project, and how to build it. It came with the code from the repository `ttwright-rs`; here the code is in
`crates/ttwright-*`.

## Origin

ttwright-rs is the JorisJonkers-dev rewrite of
[SulfurNitride/TTW_Linux_Installer](https://github.com/SulfurNitride/TTW_Linux_Installer) by Sulfur Nitride and
its contributors, whose history and GPL-3.0-only licence it keeps. See [ORIGIN.md](../../../crates/ttwright-core/ORIGIN.md) for how upstream changes
are ported. Report problems with this repository here, not upstream.

## Why it was a separate project

ttwright was one of the Components raul is made of, next to [nv-rs](https://github.com/JorisJonkers-dev/nv-rs),
[nvmod-rs](https://github.com/JorisJonkers-dev/nvmod-rs), [loot-rs](https://github.com/JorisJonkers-dev/loot-rs) and
[lodwright-rs](https://github.com/JorisJonkers-dev/lodwright-rs). Each did one job, was tested on its own and
released on its own schedule; raul linked them into one program and shipped one tested set. Here `raul-legacy` links the
installer as crates of this workspace (through `ttwright_api::api`).

## Building

The Rust version is in `rust-toolchain.toml`. The MP3 and Vorbis encoders need `make`, a C compiler and `pkg-config`.

```sh
cargo build --release -p ttwright-cli   # target/release/ttwright
cargo xtask check ttwright              # format, clippy, tests and the rules for these crates
```

The crates are listed on [their page](../ttwright.md). `ttwright_api::api` is the entry point a program links: a typed job
and result, progress events, cancel and resume, and errors with `copy_text()`. The `ttwright` command is a wrapper over
it.

Upstream's author has a [Ko-Fi](https://ko-fi.com/sulfurnitride) and a [Discord](https://discord.gg/9JWQzSeUWt).
