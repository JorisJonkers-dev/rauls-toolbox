# ttwright-core

The models of a TTW and MPI install: the manifest, its assets, locations and checks, the install configuration, and
the safe join of a package-relative path to a base folder.

Part of [ttwright-rs](https://github.com/JorisJonkers-dev/ttwright-rs), a Rust installer for Tale of Two Wastelands and
other MPI packages, a rewrite of [SulfurNitride/TTW_Linux_Installer](https://github.com/SulfurNitride/TTW_Linux_Installer).
The crates are released together with one version number, so use the same version of every `ttwright-*` crate you depend on.
You need your own copy of the games; no game files are included.

Role: `domain`. The crate does no input or output: it holds plain values and the functions over them. The methods that
read or write files (`InstallConfig::validate`, `from_file`, `save_to_file`) live in `ttwright-api`, as the trait
`InstallConfigFiles`.

```sh
cargo add ttwright-core
```

The source of the crate is a rewrite of SulfurNitride/TTW_Linux_Installer; see `ORIGIN.md`, which also covers the
other `ttwright-*` crates.

## To tighten

The planning code of `services/install/` that only computes (the hash functions of the file verifier, the Steam
library parsers of the game detector, the variable and verb helpers of the preflight) still sits in `ttwright-api`
inside files that also do input and output. Moving each behind a file of its own would bring them into this crate.

GPL-3.0-only.
