<!-- Ported-From: lodwright-rs@683044e217d8567779cf0bde7bb0c8a86f0a6468 README.md -->
# lodwright-rs

> This page came with the code from the repository `lodwright-rs`, and its pictures are of that repository.
> "raul" on it is the old Toolbox. Here the code is in `crates/lodwright-*` ([the crates](../lodwright.md)), nothing is published yet, and
> the command that generates LOD for a Profile is `raul-legacy lod`.

**lodwright builds the distant view of Fallout: New Vegas for your own mods**: the land, water, buildings and trees
you see far away. Without it, mods change the world up close while the horizon still shows the old, unmodded one.

<p align="center">
  <em>Picture, not carried into this repository: lodwright-rs reads your load order and builds a far view (land, water, buildings and trees) that matches it</em>
</p>

## Before and after

<p align="center">
  <em>Picture, not carried into this repository: The Strip from above, side by side: without a generated far view casinos and buildings are missing (left); with lodwright's they are there (right)</em>
  <br><em>The Strip on a Tale of Two Wastelands setup with 312 mods: the game's far view (left) and lodwright's (right). The casinos are back.</em>
</p>

<p align="center">
  <em>Picture, not carried into this repository: Side by side: on the left the I-15 overpasses north of Freeside vanish at mid distance; on the right they stay in view</em>
  <br><em>Large far objects stay in view: the I-15 overpasses north of Freeside no longer vanish at mid distance.</em>
</p>

<p align="center">
  <em>Picture, not carried into this repository: Hoover Dam and Lake Mead from above on the plain game: the game's own far view and lodwright's look the same</em>
  <br><em>On the unmodded game it matches the original: Hoover Dam, the game's far view (left) and lodwright's (right).</em>
</p>

## Fast

<p align="center">
  <em>Picture, not carried into this repository: Building the far view for a load order of 133 plugins: the older tool, xLODGen, takes about 37 minutes; lodwright-rs 64 seconds</em>
</p>

- 🖥️ Runs on Linux, Windows and macOS; the older tools run on Windows only.
- 🌊 Draws land, lakes and rivers, buildings and trees far away.
- 🔁 Run it again after you change your mods; far land that did not change is kept.

## What it covers

Every promise lodwright makes is listed in the catalogue `catalogue/lodwright/`, with its state. The tests name the
promises they prove.

## How it fits together

<p align="center">
  <em>Picture, not carried into this repository: raul and its five parts: nv-rs the game engine, nvmod-rs mods, loot-rs load order, lodwright-rs distant view (this project), ttwright-rs Tale of Two Wastelands</em>
</p>

lodwright is one part of [raul](https://github.com/JorisJonkers-dev/rauls-trusty-toolbox). As its own project it is
tested on its own: its output is compared, piece by piece, with the game's own far view.

## Get it

The [old Toolbox](https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/releases/latest) has lodwright built in: open
its LOD page (the far view) and press Generate. This repository has no release yet. lodwright also runs on its own from the command line
([USAGE.md](USAGE.md)).

## Use as a crate

The crates are members of this workspace and are not on crates.io. `lodwright-api` is the entry point: LOD generation
called in process, with progress, cancel and copyable errors. `lodwright-contract` holds the request, plan, result and
event documents and their schemas. `lodwright-core` and `lodwright-gen` are what the API is built from, on top of the
readers and writers in the data family (`nvdata-bsa`, `nvdata-vfs`, `nvdata-esm`, `nvdata-nif`, `nvdata-dds`).
`cargo build --release -p lodwright-cli` builds the program, `target/release/lodwright`.

## Learn more

- [Using lodwright](USAGE.md): raul's LOD page, the commands, downloads and checking them.
- [More detail](OVERVIEW.md): recent work, the clean-room rule, and where to read next.
- [What is still open](gap-list.md) and [speed measurements](performance.md).

Licence: GPL-3.0-only, with two files translated from xEdit kept under MPL-2.0 ([LICENSING.md](LICENSING.md)).
