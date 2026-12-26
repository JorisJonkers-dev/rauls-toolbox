# nvengine-places

What a place consists of beside things, people and the ground, on its way into the picture: light, water, plants, the far land, marks and emitters. It draws nothing and knows no renderer.

Role: `adapter`. The design is in [original-places.md](../../../docs/design/original-places.md), which says which group of work builds which kind.

**It is empty.** The crate is there so that several kinds can be built side by side without a file that all of them change. `nvengine-app` lists `PlacesPlugins` with the first of them.

## One kind of thing

A kind is a folder below `src/`, such as `src/water/`, and the build finds it. Its `mod.rs` has the function

```rust
pub fn register(app: &mut App)
```

which adds the systems of the kind. They run after the stage `Mirror` and before `Present`, as those of [nvengine-sky](../nvengine-sky) do. They read rows of the simulation, and write their own field of [`Place`](../nvengine-render#the-place) and no other one. What is too far away they leave out.

The rows are those of [nvsim-scenery](../../../crates/nvsim-scenery) and [nvsim-world](../../../crates/nvsim-world), and of the crates `nvsim-light` and `nvsim-weather` that the design plans. A rule of the game belongs there and not here.

`cargo fmt` does not find these folders, because only made code names them: `rustfmt --edition 2024 <file>` does it.
