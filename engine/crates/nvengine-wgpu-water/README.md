# nvengine-wgpu-water

Water, drawn by the graphics card. It is a [part](../nvengine-wgpu-seam/README.md#a-part) of the backend that draws: it reads the water of the [`Scene`](../nvengine-render) and nothing else of the engine.

Role: `adapter`. The design is in [original-places.md](../../../docs/design/original-places.md).

| Item | Is |
| --- | --- |
| `WaterPlugins` | The one plugin group of this crate. It comes after the plugins that draw and after `SeamPlugins`. |

## How it looks

Each level water is one flat sheet, and everything on it is worked out for each pixel.

**The colour** goes from shallow to deep by how much water one looks through. The picture of the depths says how far below the surface the ground is, and light goes steeper through water than through the air, so the way is that depth divided by the cosine of the bent angle. The fog of the record says from where to where the water gets thicker. At the shore the way is nothing, so the water is clear there and has no edge.

**The waves** are three layers of a picture that lies on the water. Each goes its way with its direction, speed, size and height, by the time of the scene and nothing else, so every player sees the same waves. The size is that of one picture in metres, the speed is in metres for each second, and the height is how far it lifts the surface up and down in metres. That is what a reader of the player's files has to give; how the numbers of a record become these is a `[hypothesis]` of that reader. Water stays flat: the waves turn the light and move nothing.

- A record can name the picture. Its red is read as the height, from low to high: `[hypothesis]`.
- Where it names none, a picture that code makes takes its place: a sum of 72 plain waves, with smaller ones on top that are 3.7 times shorter. Its smaller levels know how steep the waves were that they lost. So water far away has a wider light on it, and does not flicker.

**The sky** in the water is worked out from the colours of the sky: that of the real sky, of a dome, or the one colour behind a place without a sky. How much is mirrored grows from straight above to the side, by the two numbers of the record.

**The sun and the moon** glitter on the slopes that turn their light to the eye. The narrower the record has that light, the smoother is the water between the waves.

The colours of the record are those of a sheet that gives back light, so water is dark at night: `[hypothesis]`.

## Tests

`tests/drawn.rs` draws lakes of plain numbers into memory. The colours at three depths, the sky in still water, and what a picture of waves does to it are worked out by hand. Where there is no graphics driver, it has one test whose name says that everything was left out.

## Open

- Water in the form of a model is not drawn.
