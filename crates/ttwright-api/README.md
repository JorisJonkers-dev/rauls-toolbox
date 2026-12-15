# ttwright-api

The TTW and MPI install service: the install runner, the manifest preflight, the resume journal, cancel and progress,
the MPI and BSA archive code, the checks and the game detection.

Part of [ttwright-rs](https://github.com/JorisJonkers-dev/ttwright-rs), a Rust installer for Tale of Two Wastelands and
other MPI packages, a rewrite of [SulfurNitride/TTW_Linux_Installer](https://github.com/SulfurNitride/TTW_Linux_Installer).
The crates are released together with one version number, so use the same version of every `ttwright-*` crate you depend on.
You need your own copy of the games; no game files are included.

Role: `service`. It reads and writes files only in its edge files, which `Cargo.toml` names under `edge`.

```sh
cargo add ttwright-api
```

The library entry point is `ttwright_api::api::install`.

## Seam

The install needs media work: turning assets into files (copy, patch, audio conversion, archive writing) and checking
the audio parameters a manifest asks for. The service owns that need as the trait `AssetMedia` (with `AssetRun` and the
request `AssetJob`) in `src/media.rs`. `ttwright-media` implements it and `ttwright-cli` wires the two, so `api::install`
and `run_install` take the implementation as an argument.

## Edge files

`src/api.rs`, `src/app/install_runner.rs`, `src/app/journal.rs`, `src/config_files.rs`, the archive writer manager, the
extraction and the MPI files under `src/services/archive/`, `src/services/install/` (file attributes, file verifier, game detector, manifest loader,
post commands) and `src/services/runtime/` (containment, case-insensitive file lookup).

## Unsafe

This crate does not `#![forbid(unsafe_code)]`: one file uses `unsafe`, for a call the safe standard library does not
cover. The crate keeps `unsafe_op_in_unsafe_fn = "deny"`.

- `src/services/install/file_verifier.rs`: `libc::statvfs` (and `MaybeUninit::assume_init` on its result) reads the
  free space of the target folder on Unix.

## To tighten

- Most of the install files are edge files. The decisions in them (what the checks compare, which game copy is
  detected, what a resume skips) would move into pure files, leaving only the reads and writes in the edge.
- `services/archive/bsa/` moved in part to `nvdata-bsa` (module `installer_archive`: `BsaBuilder`, `StreamingBsaBuilder`,
  `get_bsa_file_sizes`; this crate re-exports them under their old paths). `BsaHandler` (extraction, asks `SystemMemory`) and
  `BsaWriterManager` (checks every output path with `Containment`) stay: each needs a type of this crate. Moving them
  means giving the memory reading and the containment a seam first. `services/archive/mpi/` is the format of an MPI
  package, not of the game, and stays.
- The `statvfs` call could move behind the seam into `ttwright-media`, which would leave this crate free of `unsafe`.

GPL-3.0-only.
