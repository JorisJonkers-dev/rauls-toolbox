# nvengine-wgpu-water

Water, drawn by the graphics card. It is a [part](../nvengine-wgpu-seam/README.md#a-part) of the backend that draws: it reads the water of the [`Scene`](../nvengine-render) and nothing else of the engine.

Role: `adapter`. The design is in [original-places.md](../../../docs/design/original-places.md).

| Item | Is |
| --- | --- |
| `WaterPlugins` | The one plugin group of this crate. It comes after the plugins that draw and after `SeamPlugins`. |

## How it looks

Each level water is one flat sheet, and everything on it is worked out for each pixel.

**The colour** goes from shallow to deep by how much water one looks through. The picture of the depths says how far below the surface the ground is, and light goes steeper through water than through the air, so the way is that depth divided by the cosine of the bent angle. The fog of the record says from where to where the water gets thicker. At the shore the way is nothing, so the water is clear there and has no edge.

The colours of the record are those of a sheet that gives back light, so water is dark at night: `[hypothesis]`.

## Tests

`tests/drawn.rs` draws lakes of plain numbers into memory. The colours at three depths are worked out by hand. Where there is no graphics driver, it has one test whose name says that everything was left out.

## Open

- Water in the form of a model is not drawn.
