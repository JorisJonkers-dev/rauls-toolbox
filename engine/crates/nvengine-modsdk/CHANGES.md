# Changes of the interface between the engine and code mods

One part for each version of `wit/mod.wit`, the newest first. Each line names what it is about as `cargo xtask contracts` prints it.

## 0.4.0

- `mod.wit#/package`: the package is `nvengine:code-mod` and was `nvengine:mod`. `mod` is a word of Rust, so no program in Rust could be built for the old name. No program was made for it, so nobody has to move.
