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
request `AssetJob`) in `src/media.rs`. `ttwright-media` implements it and `raul-drivers` wires the two, so `api::install`
and `run_install` take the implementation as an argument.

## Edge files

`src/api.rs`, `src/app/install_runner.rs`, `src/app/journal.rs`, the archive writer manager, the
extraction and the MPI files under `src/services/archive/`, `src/services/install/` (file attributes, file verifier, game detector, manifest loader,
post commands) and `src/services/runtime/` (containment, case-insensitive file lookup).

## To tighten

- Most of the install files are edge files. The decisions in them (what the checks compare, which game copy is
  detected, what a resume skips) would move into pure files, leaving only the reads and writes in the edge.
- `services/archive/bsa/` moved in part to `nvdata-bsa` (module `installer_archive`: `BsaBuilder`, `StreamingBsaBuilder`,
  `get_bsa_file_sizes`; this crate re-exports them under their old paths). `BsaHandler` (reads one file, or the names) could
  follow. `BsaWriterManager` stays: the path it gives an archive is checked with `Containment`, a type of this crate. `services/archive/mpi/` is the format of an MPI
  package, not of the game, and stays.

GPL-3.0-only.
