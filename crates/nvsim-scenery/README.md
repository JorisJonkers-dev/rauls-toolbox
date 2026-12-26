# nvsim-scenery

What only looks: the records of a place that no rule, no script and no save asks for. That is the look of water, grass, trees, rooms and portals, the marks for the far land, impacts, effect shaders and addon nodes.

Role: `domain`. No file, no clock, no process. The design is in [original-places.md](../../docs/design/original-places.md), which says which group of work builds which kind.

**It is empty.** The crate is there so that several kinds can be built side by side without a file that all of them change. `nvsim-game` joins it with the first of them.

**It has no store.** A form is what a record says, and never changes. So nothing here is in the hash of a game or in a save. What a script, a rule or another player can find out is state and belongs elsewhere: where water is to [nvsim-world](../nvsim-world), and light and the weather to the crates `nvsim-light` and `nvsim-weather` that the design plans.

## One kind of thing

A kind is a folder below `src/`, such as `src/plants/`, and the build finds it. Its `mod.rs` has the function

```rust
pub fn register(kinds: &mut nvsim_core::FormKinds)
```

which adds the forms of the kind. Its rows are what [nvengine-places](../../engine/crates/nvengine-places) reads.

`cargo fmt` does not find these folders, because only made code names them: `rustfmt --edition 2024 <file>` does it.
