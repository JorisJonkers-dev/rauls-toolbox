<!-- Ported-From: loot-rs@52dfb392bbfcb3f9b8eaa935bf38c47687e2c0b4 README.md -->
# loot-rs

> This page came with the code from the repository `loot-rs`, and its pictures are of that repository.
> "raul" on it is the old Toolbox. Here the code is in `crates/loot-*` ([the crates](../loot.md)), nothing is published yet, and the
> command that sorts a Profile is `raul-legacy sort`.

**loot-rs puts the mods of Fallout: New Vegas and Tale of Two Wastelands in a working load order.** Mods are loaded
one after another, and in the wrong order they can stop working properly. loot-rs sorts them with the
rules the [LOOT](https://loot.github.io/) community keeps for many mods.

<p align="center">
  <em>Picture, not carried into this repository: Your plugins in any order go through loot-rs, which applies the LOOT masterlist's rules and returns a working order</em>
</p>

## What you see

loot-rs sorts the **Load order** page of [raul](https://github.com/JorisJonkers-dev/rauls-trusty-toolbox). raul shows
every move and LOOT's messages first, and changes nothing until you press Apply.

<p align="center">
  <em>Picture, not carried into this repository: raul's Load order page: a preview of three moves with their groups and the masterlist's messages</em>
  <em>Picture, not carried into this repository: raul's Load order page when the plugins are already in the masterlist's order</em>
</p>

## What it does for you

- 🔢 **Sorts your mods** the way LOOT does, on Linux, Windows and macOS.
- 💬 **Warns you** with LOOT's messages: a missing file a mod needs, two mods that do not go together.
- 👀 **Only looks, never changes**: it reads your files, and raul asks you before the order is changed.

## How far along it is

Every LOOT feature on the list is in the catalogue `catalogue/loot/`, with its state. The tables of
[COMPATIBILITY.md](COMPATIBILITY.md) come from it.

## How it fits together

<p align="center">
  <em>Picture, not carried into this repository: raul and its five parts: nv-rs the game engine, nvmod-rs mods, loot-rs load order (this project), lodwright-rs distant view, ttwright-rs Tale of Two Wastelands</em>
</p>

loot-rs is one part of raul. As its own project it is tested on its own: on 3,300 made-up load orders it sorted
exactly as LOOT's own sorter does ([ORACLE.md](ORACLE.md)).

## Get it

The [old Toolbox](https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/releases/latest) has loot-rs built in. This
repository has no release yet. loot-rs also works on its own, inside another program or from the command line ([USAGE.md](USAGE.md)).

## Use as a crate

The library is the crate `loot-api` of this workspace. It is not on crates.io.

```rust
let sorted = loot_api::api::sort(load_order, masterlist, data_dir, options)?;
```

The contract is in [API.md](API.md). Cargo features of `loot-api` and `loot-cli`:

- `executable-versions` (on by default): `version()` and `product_version()` on executables and DLLs in masterlist
  conditions, through `loot-condition-interpreter`. `default-features = false` leaves it out, and the masterlist items
  that use it are then reported as unsupported.
- `serde` (off by default): `Serialize` for the sort output, with the keys of `loot-rs sort --json`.

`cargo build --release -p loot-cli` builds the command line program, `target/release/loot-rs`. The Rust version is in
the root `Cargo.toml` (`rust-version`).

## Learn more

- [Using loot-rs](USAGE.md): raul's Load order page, the library, the commands, what it does not do, downloads.
- [More detail](OVERVIEW.md): licence and origin, design notes, how it was tested, open questions.
- [Every LOOT feature and its state](COMPATIBILITY.md).

An independent port, not an official LOOT project. Licence: GPL-3.0, the licence of LOOT
([details and origin](OVERVIEW.md#licence-and-origin), [NOTICE.md](../../../notices/loot-rs/NOTICE.md)).
