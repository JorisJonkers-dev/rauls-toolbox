# nvdev-town

Tamarisk Junction: a made-up road stop and two blocks of houses in the desert, in the style of the 1950s and long left to
the weather. Code builds it from kits of pieces on a grid of four feet. No model, picture, name or place of a game is in it.

A kit is a folder below `src/kits/` whose `mod.rs` has `pub fn kit() -> &'static dyn Kit`. The build finds it, and nobody
keeps a list. `src/kit.rs` has the words that a kit is written in, `src/map/` says where everything is, and `src/write/`
holds what was put there.

`cargo run -p nvdev-town -- write` makes the plugin, the archive and the views of the town in `.synth/town/`, which Git does
not see.

`cargo run -p nvdev-town -- fetch` brings the free model of a human that the people are made from (`notices/makehuman/`), once
and only when somebody asks. Without it the people are round stand-ins, and `write` says so.
