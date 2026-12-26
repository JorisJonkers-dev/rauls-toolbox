# Changes of the interface between the engine and code mods

One part for each version of `wit/mod.wit`, the newest first. Each line names what it is about as `cargo xtask contracts` prints it.

## 0.5.0

A mod can hold a form: a lamp, a door or a person. An engine with 0.5 still runs a mod that was built for 0.4.

- `mod.wit#/types/value/form`: a new case of a value, with the 64 bits of the id. What was `nothing` before because a mod had no value for it is a form now.
- `mod.wit#/host/form`: the interface `host` uses the type of a form for the two functions below.
- `mod.wit#/host/form-named`: a new function. It gives the form with a name like `Made Up.esp:000801`.
- `mod.wit#/host/form-name`: a new function. It gives the name of a form, which a mod can keep.

The rows for the data of a mod take a form where they took its number. `[[function]]` in the manifest can have the type `form`.

To move a mod: build it again with this version of the SDK, write `"0.5"` in `[requires]`, and hand a `FormId` to the functions for the data of the mod where it gave a number. The numbers in `News` are a `FormId` now too.

## 0.4.0

- `mod.wit#/package`: the package is `nvengine:code-mod` and was `nvengine:mod`. `mod` is a word of Rust, so no program in Rust could be built for the old name. No program was made for it, so nobody has to move.
