# nvdata-nif

Clean-room generic reader and writer for the NIF 20.2.0.7 container, with typed shape blocks.

Part of the `nvdata` family (file formats); it came from [lodwright-rs](https://github.com/JorisJonkers-dev/lodwright-rs), a clean-room terrain and object LOD
generator for Fallout: New Vegas. It is a library of that workspace: the crates are released together with one version
number, so use the same version of every crate of this repository you depend on.

```sh
cargo add nvdata-nif
```

The documentation, the contracts and the licensing map are in the repository. GPL-3.0-only.

## Role

`domain`. It reads and writes the container from and to bytes; no input or output.
