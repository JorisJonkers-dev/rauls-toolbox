<!-- Ported-From: nvmod-rs@141f52e5ab966e10cbb69be7448505de7f4777b0 docs/OVERVIEW.md -->
# nvmod in more detail

The [README](README.md) is the short version. This page has why nvmod is its own project, what it covers,
how to work on it, and the legal notice. It came with the code from the repository `nvmod-rs`; here the code is in
`crates/nvmod-*` ([the crates](../nvmod.md)).

nvmod is written in Rust. It keeps an Instance: the game's mods, profiles and downloads in a Mod Organizer 2 style
layout, outside the game folder.

## Why it was a separate project

nvmod was one of the Components raul is made of, next to [nv-rs](https://github.com/JorisJonkers-dev/nv-rs),
[loot-rs](https://github.com/JorisJonkers-dev/loot-rs), [lodwright-rs](https://github.com/JorisJonkers-dev/lodwright-rs)
and [ttwright-rs](https://github.com/JorisJonkers-dev/ttwright-rs). Each did one job, was tested on its own and
released on its own schedule; raul linked them into one program and shipped one tested set. nvmod keeps mod management
only: raul decides the order of the steps of a setup, runs Tale of Two Wastelands, LOD and the game, and owns the
window (Toolbox [ADR-0019](https://github.com/JorisJonkers-dev/rauls-trusty-toolbox/blob/main/docs/adr/0019-raul-orchestrates-nvmod-manages-mods.md)).

## What it covers

- the Instance, Profile and Mod model and its schema;
- mod install, FOMOD, the mod life cycle, `meta.ini`, separators and categories;
- the Staging tree, file and archive conflicts, and Overwrite;
- Plugins and the Load order, including the minimal-change sort;
- backups, saves, MO2 import, the downloads library and mod update rows;
- the executables registry, as data;
- the content Doctor: the NVSE plugin catalogue, readiness per category from a given `capabilities.json`, and the
  opcode usage scan ([doctor-readiness.md](doctor-readiness.md), [nvse-usage.md](nvse-usage.md)).

## Development

`cargo xtask check nvmod` runs the format check, clippy, the tests and the rules for these crates; [AGENTS.md](../../../AGENTS.md)
lists the other commands. Test files are built in code by `nvmod-testkit`; no game or mod file is ever committed. The
decisions of the old repository are in [decisions/](decisions/README.md); new ones are
[decision records](../../adr/) of this repository.

## Legal notice

nvmod contains no game files, no mod files and no code of a game: you need your own legally obtained copy of Fallout:
New Vegas, and the mods you use stay under their own licences. The licence covers only the original work in this
repository. Fallout and Fallout: New Vegas are trademarks of their respective owners; this project is not affiliated
with or endorsed by them.

## Licence

GPL-3.0-only (see [`LICENSE`](../../../LICENSE)). The reason is in
[the old decisions](decisions/DECISIONS-before-monorepo.md).
