# loot-cli

The program `loot-rs` (`[[bin]] name = "loot-rs"`), role `app`: it parses the command line, reads the files named on
it and calls `loot-api` (`check`, `sort`, `contracts`). The text and JSON output of a report is in its `render`
module. The library part exists so that `main` is a thin shell and every command is testable without spawning the
binary. It has no seam and no edge files (an app is free to read and write).

The rest of this page is the description of the project the crate came from.

# loot-rs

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

Every LOOT feature on the list, and how many are built and tested. The picture is redrawn each time a change lands.

<p align="center">
  <em>Picture, not carried into this repository: Feature catalogue: implemented and covered per area</em>
</p>

## How it fits together

<p align="center">
  <em>Picture, not carried into this repository: raul and its five parts: nv-rs the game engine, nvmod-rs mods, loot-rs load order (this project), lodwright-rs distant view, ttwright-rs Tale of Two Wastelands</em>
</p>

loot-rs is one part of raul. As its own project it is tested on its own: on 3,300 made-up load orders it sorted
exactly as LOOT's own sorter does ([docs/ORACLE.md](docs/ORACLE.md)).

## Get it

**[Download raul](https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/releases/latest)**: loot-rs is built in.
Written in Rust, it also works on its own, inside another program or from the command line ([docs/USAGE.md](docs/USAGE.md)).

## Use as a crate

```sh
cargo add loot-api
```

```rust
let sorted = loot_api::api::sort(load_order, masterlist, data_dir, options)?;
```

The contract and the semver policy are in [docs/API.md](docs/API.md). Cargo features:

- `executable-versions` (on by default): `version()` and `product_version()` on executables and DLLs in masterlist
  conditions, through `loot-condition-interpreter`. `default-features = false` leaves it out, and the masterlist items
  that use it are then reported as unsupported.
- `serde` (off by default): `Serialize` for the sort output, with the keys of `loot-rs sort --json`.

`cargo install loot-rs` installs the command line program. The minimum Rust version is in `Cargo.toml`
(`rust-version`).

## Learn more

- [Using loot-rs](docs/USAGE.md): raul's Load order page, the library, the commands, what it does not do, downloads.
- [More detail](docs/OVERVIEW.md): licence and origin, design notes, how it was tested, open questions.
- [Every LOOT feature and its state](docs/COMPATIBILITY.md).

An independent port, not an official LOOT project. Licence: GPL-3.0, the licence of LOOT
([details and origin](docs/OVERVIEW.md#licence-and-origin), [NOTICE.md](NOTICE.md)).
