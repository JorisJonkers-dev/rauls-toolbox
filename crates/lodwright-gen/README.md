# lodwright-gen

Library entry point of lodwright: generates the LOD files of a worldspace into an output folder.

Part of [lodwright-rs](https://github.com/JorisJonkers-dev/lodwright-rs), a clean-room terrain and object LOD
generator for Fallout: New Vegas. It is a library of that workspace: the crates are released together with one version
number, so use the same version of every `lodwright-*` crate you depend on.

```sh
cargo add lodwright-gen
```

The documentation, the contracts and the licensing map are in the repository. GPL-3.0-only (`src/trees.rs` is MPL-2.0, text in `LICENSE-MPL-2.0`).

## Role

`service`. It generates the LOD files of a worldspace into an output folder.

## Edge files

`src/assets.rs`, `src/correlation.rs`, `src/landmarks.rs`, `src/output.rs` and `src/verify.rs` read or write files.

## To tighten

Most of what these files do is reading the game's data and writing the output tree. That would move behind a seam,
implemented by an adapter for the file system, when `nvdata-vfs` and the tree writer exist.
