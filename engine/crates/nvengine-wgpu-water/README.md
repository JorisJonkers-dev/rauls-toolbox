# nvengine-wgpu-water

Water, drawn by the graphics card. It is a [part](../nvengine-wgpu-seam/README.md#a-part) of the backend that draws: it reads the water of the [`Scene`](../nvengine-render) and nothing else of the engine.

Role: `adapter`. The design is in [original-places.md](../../../docs/design/original-places.md).

| Item | Is |
| --- | --- |
| `WaterPlugins` | The one plugin group of this crate. It comes after the plugins that draw and after `SeamPlugins`. |

## The settings

| Setting | On the page | Values | Default |
| --- | --- | --- | --- |
| `graphics.water-reflections` | Water reflections | `sky-only`, `land-and-buildings`, `everything` (people and creatures too) | `sky-only` |

## How it looks

Each level water is one flat sheet, and everything on it is worked out for each pixel.

**The colour** goes from shallow to deep by how much water one looks through. The picture of the depths says how far below the surface the ground is, and light goes steeper through water than through the air, so the way is that depth divided by the cosine of the bent angle. The fog of the record says from where to where the water gets thicker. At the shore the way is nothing, so the water is clear there and has no edge.

**The waves** are three layers of a picture that lies on the water. Each goes its way with its direction, speed, size and height, by the time of the scene and nothing else, so every player sees the same waves. The size is that of one picture in metres, the speed is in metres for each second, and the height is how far it lifts the surface up and down in metres. That is what a reader of the player's files has to give; how the numbers of a record become these is a `[hypothesis]` of that reader. Water stays flat: the waves turn the light and move nothing.

- A record can name the picture. Its red is read as the height, from low to high: `[hypothesis]`.
- Where it names none, a picture that code makes takes its place: a sum of 72 plain waves, with smaller ones on top that are 3.7 times shorter. Its smaller levels know how steep the waves were that they lost. So water far away has a wider light on it, and does not flicker.

**The sky** in the water is worked out from the colours of the sky: that of the real sky, of a dome, or the one colour behind a place without a sky. How much is mirrored grows from straight above to the side, by the two numbers of the record.

**The mirror image.** For the water that takes most of the picture the whole scene is drawn once more, as an eye sees it that is as far below the surface as the camera is above it. Each pixel of the water looks up in that picture what is in the direction to which its wave turns the light.

- The second camera only stands and turns otherwise. It is no mirrored one, so nothing that draws has to know of it: no side of a triangle changes, and the sky, the light and the shadows are right by themselves. Its picture has left and right changed, and the shader looks a direction up in it and no place on the screen, so for the water it makes no difference.
- Its near side is the surface, so nothing that is below the water is in the image.
- The water itself is not in it, and with `land-and-buildings` nobody with a skin that bones move. A person whose skin is still being loaded can be seen in the water for a moment.
- It is half as high and half as wide as the picture, and shows a little more at the sides, because waves look over them. Past its sides the water shows the sky.
- **It costs nothing when it is of no use**: the second camera rests when no water is seen, when the first camera is in the water, and when only the sky is mirrored. That water is seen is worked out from its corners. Water that a hill hides counts as seen.
- Water of another height shows the sky. Which one has the image changes only when another water takes clearly more of the picture.
- The image is taken from the first camera before anything on the screen is changed, so an effect on the screen, such as a glow, is there once.
- `WaterLook::mirrors_things` is not asked: with this setting every lake mirrors what stands there.

The time for all of it is in the diagnostics of Bevy as `render/water_mirror/elapsed_gpu`.

**The sun and the moon** glitter on the slopes that turn their light to the eye. The narrower the record has that light, the smoother is the water between the waves.

**In the water** everything lies behind the fog that the record has for somebody who is in it, in the colour of deep water, up to the surface and no farther. It comes as soon as one corner of the picture is in the water, over that part of the picture and no other, so there is no frame without water on the way in. The surface from below lets one see out straight above, 49 degrees to each side, and mirrors the water beside that.

The colours of the record are those of a sheet that gives back light, so water is dark at night: `[hypothesis]`.

## Tests

`tests/drawn.rs` draws lakes of plain numbers into memory. The colours at three depths, the sky in still water, and what a picture of waves does to it are worked out by hand. A post in still water has its image where it was worked out by hand, on its head, and what is in the water is not in it. Where there is no graphics driver, it has one test whose name says that everything was left out.

## Open

- Water in the form of a model is not drawn.
