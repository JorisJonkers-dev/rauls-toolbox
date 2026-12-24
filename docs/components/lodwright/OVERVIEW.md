<!-- Ported-From: lodwright-rs@683044e217d8567779cf0bde7bb0c8a86f0a6468 docs/OVERVIEW.md -->
# lodwright in more detail

The [README](README.md) is the short version. This page has what recent work changed, why lodwright is its own
project, the clean-room rule and where to read next. It came with the code from the repository `lodwright-rs`; here the
code is in `crates/lodwright-*` ([the crates](../lodwright.md)).

lodwright builds the distant land (LOD, level of detail) of Fallout: New Vegas and Tale of Two Wastelands from your
load order and your data folder. It is written in Rust, clean-room, and builds natively for Linux, Windows and macOS.
With mods, the game's own far view no longer matches: new buildings are missing at a distance, changed land shows its
old shape, and Tale of Two Wastelands' worlds get no fitting far view at all.

<p align="center">
  <em>Picture, not carried into this repository: Black Mountain from above, side by side: without a generated far view the dishes are missing (left); with lodwright's they are there (right)</em>
  <br><em>Black Mountain on a 312-mod Tale of Two Wastelands load order: the dishes are back with lodwright's far view (right).</em>
</p>

## Recent work

- **Large far objects stay in view.** High Priority LOD is read from the base object as well as the placed reference
  (#421), so objects such as the I-15 overpasses north of Freeside no longer vanish at mid distance.
- **Far objects as the game's own.** All 295 object blocks of the main world have the game's vertex and triangle
  counts (99.98 percent of vertices in place). Far-object textures keep their own size on several atlases, and a
  block over the 16-bit limits is written as several shapes instead of losing objects.
- **Objects without a far model** can be drawn from a simplified full model, and include rules take chosen objects
  into the far view (0.17.0).
- **Far land lit as the near land is.** The game's own far-land tiles are kept where no mod changed the land, and a
  composed tile is darkened to match the land near the player.
- **Far water.** Lakes and rivers are drawn at a distance, with water walls at block borders so no gaps show.
- **Speed.** On a 133-plugin load order, the older community generator averages about 37 minutes and lodwright takes 64 seconds on 16
  threads; step-by-step figures are in [performance.md](performance.md).

What is still open, with measurements, is in [gap-list.md](gap-list.md).

## Why it was a separate project

lodwright was one of the Components raul is made of, next to [nv-rs](https://github.com/JorisJonkers-dev/nv-rs),
[nvmod-rs](https://github.com/JorisJonkers-dev/nvmod-rs), [loot-rs](https://github.com/JorisJonkers-dev/loot-rs) and
[ttwright-rs](https://github.com/JorisJonkers-dev/ttwright-rs). Each did one job, was tested on its own and
released on its own schedule; raul linked them into one program and shipped one tested set. lodwright in particular is checked
without raul: its output is compared block by block with the game's own far view.

## Clean-room rule

Format facts come from public format documents, the MPL-2.0 xEdit source, public readmes, Microsoft's DDS
documentation, the game's own data formats on a contributor's machine, and black-box output of an existing generator
run on the contributor's own data. Decompiled or leaked code and unlicensed source are never read. Every fact the
code relies on is recorded in
[`notices/lodwright-rs/provenance/`](../../../notices/lodwright-rs/provenance/) (`cargo xtask lint` checks the record). Game data and reference output never go in this
repository; test fixtures are synthetic. The rule of the old
repository is in [clean-room.md](clean-room.md); the rules here are [LEGAL.md](../../../LEGAL.md) and
[docs/research-method.md](../../research-method.md), which are stricter.

## Where to read next

- [gap-list.md](gap-list.md): what full generation needs and what exists.
- [design.md](design.md): the first plan of the pipeline, and the questions about formats that were open then.
- [RELEASE-TEST.md](RELEASE-TEST.md): the checklist a release passed on real data.
- [TESTING.md](TESTING.md): synthetic fixtures, properties and the comparison with other generators.
- [contracts.md](contracts.md): the documents that programs read and write, and what `verify` checks.
- [LICENSING.md](LICENSING.md): which crate carries which licence.
- [docs/ci.md](../../ci.md), [CONTRIBUTING.md](../../../CONTRIBUTING.md), [SECURITY.md](../../../SECURITY.md).
