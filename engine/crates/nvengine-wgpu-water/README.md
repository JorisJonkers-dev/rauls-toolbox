# nvengine-wgpu-water

Water, drawn by the graphics card. It is a [part](../nvengine-wgpu-seam/README.md#a-part) of the backend that draws: it reads the water of the [`Scene`](../nvengine-render) and nothing else of the engine.

Role: `adapter`. The design is in [original-places.md](../../../docs/design/original-places.md).

| Item | Is |
| --- | --- |
| `WaterPlugins` | The one plugin group of this crate. It comes after the plugins that draw, which bring the seam with them. |
| `WavePicture` | The picture of waves that a file holds, as this crate draws with it. A loading screen can wait for it. |

## The settings

| Setting | On the page | Values | Default |
| --- | --- | --- | --- |
| `graphics.water-quality` | Water quality | `low`, `medium`, `high`, `ultra` | `low` |
| `graphics.water-reflections` | Water reflections | `sky-only`, `land-and-buildings`, `everything` (people and creatures too) | `sky-only` |

The quality goes with the step of quality of the whole picture, in both looks. The original look mirrors the sky alone. The other one mirrors land and buildings with the lowest step, and everything with the others.

| Quality | Mirror image, beside the picture | Places in it for each pixel, at most | Steps down to the ground | Bends what lies in the water |
| --- | --- | --- | --- | --- |
| `low` | 3/8 as high and wide | 1 | 4 | no |
| `medium` | 1/2 | 4 | 6 | yes |
| `high` | 3/4 | 8 | 8 | yes |
| `ultra` | the same size | 12 | 12 | yes |

While the scene is drawn smaller than the window (`graphics.render-scale` below 100), no quality bends what lies in the water: Bevy draws what needs a copy of the picture only in the full size.

Times of a Radeon RX 7900 XTX, by the [example](#the-example) at noon, at sunset and in the moonlight, 1600x900. A card that has little to do lowers its clock, so they differ from run to run:

| Quality | Mirror image | Surface |
| --- | --- | --- |
| `low` | 0.20 to 0.23 ms | drawn with other things |
| `medium` | 0.25 to 0.27 ms | 0.17 to 0.19 ms |
| `high` | 0.30 to 0.33 ms | 0.19 to 0.22 ms |
| `ultra` | 0.32 to 0.41 ms | 0.21 to 0.24 ms |

Water needs the depths of the scene before it is drawn. That picture costs 0.02 ms more, with every step.

## How it looks

Each level water is one flat sheet, and everything on it is worked out for each pixel.

**The colour** goes from shallow to deep by how much water one looks through. Light goes steeper through water than through the air. So from each pixel of the surface it is followed down in the direction in which it is seen, in some steps, until the picture of the depths says that the ground is before it. The fog of the record says from where to where the water gets thicker. In some records it begins before the surface; over the first centimetres it counts for little then too. It does so along a curve that ends level, because a line would be seen around the deep water otherwise. At the shore the way is nothing, so the water is clear there and has no edge.

**The far water** can show the mirror image like any other water, but it is never the reason for which one is chosen: a river far below the horizon is mostly hidden by land, and would take the image from the pond before the camera. Far water that is higher than the camera is not drawn, because there is always land before it. As long as no far land is drawn, far water of another height than all near water is left out too: a lake goes on behind the near cells, and a pond in the hills would hang in the air.

**What lies in the water** is taken from where the light comes from, so the ground seems higher than it is and moves with the waves. For that the water is drawn after all things that one cannot see through, with a copy of the picture where [water is seen](#which-water-is-seen). Only a pixel that shows something below the surface is taken, so nobody who stands before a lake is seen in it. Near the sides of the picture the light is bent less, because past them there is nothing to see. With `low` the water lies over what is straight behind it, and no copy is made.

**The waves** are three layers of a picture that lies on the water. Each goes its way with its direction, speed, size and height, by the time of the scene and nothing else, so the same time has the same waves. The size is that of one picture in metres, the speed is in metres for each second, and the height is how far it lifts the surface up and down in metres. That is what a reader of the player's files has to give; how the numbers of a record become these is a `[hypothesis]` of that reader. Water stays flat: the waves turn the light and move nothing.

- A record can name the picture. Its red is read as the height, from low to high: `[hypothesis]`. On the thread that reads the file it is turned into a picture of how steep the water is at each point. One with more than 512 points along a side is made smaller first. A file that is missing or damaged is in the asset report, and the water has the own waves then.
- Where it names none, a picture that code makes takes its place: a sum of 72 plain waves, with smaller ones on top that are 3.7 times shorter.
- Each picture repeats. Near by nobody sees it, but on a lake that is seen from a hill the sun would glitter in straight rows. So far away half of what one sees of a layer is the same picture 2.618 times larger and turned aside, and nothing comes back at the same place. It comes in where a picture is between 100 and 33 pixels long, and the water stays as rough as it was.
- The smaller levels of both know how steep the waves were that they lost. So water far away has a wider light on it, and does not flicker. A pixel also looks into the mirror image in several places, as far apart as these waves would turn the light, which draws the image out towards the eye. The same looks are spread over the pixel by how much the slope changes to the next one. There are as many as the image in the pixel needs, but no more than the quality allows. Where those would leave gaps they look into [a smaller image](#smaller-images), or the edges in the image would fall apart into dots.

**The sky** in the water is worked out from the colours of the sky: that of the real sky, of that of the original, or the one colour behind a place without a sky. The path of the moon is dim under both. How much is mirrored grows from straight above to the side, by the two numbers of the look. `WaterLook::image` says how much of that is the image and how much one colour of the water itself.

**The mirror image.** For the water that takes most of the picture the whole scene is drawn once more, as an eye sees it that is as far below the surface as the camera is above it. Each pixel of the water looks up in that picture what is in the direction to which its wave turns the light.

- The second camera only stands and turns otherwise. It is no mirrored one, so nothing that draws has to know of it: no side of a triangle changes, and the sky, the light and the shadows are right by themselves. Its picture has left and right changed, and the shader looks a direction up in it and no place on the screen, so for the water it makes no difference.
- Its near side is the surface, so nothing that is below the water is in the image.
- The water itself is not in it, and with `land-and-buildings` nobody with a skin that bones move. A person whose skin is still being loaded can be seen in the water for a moment.
- The graphics card finds out what is in the image, and draws equal things together, as it does for the picture. The processor cannot do the first: it does not know what is seen of a place that stands still. So a second camera with `NoIndirectDrawing` draws the whole place, one thing after the other: 10,823 drawings in a frame where the picture has 157.
- It sees as far as the first camera, and has the same light, the same fog and the same lamps. It has no pass that draws the depths before the colours: so few pixels of the image are drawn twice that the pass would take longer than it saves.
- It shows a little more than the picture at the sides, because waves look over them. Past its sides the water shows the sky.
- The shadows in it are those of the picture. The second camera has the mark `SharesShadows` of the seam and draws no maps of them. It comes before the first one, so it finds those that were drawn for the last frame.
- **It costs next to nothing when it is of no use**: the image is not drawn when [no water is seen](#which-water-is-seen), when the first camera is in the water, and when only the sky is mirrored. A few pixels that come and go change nothing, because the image is drawn for a quarter of a second longer. After ten seconds the second camera is switched off. One that is switched on again gets [its things a few at a time](#a-camera-that-wakes).
- Water of another height shows the sky. Which one has the image changes only when another water takes clearly more of the picture.
- The image is taken from the first camera before anything on the screen is changed, so an effect on the screen, such as a glow, is there once.
- `WaterLook::mirrors_things` is not asked: with this setting every lake mirrors what stands there.

### Smaller images

The image is there in four sizes, each half as large as the one before. One look into a smaller one sees four, sixteen or 64 pixels of the whole one, so twelve looks are enough for far water in which much of the place lies in one pixel. The pass that puts the image on its picture makes them, in place of the last pass of Bevy.

No pixel of the image is brighter than ten times white. The flames of a fire lie on each other and add up to hundreds of times white, and even the small part of them that a wave shows would be white then: a fire on the other shore would have a white field in the water before it.

### A camera that wakes

What stands still belongs to every camera, and the graphics card finds out what of it is in the picture. So a camera that wakes gets all things of the place at once, and Bevy looks for the shaders and the group of each in that one frame. In a town of the game that was a frame of 55 to 80 ms for somebody who came from behind a house to the water. So the things are held back and come over a quarter of a second, by the time that the last frame took. The frame in which the camera wakes gets none, because it has enough to do with the camera itself. No other frame gets more than 600, because a frame that took long would otherwise make the next one long too, so in a large town it takes somewhat longer. When all are there the image comes in over a tenth of a second, and until then the water shows the sky. A picture for a check has all of them in its first frame.

### Which water is seen

By its corners a lake can be in the picture and still stand behind a house or a hill. So the graphics card counts. When all things are drawn that one cannot see through, it lays the sheets of the water over them, and each pixel where nothing is before the water counts for the water of that height. The numbers come back two or three frames later, and with no pixel the mirror image is not drawn. An answer that is so old holds for somebody who stands still, and is of no use for somebody who turns. So water that was not in the picture when it was asked for counts as seen, and so does all water in the picture while the camera has turned by more than a degree since then: whoever turns to a lake has its image in the first frame. Whoever steps out from behind a wall has it two or three frames later. The first pixels of the water mirror the sky then, and the image comes in over a tenth of a second.

Each cell of a game has its own sheet, so a town at a river has more than a hundred. The card [gets them ready in one go](../nvengine-render-wgpu/README.md), and those of one look that follow each other in the order are one draw call.

Where the water bends what lies in it, the same pixels are copied for it. The rest of the picture is not. The time for that is in `render/water_seen/elapsed_gpu`: 0.02 to 0.17 ms at 1920x1080, by how much of the picture is water.

### Times

The time for all of it is in the diagnostics of Bevy as `render/water_mirror/elapsed_gpu`, and beside the setting on the page. That of the surface is `render/main_transmissive_pass_3d/elapsed_gpu`. With `low` the surface is drawn together with everything else that one can see through, so it has no time of its own.

**The sun and the moon** glitter on the slopes that turn their light to the eye. The narrower the record has that light, the smoother is the water between the waves. A wave with the sun in it is at most 2.5 times as bright as white: with all of the light those beside it would be white too, and by day the water under a high sun would be one white field. Water in the shadow of a house or a hill does not glitter. The path of the moon stays darker than the moon: a night has more light than the disc that is drawn would give, so that one can see something, and the path has only a small part of it. Shadows end 150 metres away. For what is farther the shader looks into the mirror image: where a hill is seen in the direction of the sun, its path on the water ends. For that the sky leaves the alpha of the image at 0, and every thing makes it 1. In the light of a weather of the game the sun counts here with its number alone, and not with what it adds to the light around.

**In the water** everything lies behind the fog that the record has for somebody who is in it, in the colour of deep water, up to the surface and no farther. It comes as soon as one corner of the picture is in the water, over that part of the picture and no other, so there is no frame without water on the way in. The surface from below lets one see out straight above, 49 degrees to each side, and mirrors the water beside that.

The colours of the record are those of a sheet that gives back light, so water is dark at night: `[hypothesis]`.

## Tests

`tests/drawn.rs` draws lakes of plain numbers into memory. The colours at three depths, the sky in still water, and what a picture of waves does to it are worked out by hand. A post in still water has its image where it was worked out by hand, on its head, and what is in the water is not in it. The edge of a colour on the ground is seen where the law of refraction says. A picture of waves from a file is seen from high above, and the water does not look the same one picture farther. The village at the lake is drawn by the whole engine too: without its water the picture is the same as without this crate, but for up to 20 pixels where a wall meets the ground and some drivers draw now one and now the other. The same lake is drawn with four samples for each pixel, and in a quarter of the picture as with a render scale of 50 percent. Where there is no graphics driver, it has one test whose name says that everything was left out.

## The example

It draws the made-up village at a lake into files. The lake is a hollow that code makes in the made-up hills, and no file of a game is needed. In `engine/`, with a folder for the pictures:

```sh
mise exec -- cargo run -p nvengine-wgpu-water --example lake -- <folder>
```

That writes noon, sunset and moonlight. After the folder, words choose the time, the place and the settings, and `bench=6` tells what each step costs on your graphics card. An unknown word shows them all.

## Open

- Water in the form of a model is not drawn.
