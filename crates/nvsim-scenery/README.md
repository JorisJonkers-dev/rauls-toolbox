# nvsim-scenery

What only looks: the records of a place that no rule, no script and no save asks for. That is the look of water, grass, trees, rooms and portals, the marks for the far land, impacts, effect shaders and addon nodes.

Role: `domain`. No file, no clock, no process. The design is in [original-places.md](../../docs/design/original-places.md), which says which group of work builds which kind.

| Kind | Has |
| --- | --- |
| [`far`](src/far/mod.rs) | Whose far land a worldspace shows (`far_world`): its own, or that of its parent. What the record of a placed thing says of being seen from afar (`FarMarksForm`): from afar, from very far, a stand-in, and three numbers for the distance that no page explains. Those are kept and nothing uses them. |
| [`moving`](src/moving/mod.rs) | What swings in the wind. `what_moves` says of a model whether it moves, how, which parts, where it is fastened and why, from its file and from the files with marks of players and mods (`Marks`). It has no forms. The page is [wind-marks.md](../../docs/features/wind-marks.md). |
| [`addon`](src/addon/mod.rs) | Addon nodes: a model with particles that other models fasten (`AddonForm`), its limit of particles, and which one a model means by a number (`addon`). |
| [`plants`](src/plants/mod.rs) | What the records of grass, of the textures of the land and of trees say of plants (`GrassForm`, `GrassesForm`, `TreeForm`). [`grow`](src/plants/grow.rs) makes the grass of a cell from its land: a function, so the same cell has the same grass on every machine. How the game reads the numbers is a `[hypothesis]`. |
| [`water`](src/water/mod.rs) | How a kind of water looks (`WaterForm`): its colours, how much it hides and mirrors, its fog for above and below, its three layers of waves and their picture. Each number is as the record has it or worked out in one place there. What it means is in [water.md](../../specs/records/water.md). A number that was never set, or is none, has a usual one in its place, so a damaged record gives water and no problem. |
| [`textures`](src/textures/mod.rs) | Which size of a texture a thing needs from how it is seen (`Sight`, `needed_size`), with a band that keeps a need that changes a little from moving the size (`banded_need`); the size each texture in sight should hold under a limit in bytes, as a pure function of the needs (`aim`) — the aim itself has no history, the band keeps the last need of each thing; and the steps that bring what is held nearer to it (`Budget`, `Plan`): which to give up, which to load, and in which order — everything that waits has a place in a line given when the wait begins, the first of each line loads in every step with allowance, whatever its size, and what waits without interruption is planned after at most as many steps as there were others before it in its line when it joined, and one more; the smallest sizes on an allowance of their own, a load counting from its plan and reported back as done or failed (`Budget::loaded`, `Budget::failed`). It has no forms. The rule is a choice of this engine, not a claim about the game. |

The other kinds that the first line names are not built yet. Each has a folder of its own, so that they can be built side by side without a file that all of them change.

**It has no store.** A form is what a record says, and never changes. So nothing here is in the hash of a game or in a save. What a script, a rule or another player can find out is state and belongs elsewhere: where water is to [nvsim-world](../nvsim-world), and light and the weather to the crates `nvsim-light` and `nvsim-weather` that the design plans.

## One kind of thing

A kind is a folder below `src/`, such as `src/plants/`, and the build finds it. Its `mod.rs` has the function

```rust
pub fn register(kinds: &mut nvsim_core::FormKinds)
```

which adds the forms of the kind. Its rows are what [nvengine-places](../../engine/crates/nvengine-places) reads.

`cargo fmt` does not find these folders, because only made code names them: `rustfmt --edition 2024 <file>` does it.
