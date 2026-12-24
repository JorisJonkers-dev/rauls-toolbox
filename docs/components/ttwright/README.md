<!-- Ported-From: ttwright-rs@4316ba5e5df69375bc9e3ea06934f7064f448820 README.md -->
# ttwright-rs

> This page came with the code from the repository `ttwright-rs`, and its pictures are of that
> repository. "raul" on it is the old Toolbox. Here the code is in `crates/ttwright-*` ([the crates](../ttwright.md)), nothing is published yet, and the
> command that installs TTW into an Instance is `raul-legacy ttw`.

**ttwright installs [Tale of Two Wastelands](https://taleoftwowastelands.com/)**, the mod that brings Fallout 3's
world into Fallout: New Vegas. It builds it from your own copies of both
games, on Linux, Windows and macOS, and leaves both games untouched.

<p align="center">
  <em>Picture, not carried into this repository: ttwright-rs builds Tale of Two Wastelands from your own Fallout 3 and New Vegas and the TTW package, and raul adds it as one Mod</em>
</p>

## What you see

ttwright is the **Tale of Two Wastelands** page of [raul](https://github.com/JorisJonkers-dev/rauls-trusty-toolbox), the app that sets up New Vegas with your
mods. Pick your games and the TTW download, check the space it needs, and install.

<p align="center">
  <em>Picture, not carried into this repository: raul's TTW page, step 1 of 4: the Fallout 3 folder, New Vegas and the TTW package are set</em>
  <em>Picture, not carried into this repository: raul's TTW page while it installs, at 25 percent</em>
</p>

## What it does for you

- 🐧 **Any system**: runs natively on Linux, Windows and macOS.
- ⏸️ **Stop and continue**: cancel an install and pick it up later where it stopped.
- 🛡️ **Safe**: it writes only into its own output folder, and checks the package before it writes anything.
- 🧩 **One Mod**: raul adds the result to your mod list as one Mod.

You need your own Fallout 3 and Fallout: New Vegas, and the TTW package from
[mod.pub](https://mod.pub/ttw/133/files) (TTW 3.3 and 3.4 are supported).

## How it fits together

<p align="center">
  <em>Picture, not carried into this repository: raul and its five parts: nv-rs the game engine, nvmod-rs mods, loot-rs load order, lodwright-rs distant view, ttwright-rs Tale of Two Wastelands (this project)</em>
</p>

ttwright is one part of raul. As its own project it is tested on its own, and it keeps the history of the installer it
was rewritten from, [SulfurNitride/TTW_Linux_Installer](https://github.com/SulfurNitride/TTW_Linux_Installer).

## Get it

The [old Toolbox](https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/releases/latest) has ttwright built in. This
repository has no release yet. ttwright also works on its own from the command line ([USAGE.md](USAGE.md)).

## Use as a crate

The crates are members of this workspace and are not on crates.io. `ttwright-api` is the installer library
(`ttwright_api::api::install`). `ttwright-contract` holds the result and event documents, the error codes and their JSON
Schemas. `cargo build --release -p ttwright-cli` builds the program, `target/release/ttwright`.

## Learn more

- [Using ttwright](USAGE.md): raul's TTW page, supported versions, getting the package, the commands, downloads.
- [More detail](OVERVIEW.md): where it comes from, why it is its own project, building it.

No game files and no TTW package are in this repository or its releases. Licence: GPL-3.0-only ([LICENSE](../../../crates/ttwright-core/LICENSE)).
Report problems here, not upstream ([ORIGIN.md](../../../crates/ttwright-core/ORIGIN.md)).
