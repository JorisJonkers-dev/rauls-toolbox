# nvdata-dds

DDS writing with legacy headers, resize, mip chains and BC1, BC3 and BC5 encoding, with a decoder for tests and a reader of block-compressed and uncompressed (16, 24, 32 bit) textures.

Part of the `nvdata` family (file formats); it came from [lodwright-rs](https://github.com/JorisJonkers-dev/lodwright-rs), a clean-room terrain and object LOD
generator for Fallout: New Vegas. It is a library of that workspace: the crates are released together with one version
number, so use the same version of every crate of this repository you depend on.

```sh
cargo add nvdata-dds
```

The documentation, the contracts and the licensing map are in the repository. GPL-3.0-only.

## Role

`domain`. It works on bytes and images in memory; no input or output.
