# nvengine-world

What the plugins place in the world, as entities. Today that is one kind of thing, a placed reference: an object at a place.

Role: `adapter`. The design is in [engine-extension.md](../../../docs/design/engine-extension.md#the-engine-mirror-d15). [nvsim-world](../../../crates/nvsim-world) owns the reference, and [nvengine-mirror](../nvengine-mirror) says how an entity follows it.

| Item | Is |
| --- | --- |
| `WorldPlugins` | The one plugin group of this crate |
| `PlacedReference` | Component: which reference an entity shows, and its base object |
| `ReferenceMirror` | The mirror. It writes `PlacedReference` and Bevy's `Transform`. |
| `axes` | `to_bevy`, `direction_to_bevy` and `to_plugin`: from the axes and the unit of a plugin file to those of Bevy, and back |

The `Transform` stands between the last two places of the reference, as far as the frame is between the last two ticks. In Bevy X points to the right, Y up and Z towards the viewer. One unit is one metre here.

## Open

- **Which way X and Y point is a `[hypothesis]`**: claim C5 of [placed-reference.md](../../../specs/records/placed-reference.md) has X grow to the east and Y to the north. The request [placed-axes-from-map-bounds](../../../specs/observations/placed-axes-from-map-bounds.md) settles it. When it says something else, one table in `src/axes.rs` changes.
- **A reference does not turn.** Its rotation is not read yet, because the order in which its angles apply is an open question on the same page.
- **An entity has a place and no mesh.** What is seen of it is in the scene of [nvengine-render](../nvengine-render), which a backend draws.
