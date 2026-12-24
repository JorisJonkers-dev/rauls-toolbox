<!-- Ported-From: nvmod-rs@141f52e5ab966e10cbb69be7448505de7f4777b0 README.md -->
# nvmod-rs

> This page came with the code from the repository `nvmod-rs`, and its pictures are of that repository. "raul" on it
> is the old Toolbox. Here the code is in `crates/nvmod-*` ([the crates](../nvmod.md)), nothing is published yet, and the commands for mods
> are in the program `nvmod` and in `raul-legacy`.

**nvmod installs and manages mods for Fallout: New Vegas and Tale of Two Wastelands**, on Linux, Windows and macOS.
Your game folder stays as it is: mods live in a folder of their own, and the game sees them when you play.

<p align="center">
  <em>Picture, not carried into this repository: A downloaded mod goes into nvmod-rs's own folder and the game sees it when you play; the game folder stays untouched</em>
</p>

## What you see

nvmod is the **Mods** page of [raul](https://github.com/JorisJonkers-dev/rauls-trusty-toolbox), the app that sets up New Vegas with your
mods: your mods in a list,
and a mod's installer asks its questions in the window.

<p align="center">
  <em>Picture, not carried into this repository: raul's Mods page: the mods with their priority and the selected mod's actions</em>
  <em>Picture, not carried into this repository: Installing a mod with an installer: its questions in raul's window</em>
</p>

## What it does for you

- 📦 **Installs mods** from their .zip, .7z or .rar files, installers included.
- 🔀 **Turn mods on and off**, change which one wins, remove them, and undo a change. What you remove is kept two weeks for that, then deleted.
- ⚠️ **Finds problems**: two mods that change the same file, or a plugin that misses another one it needs.
- 💾 **Backs up** your profiles and saves, and brings a profile over from Mod Organizer 2.

Every promise nvmod makes is on a list, the catalogue `catalogue/nvmod/`, with its state. The tests name the promises they
prove ([how it works](TESTING.md)).

## How it fits together

<p align="center">
  <em>Picture, not carried into this repository: raul and its five parts: nv-rs the game engine, nvmod-rs mods (this project), loot-rs load order, lodwright-rs distant view, ttwright-rs Tale of Two Wastelands</em>
</p>

nvmod, written in Rust, is one part of raul and only manages mods; raul runs the other steps. As its own project it is tested on its own.

## Get it

The [old Toolbox](https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/releases/latest) has nvmod built in. This
repository has no release yet. nvmod also works on its own from the command line ([USAGE.md](USAGE.md)).

## Learn more

- [Using nvmod](USAGE.md): raul's Mods and Load order pages, the commands and the downloads.
- [More detail](OVERVIEW.md): what it covers, working on it, the legal notice.

nvmod contains no game or mod files: you need your own copy of the game. Licence: GPL-3.0-only ([LICENSE](../../../LICENSE)).
