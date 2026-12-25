# nvengine-actors

People in the picture: how a person moves between two ticks.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md).

| Item | Is |
| --- | --- |
| `ActorPlugins` | The one plugin group of this crate |
| `Person`, `PlayedBy`, `LooksUp` | A person of the simulation: the reference that is their body, who plays them, and how far up they look. The `Transform` beside them is where the feet are in this frame and how the body is turned. |
| `PersonMirror` | Shows the rows of [nvsim-actors](../../../crates/nvsim-actors) |
| `Figure`, `FigureShapes`, `Shape` | A plain figure for everybody who has no skin: the shapes of its two parts as points and triangles, and where they are in this frame |
| `Me` | Resource: the number of the player whose picture this is |

An app adds one line to `EnginePlugins`: `.add_group(ActorPlugins)`.

## Where people are

Every person has an entity that this crate makes from their row alone. It stands and looks between the last two rows, the shorter way around.

- **Somebody who was put elsewhere is there at once.** A place that is more than two metres further than the body can have run in the longest tick was not walked to: that was a door, a script or a load. Nobody is seen between the two places.
- **A person whose reference is in no cell that is shown** has an entity all the same, and is where the row says. This crate does not look for the reference, so it does not matter which of the two comes first. Whoever draws leaves out what is not near.
- **The body of a person is a reference and has a row there too.** `nvengine-world` makes an entity for that row. `MirrorIndices` gives that one, and never the one of the person: `PersonMirror` is a second mirror for the same forms (`IN_INDEX` is false).
- **One reference cannot have two rows here.** The store in the simulation has one row for each form.
- **Somebody who leaves in the tick in which they came**, or in a later tick of the same frame, never gets an entity.
- **Somebody who comes back** is a new entity and is there at once. Nothing glides from where they stood before.

The player who has the number in `Me` has no `Figure`, because nobody sees their own body yet.
