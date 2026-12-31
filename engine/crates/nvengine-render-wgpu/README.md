# nvengine-render-wgpu

The backend that draws. It takes the scene of each frame from [nvengine-render](../nvengine-render) and draws it with Bevy's renderer on wgpu. No other crate of the engine needs that renderer, and none sees it.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md#rendering).

| Item | Is |
| --- | --- |
| `WgpuPlugins` | The one plugin group of this crate, with the parts of Bevy that draw. It switches the backend on. |
| `Target` | Where the pictures go: to a window, or to memory |
| `WgpuBackend` | The `RenderBackend`. It writes down what a frame changes. |
| `Picture` | A picture in memory, to count its pixels. `Picture::of` draws one frame and waits for it. `Picture::at_once` draws exactly one and does not wait for shaders, as a window does. `Picture::copy_of` copies any other picture that a camera drew, such as one for a menu. |
| `NATURAL_SHADING` | The setting `graphics.natural-shading`, which is off, and on in the style Enhanced: see [outside](#the-light) |
| `RAIN_AND_SNOW`, `WET_SURFACES` | The settings `graphics.rain-and-snow` and `graphics.wet-surfaces`, which are off, and on in the style Enhanced: see [the sky](#the-sky) |
| `Shots`, `Shot` | A picture of up to 640 pixels across of what the camera sees, for a save. The graphics card makes it smaller and copies it while the frames go on, and `Shots::take` has it some frames later. `TakesShot` is when that happens: what is drawn on top of the world, such as a menu, comes after it. |
| `SOFT_UNDER_CLOUDS` | The setting `graphics.soft-light-under-clouds`, which is off, and on in the style Enhanced: see [outside](#the-light) |
| `LAMP_SHADOWS` | The setting `graphics.lamp-shadows`, which is off, and on in the style Enhanced: whether the light of lamps ends on walls. The maps of what is around a lamp are in `LampState::walls`, and [the seam](../nvengine-wgpu-seam#where-the-light-of-a-lamp-ends) draws with them |
| `adapter` | The name of what there is to draw with, or nothing. Bevy stops the program when there is nothing, so a program asks here first. |

[A first picture](../../../docs/features/engine-first-picture.md) says how to see it.

## A frame

Bevy draws entities. The systems of this crate run after the stage `Present` and bring entities of their own up to date with what the backend was given:

1. **What changed** is made, moved or removed. Nothing else is touched, so Bevy sends nothing else to the graphics card.
2. **A thing whose model is on its way** gets its parts when the model is there. Things with one model share its meshes and materials. New things, the materials of a model, their parts and the ground of new cells come in as many frames as they need: each frame takes a `Portion` of them, and `StillToCome` counts the rest. A thing gets all of its parts in one frame, so nobody sees half of it. What moves or goes does so at once.
3. **What moves or turns** stands between its last two places and turns, as far as `SceneFrame::fraction` says. A thing is as many times as large as its model as the scene says. Things of any size share the meshes of one model.
4. **People** stand where the frame says, each bone too.
5. **The camera** goes where the frame is seen from.
6. **The light** is that of the frame: the one from one side, that from all sides, the lamps and the fog. Then the [parts](../nvengine-wgpu-seam#a-part) run, and find all of it.

When another backend takes its place, everything that it drew goes.

**What stands still costs nothing.** Bevy looks in each frame through everything that has a `Transform` or a parent to find what moved, and through everything that may be drawn to find what is in the picture. A town has tens of thousands of parts, and nearly none ever moves. So a part has its place in the world and no `Transform`, and it belongs to its thing by `PartOf` and not as a child. Who moves a thing writes the place of its parts. Where the graphics card can find out what is in the picture, which Bevy says, the solid parts are left to it. In a test with 6,300 things Bevy looks at 41 places in a frame.

### What is mixed

Glass, smoke, dust and beams of light are drawn from the farthest to the nearest, because one that is seen through another has to be there first. A place outside has some hundred of them, of about twenty kinds by turns, and two things share a draw call only when they follow each other and are of one kind.

- **Things of one kind go together** (`src/grouped.rs`). The order matters only between things that cover each other in the picture. So a thing moves forward to the last one of its kind, unless it may cover one of those that it passes. The picture stays the same to the last bit. That takes the processor less than 0.2 ms for 600 things.
- **Each thing is a draw of its own** (`src/joined.rs`). Of things with one mesh that follow each other Bevy makes copies in one draw. The card itself finds out which of them are seen, many at once, and whichever is done first gets the first place. Of two bushes of one kind, one before the other, now the near one was drawn first and now the far one, and some of their pixels changed from frame to frame. Now a call has a draw for each thing, and the card goes through them in their order.
- **One side or two makes no kind of its own** (`src/surface/mixing.rs`). Leaves have two sides, and what they hang on has one. Which sides are drawn is a setting of the pipeline, and a draw call ends where the pipeline changes, so in a wide land most of the calls were these two by turns. Now the card draws both sides of everything that is mixed, and the shader first of all leaves out the back of a part that has none. Whatever is not mixed keeps the setting: its depth is written, and where a shader can leave something out the card writes it later.
- **Sheets of water of one look are one call** (`src/joined.rs`), as far as they follow each other in the order. Each cell of a game has its own sheet, and a flooded street has more than two hundred. Bevy never draws together what bends the light, because it can draw that list in several steps, and the engine draws it in one.
- **The card gets them ready in one go** (`src/joined.rs`). It works out how many of each thing are seen, and Bevy starts that work once for every draw call of a list. The card finishes each part before it begins the next one, so in a place outside that took it longer than all drawing. Now a list is one part. That holds for what bends the light too: a town at a river has a sheet of water in each of its cells.
- **It gets them ready with what it had before** (`src/kept.rs`). For that work the card needs two or three bindings for every kind of things in every list, some two hundred at a place outside. Bevy makes all of them anew in every frame, although they only say in which buffers something lies and how much of it there is. Now it makes only those that are others than before: none for a list in which nothing came or went. Bevy has most of the buffers twice and changes between the two with every frame, so the bindings of two frames are kept. `Work::bindings` counts what was made. A test fails when a new version of Bevy binds something else.

`Work` counts the draw calls, those for water too, and `Work::parts` those parts.

### Beside the game or after it

`src/flow.rs` has two ways to go from one frame to the next:

- **Beside each other**: a thread draws the last frame while the next one is played, and the graphics card draws the one before. So a frame takes as long as the slowest of the three. A window always draws so.
- **One after the other**: a picture is of the frame that was just played, and nothing goes on when `App::update` returns. So an app that draws into memory begins, and a `Picture` always goes back to it, because a check needs a picture that is the same in every run.

A window waits for the screen as long as the setting `window.v-sync` is on, which it is at first. When it is off nothing limits the pictures, and the screen shows the newest whenever it is ready for one, so none is cut in two. Only where a card cannot do that a picture can be.

A program that draws into memory and wants to know how fast a window would be calls `draw_beside_the_game`, then `App::update` as often as it likes, and at the end `draw_after_the_game`. Between the two nobody can look at the render world, because the other thread has it. The card may have two frames before it, as with a window of Bevy, and then the drawing waits. Without that the frames would pile up before the card, and the time of one would say nothing.

**One thread does the drawing**, one step after the other. A frame has some hundred steps, and most take a few microseconds, so handing them to other threads takes longer than they do. Only copying from the game stays with many threads, because the game waits for it. On the systems of Apple nothing of this holds: there the main thread has to open a window, and Bevy can hand a step to it only when it has many threads.

### Room for the commands

Each step that draws writes into an encoder of its own, and wgpu gives it one that the card is done with. For each pass an encoder needs two command buffers. It keeps them, and makes those that it does not have yet when the step is finished, which takes about 0.1 ms for each. The glow of Bevy has 16 passes and most other steps 7 at most. Each frame with something new gave the glow another encoder, which had too few, and so the first 5 to 20 of them took 2 to 4 ms longer.

So the first 20 frames of the program make room for 19 passes in 8 encoders each (`src/room.rs`). They hold them for 12 frames, so that each frame gets others, and nobody gives them to the card. That is done once: an encoder keeps its room, and the glow has as many passes in every size of the window. The resource `RoomForCommands` says how many frames made it. The log of the engine says when it is there, and so does the report of the frame lab.

### Textures share pages

A town has some two thousand textures. All materials share one list of them, so that things with different textures are still one draw call, and wgpu looks at every entry of that list again in each pass. So textures of the same size, format and number of levels are the layers of one texture here, a **page**, and the list has the pages (`src/pages.rs`).

- **A page never grows.** The first one of a kind has a single layer and each new one twice as many as the largest, up to 64 layers or 4 MiB. What lies on a page stays there, so nothing is copied while somebody plays. A mod with six hundred sizes gets six hundred pages of one layer, which take no more than its textures. When the list is full, Bevy begins a second one: some more draw calls, and no new pipeline.
- **Every texture has all of its own levels**, each on its own layer. So it never takes a colour from another one, neither at its edges nor far away.
- **How a texture is read is shared too**, by the ones that are read in exactly the same way ([`Samplers`](../nvengine-wgpu-seam)).
- **Who draws something else need not know.** Menus, particles, plants and water find a picture for each texture as before. It shows the one layer.
- **A texture comes beside the picture.** A thread makes the page and lays the bytes ready, and the frame hands them over, no more than Bevy's `RenderAssetBytesPerFrame` in each. A thing is not drawn until its textures are there. `Work::textures_to_come` counts those that are not. Without such a limit, as in an app that draws into memory, a texture is there in the frame in which it came. So is one that is seen already and changes, such as a film.
- **What is on no page**: something that a camera draws on, a cube, and whatever has no pixels. A material takes it as a page with one layer.

A material with textures says which ones it has with `OnPages`, and `bind_on_pages!` does the rest.

### The memory that both see

What the processor writes for the graphics card lies in memory that both see. Without resizable BAR that is a window of 256 MiB for all programs together, and when it is full the driver moves memory at every hand-over of a frame. The same program then drew 50 frames in a second instead of 317. wgpu takes this memory in blocks and keeps the last one. Its first block has 64 MiB and the next one 128, and what the last frames handed over took 1.4 of them. So `src/blocks.rs` begins with a block of 16 MiB. wgpu has one number for both kinds of blocks, so those for what only the card sees begin with 32 MiB. Each new one is twice as large, so there are no more than a few of them, and handing over a frame takes as long as before. When much is loaded at once more blocks are made, and one of them stays.

## People

`src/figures.rs` draws the `Figures` of the scene. Somebody is a plain figure or has a skin, and is always one of the two.

- **The pose is that of the frame.** The bones are written before Bevy works out what is drawn, straight to where they are in the world. No bone waits for the one above it, and nothing of the frame before is mixed in. A test bends an arm between two frames and finds it where the pose of the second one has it.
- **The skin takes over without a gap.** First the skeleton, all models and their textures have to be there. Then the first skin of its kind is drawn together with the plain figure until one picture had it with every shader there, because Bevy leaves out what still waits for a shader. So for some frames both are seen, and for longer while a shader of anything else is missing, because only all of them together can be asked about. Meanwhile no part of that skin is left out for being out of sight, because what is left out asks for no shader. So it is ready before the camera turns to it. Whoever comes later with the same kind of skin changes from one frame to the next. A kind is what a shader depends on: what each corner has, whether there is a texture, and how its alpha counts. A test looks at every frame of the change.
- **When many people come at once**, a frame dresses at least one of them, and as many as its [portion](../nvengine-world) of what is new allows. The others are the plain figure until then.
- **Other clothes** take the place of the old ones when they are there. Until then the person goes on in the old ones. With another skeleton they are the plain figure until then, because the pose is for the new bones.
- **What is wrong with a file stops nothing.** A model that is missing or damaged is a magenta cube at the first bone. Without a skeleton the body stands in the pose of its file and goes where the person goes. A bone without a place in the pose, or with one that is no number, is at rest. `AssetReport` of [nvengine-assets](../nvengine-assets) names each file.
- **What is different on one person** is in `ModelChanges` beside the path of a model: other textures, parts that are left out, the colour of the hair, the shape of a face, the colour of a skin, and the bone from which a head part hangs. The model of the file stays as it is, and whoever has the same changes in memory has the same meshes and materials. A face takes some milliseconds, so it is worked out beside the frames.
- **People with one model share** its meshes, its materials and the matrices that bind it to its bones. For themselves they have an entity, one for each part, and one for each bone that moves a part. All of it goes with them, and what they shared goes with the last one. Forty people come, change clothes and go for a thousand frames in a test, and then there is as much as before.

### What a person costs

For somebody whose state did not change nothing is written here. What Bevy leaves out by itself is a person that neither the camera nor the light sees: it is not drawn, and its bones are not sent to the graphics card. What is done for everybody who moves, seen or not, is to write their bones and to work out the box around their skin, from which Bevy knows whether they are seen. [nvengine-actors](../nvengine-actors) gives people more than ten metres behind the camera no new pose, and [the scene](../nvengine-render#people) has only who is near.

Measured over the whole frame, with the work of the processor and the wait for the graphics card, in the street of the example. Forty people are within the noise, so there were four hundred, each with one part and 18 bones, and here is a tenth of it:

| Forty people who walk | Plain sky | Real sky, with shadows |
| --- | --- | --- |
| before the camera | 0.2 ms | 0.3 ms |
| behind it | 0.1 ms | 0.1 ms |

That is a build for tests on a Radeon RX 7900 XTX and a Ryzen processor with 16 threads that had other work too, with 320 by 180 pixels. A person of the game has more parts, more bones and textures, and none was measured. Because so little is left to save, nothing here looks for people behind the camera by itself.

### What a body of the game has and this leaves out

A person is put together from the files that the records name. Of these it draws the models with their skin, the texture with the colours, the colours of the corners, the alpha, the shape of the face, the colour of the skin and of the hair, and the textures that a record puts in the place of those of a file. [nvengine-actors](../nvengine-actors#from-the-records-to-the-files) reads all of it from the records. The rest is still to come. Where the data are is `[documented]` in the layouts of [nvdata-records](../../../crates/nvdata-records/layouts); what the game makes of them, and what is said here about the files `.egm`, `.egt`, `.tri` and `.lip`, is a `[hypothesis]`.

| Missing | Where it is | What is seen for now |
| --- | --- | --- |
| Movement of the face: lips, eyes and moods | The `.tri` file beside the head, and `.lip` files | A face at rest |
| The length of the hair | `LNAM` of the person | The hair as its file has it |
| Thinner and heavier people | `NAM7` of the person, `DATA` of the race | Everybody has the width of the skeleton |
| Height, and the shine of the surroundings | The other textures of the set in the `.nif` ([M5 of nvdata-nif](../../../crates/nvdata-nif/README.md)), and `TX01` to `TX05` of `TXST` | A surface with [its bumps, its shine and its glow](#surfaces) alone |
| The way in which light goes through skin and hair | The kind of shader that the part names in the `.nif` | The same light as on a wall |

What is the engine's own choice here: the plain figure and its colour, the cube, and that both are seen for some frames.

## The ground

Each quarter of a cell is one mesh with 512 triangles and one material. The material is Bevy's own with other colours and other directions (`src/ground.wesl`), so the ground takes the light of the sun and the lamps, the shadows and the fog like everything else.

The colour of a pixel starts as the first texture of the quarter. Then each layer is mixed over it by its opacity at that place, in their order, and at the end it is multiplied by the colour of the points. The opacities of four layers are one picture with a pixel for each of the 17 by 17 points, which the graphics card mixes between them. So each point has what the plugin states. A layer that covers nothing at a pixel is not read there.

**Drawn at once.** Quarters differ in nothing but their textures and their values, so Bevy keeps those of all quarters in shared lists (`bindless` at `Cover`) and draws every quarter in view with one call. Without the lists each quarter is a call of its own, in the picture, in the one before it and in every picture of a shadow. On the systems of Apple that is still so, because nothing is drawn there with a list of buffers (`src/surface.rs`). A material of your own has the same choice: when many different ones can be in the picture, give it `bindless` too.

**Bumps and gloss.** A texture set can name a second file, with a direction for each spot in red, green and blue and the gloss in the alpha: claims C16 to C18 of [surfaces](../../../specs/nif/surfaces.md). They are mixed by the same opacities as the colours, and then they are the direction and the shine of the pixel for the sun and for every lamp. How strong and how wide a shine is, by the gloss and by the exponent of the land texture, is in `gloss.wesl` of [the seam](../nvengine-wgpu-seam#what-the-shaders-do). A set can say that it has no gloss, and then nothing of it shines. Nor does one whose file has no alpha ([surfaces](#surfaces)).

The bumps are in every style of the picture. The ground of the game is dull, so it shines only with the setting `graphics.terrain-specular`. That is off, and the style Enhanced of [nvengine-looks](../nvengine-looks) switches it on. A quarter whose sets name no second file is drawn by a shader that knows nothing of it, so its picture is the same to the last bit as before.

| What | Tag |
| --- | --- |
| The gloss is the alpha of the directions, and a mark of the set takes it away | `[documented]`, claim C17 |
| A direction goes from -1 at 0 to 1 at 255. Red grows to the east and green to the south, as the places in the texture do | `[observed]`, claim C18: counted in the textures of both games |
| The ground of the game does not shine at all, and one mod adds it | `[documented]`, the row `land_textures` of the [catalogue](../../../catalogue/nvengine/rendering/land.toml) |

What this engine chose, because nothing is known about the game:

- **Eight layers for a quarter.** The editor makes no more, by claim C19 of [cell-world-land](../../../specs/records/cell-world-land.md). When a plugin has more, the first eight are drawn and the rest is left out.
- **A texture is there once in 3.7 metres**, eight times along a side of a quarter.
- **How strongly the ground shines**: as [things do](#surfaces).
- Light is mixed, and not the numbers of the file. In the middle between two textures that is a little brighter.
- A quarter without a texture has the default one that the ini files of the game name, and so has a layer whose land texture names no file: `DefaultGround` of `nvengine-render`. That the game does so for the first case is a `[hypothesis]` (claim C21), and for a layer nobody asked yet. When no ini file names one, both have a plain colour. A file that is named and missing is seen as magenta and black squares, like on a model. When a file of directions is missing the ground is smooth, and where it may shine it shines everywhere. `AssetReport` names the file.

A cell comes and goes as four entities, four meshes, four materials and at most eight small pictures. A test flies over a hundred cells and finds no more of them than those near the camera.

## Surfaces

`src/surface.rs` makes a material for each part of a thing or a person from what its file says, and `src/surface.wesl` draws it. A part without anything of this is drawn by a shader that knows nothing of it.

| What | How it is drawn | When |
| --- | --- | --- |
| Bumps | The texture of directions turns the pixel. The corners of the file say where the texture goes; without them the shader works it out from the neighbours of the pixel. | Always |
| Shine | The alpha of that texture is the gloss. The colour and the exponent of the spot are those of the material. | With `graphics.specular`, which is off, and on in the style Enhanced |
| Glow | The glow texture, or else the colours of the part, times the colour and the strength of the material. How much light there is makes no difference to it. | Always |
| Light from the place | A part with the flag for it, such as a window by day or a beam of light, has the colour and the strength of the light that `Place::glows` has for its thing. Without one a part without light on it is white, and another one glows in the colour of its file. | Always |
| Mixtures | What the part and what is behind it are multiplied with is given to the graphics card as the file has it, so a beam of light is added and a painted shadow makes darker. The numbers of a screen are mixed and not light, as [the seam](../nvengine-wgpu-seam#what-one-can-see-through) says | Always |
| Alpha | That of the whole part, of the corner, of the texture and, where the file has the flag for it, of the angle from which it is seen, multiplied | Always |
| Cut and mixed | Left out where the alpha is too small, and mixed elsewhere | Always |
| Mist, smoke and dust | Thinner over the last 0.3 metres before what is behind them | With `graphics.soft-particles`, which is off, and on in the style Enhanced |

What is behind a part has its fog already. So a beam that is added gets weaker in the fog and brings none, and a painted shadow fades to nothing.

A part without light, a texture or colours is not drawn, because it would stand there as solid white, and `AssetReport` counts it. Light that is added and shadows that are painted throw no shadow.

The light from the place is a number of the mesh and not of the material, so windows with different lights still share their material and are drawn at once.

**Light in the air** is what of that is only added to what is behind it: the light that falls through a window, the cone below a lamp, the glow around one. In a file it is a stack of up to some dozen sheets with an alpha of a tenth or so. `Beams` of [the seam](../nvengine-wgpu-seam) says how much of it is seen.

- **By the files**, as in the original look, a sheet adds the number of the lamp or the sun, times its texture and its alpha. A lamp that is brighter than white is cut off at white for each colour.
- **Weaker**, as in the enhanced look, it adds a part of that, and a lamp above white counts as white with its hue. Right before the eye there is none: it begins at 0.3 metres and is whole from 2 metres on. Otherwise somebody who stands in the glow of a lamp looks through all of its sheets at once and sees a grey room.
- It adds its number in both looks, also where a fire adds its light, and it is no fire for the colours of the place.
- Without a strength, or without light, such as that of a window at night, it is not drawn at all.
- **It is drawn last and side by side.** Light that adds up needs no order, so the sheets that are drawn alike are one draw call, however many things they belong to. What is lost: smoke or glass before a beam takes nothing from it. That is a choice of this engine.
- Whatever has the light of its place and is mixed has a short shader of its own, because one looks through many of these at once.

| What | Tag |
| --- | --- |
| The first list of directions in a file goes where the second number of a place in the texture grows, and the second list where the first grows | `[observed]`, claim C20 of [surfaces](../../../specs/nif/surfaces.md) |
| The colours of the corners count without a flag. No part of New Vegas has the flag, and without them most painted shadows would be white | `[hypothesis]`, claim C13 |
| The alpha changes evenly with the cosine of the angle, and the back is like the front | `[hypothesis]`, claim C9 of [surfaces](../../../specs/nif/surfaces.md) |
| It does so only with a flag that the description of the format calls not used. So a sign stays as it is when it is seen from the side | `[hypothesis]`, claim C53 there, with a count of the files: hardly a sign has the flag, and most of what has angles of its own does |
| A sheet of light in the air is at most as bright as white | `[hypothesis]`, claim C39 of [rooms and lamps](../../../specs/light/rooms-and-lamps.md) |
| A part that has its light from the place is white without a source | `[documented]` for a part without light on it, claim C37 of [rooms and lamps](../../../specs/light/rooms-and-lamps.md). For another one the colour of the file is a guess, `[hypothesis]` |
| A black colour of the spot counts as white, because nine of ten glossy parts have it | `[hypothesis]`, claim C27 |
| A texture of directions without an alpha, as in DXT1, has no gloss. A card reads a full alpha there, and then pavements would be as wet as glass | `[hypothesis]`, claim C51 |
| A part whose alpha a special idle keeps the same has that alpha, so the lit windows of New Vegas are lit. What switches them off by day is not known | `[hypothesis]`, claim C52 |

What this engine chose, because nothing is known about the game:

- **How strongly things shine**: at full gloss as much as stone or glass, which mirror 4 of 100 parts of what comes straight at them, and less by the square of the gloss. So a wall with a little gloss stays a wall.
- **A glow is at most twice as bright as white.** The files go up to more than ten times, and what is brighter than white makes a halo.
- A part with gloss and no texture of directions is dull, because nothing says where it shines.
- A texture of directions without blocks and without an alpha, which no part of the games has, shines everywhere: its format does not say that the alpha is missing.
- **What is mist**: a part without light that is mixed as usual, neither lies on something nor hides something, and fades by the angle. Nothing in a file says it in a word. `[observed]` by a count of all models of a Tale of Two Wastelands installation: of 1,780 such parts 410 fade by the angle, and those are mist, smoke, dust and light in the air. The others are signs, stains and beams.
- A part that is mixed hides nothing, unless it is cut too.
- The shadow of a part that is cut and mixed goes as far as its alpha is above 0.05, by Bevy, so it can be a little wider than the part.

### What surfaces cost

`cargo bench -p nvengine-render-wgpu --bench surfaces` draws 2,000 boxes that fill the picture under twelve lamps, once with their colours alone and once with all three textures. This is what the second hall takes longer on a Radeon RX 7900 XTX:

| 2,000 parts of 100 models | 1920 by 1080 | 3840 by 2160 |
| --- | --- | --- |
| With bumps and glow | 0.09 ms | 0.49 ms |
| With shine too | 0.09 to 0.10 ms | 0.48 ms |

Both halls are drawn with two calls, because what differs in its textures alone is still drawn at once. The machine had other work, and at the larger size the time of the whole picture went up and down by 0.2 ms, but the difference by 0.01 ms. Nobody has measured on a smaller card.

**In the picture of the normals** ([the seam](../nvengine-wgpu-seam#the-normals-and-the-movement)) the ground, things and people face where their bumps say, because the shader that lights them draws that picture too. A part without bumps faces there where its corners say. What is mixed with what is behind it is not in the picture.

## The light

Things, people and the ground have Bevy's own material and shaders of this engine around it, `src/surface.wesl` and `src/ground.wesl`. Both call the pieces of [nvengine-wgpu-seam](../nvengine-wgpu-seam#what-the-shaders-do), and that page says what of the light is Bevy's and what is ours. A surface on which no light falls, by the mark in its file, is behind the fog too.

**Lamps.** Each lamp of the scene is one light of Bevy, for as long as it is there. Bevy cuts the picture into 4,096 boxes, 24 deep, and says which lamps reach each box: on the processor for up to 256 lamps, and on the graphics card for more. A pixel goes through the lamps of its box alone, and none is left out for being one too many. Four things keep a lamp from popping:

- Bevy leaves out the lamps behind the last box, so the boxes go as far as the camera sees.
- On the card the two lists of lamps in boxes start with room for 1,000 lamps of which each reaches a quarter of all boxes. When that is too little Bevy makes the lists longer, and some lamps can be missing for the few frames until then.
- Bevy asks for the shaders of the card only when the card finds the lamps, and without them no lamp shines. So the card does it from the start until they are there, and only then the processor begins.
- A lamp that is switched off or on is so in the same frame.

A lamp gives less light on its way by its radius and its exponent, in the numbers that a file and a screen have: at half of its radius a white wall shows half of the number that it shows close by. White light from close by shows a white wall as white. A lamp with a colour below 0 takes light away, also from the light around, and never more than there is. A spot is a cone that gets darker on the last fifth of the way to its side, and is at most 170 degrees wide. A lamp with the mark for a shadow throws one, a spot as well as one that shines to all sides.

**What a surface shows** is the number of its colour multiplied with that of the light, also in the dark: see [colours and light](../nvengine-wgpu-seam#colours-and-light).

**A room.** A place that has a light of its own and nothing above it is a room. Its light takes the place of that of the sky, and nothing of the sky is seen. Its lamps, the light from one side and the light around are added in the numbers that a file and a screen have, and its fog is mixed in them too: claims C33 and C34 of [rooms-and-lamps](../../../specs/light/rooms-and-lamps.md), a `[hypothesis]`. So two lamps that each show a white wall with half of white show it as white together, and a black wall in a tenth of a fog has a tenth of its number. When the fog was mixed as light it had more than a third, which lay over dark rooms like a grey veil. With `graphics.natural-shading` a side that a light only grazes is lighter here too, and the fog stays as it is. The light from one side throws no shadow there: claim C7 of [rooms-and-lamps](../../../specs/light/rooms-and-lamps.md), a `[hypothesis]`. What is behind everything is the colour of the fog, or black. Where the place ends, by its fog, the camera ends too.

**Outside** nothing changed when this came. Bevy gives back 0.4524 of the light from all sides on a rough surface. The strength of both skies was chosen under that, so here the light of a sky counts with that share. The light of a room is that of its record.

By day the light outside is that of the weather of the game, when there is one ([nvengine-sky](../nvengine-sky#the-light-of-the-weather)). Then `SkyState::is_of_weather` is set, and a surface adds the light of the sun to that around in the numbers that a file and a screen have, and not as light: claim C36 of [the spec](../../../specs/weather/weather-climate-and-day.md), a `[hypothesis]`. How much of the sun it gives back follows from the angle between the two alone, so it is as bright from every side, and its gloss is light on top. What faces the sun and what lies in the shade is the same either way. A lamp in such a light is added in the same way. Between the two a side is darker by numbers: in the weathers of the games at most by a tenth of white, on a white surface that gets about two fifths of the sun. With `graphics.natural-shading` the light is added as light, so no side is darker than without it, and all others are lighter.

**The fog** outside is mixed in the numbers of a screen too, as in a room: claim C40 of [the spec](../../../specs/weather/weather-climate-and-day.md), a `[hypothesis]`. That counts for land, things, people, plants, water, smoke and the sky alike, so none of them stands out of it.

Under clouds `SkyState::spread` says how much they spread the light of the sun. With `graphics.soft-light-under-clouds` they take up to half of it, and two thirds of what they take come down from the whole sky. `ViewValues::above` has what level ground gets of that, worked out in the same way as the light of the sun there, so under the thickest clouds open ground has a sixth less of the sun. How much of it comes to a surface says `clouds.wesl` of the [seam](../nvengine-wgpu-seam). The half and the two thirds are a choice of this engine.

What this engine chose, because nothing is known about the game: how a cone gets darker, and the colour behind a room.

### What lamps cost

`cargo bench -p nvengine-render-wgpu --bench lamps` draws a hall with 1,000 lamps, of which 100 flicker, and the same hall with a thing without light in the place of each lamp. These are the differences between the two halls on a Radeon RX 7900 XTX and a Ryzen 7 5800X3D. The aims are the row of the lamps in [the budget](../../../docs/design/original-places.md).

| | 1920 by 1080 | 1280 by 800 | Aim, middle and small class |
| --- | --- | --- | --- |
| The card, with 100 lamps in view | 0.20 ms | 0.11 ms | 1.0 and 2.0 ms |
| The card, with 800 lamps in view | 0.25 ms | 0.14 ms | |
| The main thread, with 100 lamps in view | 0.2 ms | 0.2 ms | 0.3 and 0.6 ms |
| The main thread, with 800 lamps in view | 0.3 ms | 0.2 ms | |
| The main thread, with `graphics.light-distance` at 60 metres | 0.3 ms | 0.3 ms | |

The card is far above both classes, and nobody has measured on one of theirs. The times of the card went up and down by 0.02 ms. Before the lamps of a room were added in the numbers of a file they were 0.16 and 0.20 ms at the large size. The machine had other work, so those of the main thread go up and down by 0.1 ms, and the time in which the processor gives the work to the card by more than the lamps cost. The one frame in which 1,000 lamps come takes up to 3 ms longer than one in which 1,000 other things come.

## The sky

The plain sky is one colour behind everything, with a sun and a light from the whole sky that never change. It is two constants and no entity. While the real sky is switched off nothing is made, sent or drawn for it. Its two materials stay registered with Bevy.

A real sky is two entities, and both are behind everything else that is drawn:

1. **The air, the Milky Way, the sun and the moon** are one triangle over the whole picture (`src/sky.wesl`). A pixel works out in which direction it looks, and what is there. The moon is a ball: the pixel asks which point of it is seen, looks that up in the map, and lights it from the side of the sun. Nine looks in a pixel make its edge smooth, and only the pixels at the moon do them. The bright ring close to the sun is a glare, which is gone when the sun is hidden. The wide light around it is that of the air and stays.
2. **Each star is a small square** that the graphics card puts in its place (`src/stars.wesl`). The squares go to the card once a year. Turning the sky is one matrix. A star behind the moon or below the horizon has no size. A bright one gets a larger square, and its middle is never much brighter than white, so its edge stays soft.

**The sky of the original** comes from the files of the game while the real one is off (`src/sky/dome.rs`). The model of the air is one entity around every camera. The colour of a corner says how much of each of the three colours of the weather is there, and `dome.wesl` adds them up in the numbers of a screen. The sun, its glare and the moon are up to four pictures that the same shader puts on it, because the games add numbers and a mixture on the graphics card adds light. Each part of the model of the night sky is another entity, whose stars `night.wesl` adds but behind the moon. By day it is not there. The glare is weaker the less is seen of the sun ([how](../nvengine-wgpu-seam#how-much-of-the-sun-is-seen)). Claims C45, C47, C48 and C53 of [the spec](../../../specs/weather/weather-climate-and-day.md) say what of it is a `[hypothesis]`.

**Clouds** are in front of every sky (`src/sky/clouds.rs` and `clouds.wesl`). Each part of the model of the game is a layer: one entity around every camera, of which only the direction of a point counts. They are drawn after the stars in the order of the parts, and before everything else that is mixed with what is behind it. A pixel shows the number of the picture times the number of the colour, as [claim C44](../../../specs/weather/weather-climate-and-day.md) has it. Then the fog comes over it as over the sky. Where a layer is thin, its number is mixed with that of the sky and not its light, as [the seam](../nvengine-wgpu-seam#what-one-can-see-through) says, or a thin bright cloud would look thick. Nothing of a layer is seen below the horizon. The movement is in the shader, so in a frame in which no colour changes nothing is written. While the weather changes a layer has two pictures, and the shader mixes them before the sky comes through. A model or a picture that no file has is left out, and nothing stands in its place. Four layers over the whole picture take 0.01 to 0.04 ms of the time of a Radeon RX 7900 XTX at 1920 by 1080.

**Rain and snow** fall in a box around the camera (`src/sky/falls.rs` and `falls.wesl`), when `graphics.rain-and-snow` is on. Every drop has a place of its own in the box, and `falls.wesl` works out from the time, the wind and the place of the camera where it is now, so a camera that moves goes through the rain and does not take it along. Nothing of it is written from one frame to the next. All drops are one mesh of 16,000 squares and one call: a fourth of them in a box of 9 metres, whose streaks one sees one by one, and the others in one of 28 metres, each of them wider because it stands for many. A drop under one of [the roofs](../nvengine-wgpu-seam#the-roofs) is not drawn. A shower that is half as dense draws half of them. A drop that is narrower than a pixel is as wide as one and hides less, so on a small picture there is as much rain as on a large one. It gives back what a white thing gives back at its place, half of it in the sun, so it is dark at night and white in a flash. No shadow is looked for, and a lamp does not light it. Snow is 56,000 flakes in the same two boxes. A flake has no edge, one right before the eye is wide and faint because the eye looks at what is far away, and half of its light is that of the sky at the horizon behind it. The rest is what falls on it, with the shadow of the sun. In a room there is none, because the camera is not under the sky.

With `graphics.wet-surfaces` the rain makes the ground and things **wet**: `ground.wesl` and `surface.wesl` ask the roofs of a pixel and give it to `wetted` of [the seam](../nvengine-wgpu-seam#what-gets-wet) before its light. Without rain that is one comparison for each pixel.

What it takes:

| When | What happens |
| --- | --- |
| The first frame with a real sky, also after it was off | The maps of the moon and of the Milky Way are read and get their smaller pictures, and the squares are made: about 200 ms in a debug build, nearly all of it for the Milky Way. It belongs where a game loads. |
| The sky turned enough to be seen, about every two seconds of the clock of the game | The numbers of both materials and of the two lights are written, less than a kilobyte |
| Any other frame | Nothing is made and nothing is sent. Drawing it takes less than the 0.3 ms by which two measurements differ, for 1920 by 1080 pixels on a Radeon RX 7900 XTX, and 18 ms with llvmpipe, which has no graphics card. |

The Milky Way is less than 0.1 ms of that on the same card, and 2 ms with llvmpipe. Its map keeps 45 MB on the card, and that of the moon 11 MB. A star is spread over a pixel or two by a fixed amount, because a point would come and go between two pixels.

## Shadows

Under a real sky and under that of the original the one light throws shadows, from the sun by day and from the moon at night. Bevy draws the world for that three more times in each frame, as seen from the light: up to 15, 47 and 150 metres from the camera, each into 2048 by 2048 points. Farther away there is no shadow. When neither of the two is up nothing of it is drawn, and never under the plain sky. The direction, the colour and the strength come with the scene. The light goes out before it comes from the other one, so no shadow jumps.

People throw shadows like everything else, the plain figures too. The street of the example takes 0.7 ms more with them on the Radeon RX 7900 XTX at 1920 by 1080 pixels, and 12 ms more with llvmpipe. That is measured over the whole frame, with the work of the processor, and with a flat plate under the street in the place of the hills. It grows with the number of things that are close, because each is drawn again. The three pictures keep 50 MB on the card. A frame at 60 pictures in a second has 16.7 ms, and shadows may take up to 2 ms of them on such a card. Nothing makes them less detailed by itself when they take longer.

**The three pictures take turns** (`src/turns.rs`) when the game is fast enough, which is while frames are drawn beside the game and take 5 ms or less. At 400 frames in a second and more a frame draws one of the three anew: the nearest in every second frame, each of the others in every fourth. Between 200 and 400 it draws two, the nearest always. A picture that is kept is looked at with the numbers with which it was drawn, so the shadow of what stands still is where it always was, however the camera moves. One that no longer holds all that the camera sees is drawn at once, and none gets older than 10 ms, the nearest 5 ms. A second camera with the mark `SharesShadows`, such as that of a mirror in the water, draws none: it looks into those of the last frame, and no list of what throws a shadow is kept for it. With any other second camera all are drawn.

**A thing loses a little of its height in its shadow.** So that a surface throws no shadow on itself, a place a little above it is looked up. With the 1.8 dots of Bevy that is about 10 cm where the second picture is used, so the foot of somebody had no shadow there, and that of the leg began beside it. Here it is 1.3 dots, or 7 cm. With less, plain walls and slopes far away get stripes: two points beside each other differ by up to 15 of 255 with 0.6 dots, by 7 with 1.0, by 3 with 1.3 and by 1 with 1.8. A step of the drawing test holds it from both sides.

## A picture in memory

With `Target::Memory` nothing is drawn until `Picture::of` asks for it. It lets the app draw, copies that frame and waits for the copy. So a picture is always of a frame that began after the call, however far the graphics card is behind. A frame that asked for a shader which was not there yet does not count, and the next one is drawn.

With some drivers the shaders are most of the time of a check: Bevy compiles 45 of them for a simple scene, most of them for effects that this crate does not use, and has no switch for that. So a check compiles them on every core.

## What it can do

`RenderCaps` says it: one material model, `Plain`, and no ray tracing. The plain material has the texture with the colours, the colours of the vertices and light that comes back in every direction alike. Things, people and the ground have [their bumps too](#surfaces), and their shine with a setting. Things and people glow, and are mixed with what is behind them as their files say.

There is one light from one side, which is that of the sun, of the moon or of a room, one from all sides, and any number of lamps. Under the plain sky the direction and the strength of the first two are constants in `src/light.rs`, and the colour of the background is one in `src/draw.rs`. They are a choice of this engine and say nothing about the game, and there are no shadows. The shine of the ground is off until its setting is on. Smooth edges and other additions are off, and there is no setting for them here.

## Tests

The unit tests read the entities and need no graphics card.

`tests/picture.rs` draws the made-up world of [nvengine-testkit](../nvengine-testkit), which the example shows too, into memory and looks at the numbers: where the pixels of one colour are, and whether that is where the camera has to see the thing. Drivers round differently, so the edges have room for two pixels and no test compares one pixel with a number. It runs with a driver that draws without a graphics card too, such as llvmpipe of Mesa. It is one test with several steps on one app, because each app compiles its shaders anew. Its steps with the real sky are in `tests/picture/sky.rs`: the sun, the moon and a bright star are where the almanac has them, by day, at dusk and at night, at both places. The moon of one hour of each month of 2021 is compared with NASA's table: the lit part, and how much the picture is like NASA's map on a ball that is turned as the table says. It is less like it with two degrees more or less in any way. The shadow of a post is on the side away from the sun and the moon, and as long as their height says to four pixels. A bright star is wider than a faint one, unless the setting makes them alike. The Milky Way is where the almanac has the middle of the galaxy, the galaxy in Andromeda is on the right side of it, and the moon hides a part of it.

Its steps with people are in `tests/picture/people.rs`. The plain figure is where it has to be. A skin takes its place, and each frame until then is looked at. One of another kind comes behind the camera and is whole in the first frame after the camera turns. An arm bends by known angles, and each time one single frame has it where the pose of that frame says. With a missing skeleton, a missing model and a damaged one somebody is there. A block of hair that hangs from no bone has the colour of one person and then of another, moves by the number of a face, gets the colour of a skin, and lies on its side with the head. Forty people have their bones on the graphics card while they are in the picture, and none of them when they are behind the camera or gone. Under a real sky a person has a shadow away from the sun, and under the plain one there is none.

Its steps with things that are turned and have a size are in `tests/picture/turned.rs`. An arrow has a mark ahead, one to its right and one above it. It is turned about each axis and about all three, seen from the south and from above, and where both pictures have a mark the solid world has one too: somebody very small is let go there and stands on it. A crate of half the size and one of three times the size hold a body at the edges that are drawn. What is out of the picture is not drawn, and Bevy works that out from the box around each part, turned and grown: a large crate and an upright post are seen although the boxes of their models would be outside.

Its steps with light are in `tests/picture/light.rs`. Most are before a white board, and compare the light at one place with a number that is worked out by hand: a lamp at three distances with three exponents, two hundred lamps that together are as bright as one, a lamp between 1,500 others and one 600 metres away, a lamp that is switched off, one that takes light away, a spot in and out of its cone, both kinds with a shadow, the light of a room, and the fog with three powers and an end. The last step goes into two rooms of a plugin, which have the light, the fog and the lamps of their records.

Its steps with the ground are in `tests/picture/ground.rs`. A ray for each of 3,000 pixels says whether the rule that made the hills has ground there. A look straight down at the corner of four cells finds no pixel of the sky. When the camera is far from the last cell, the only thing in the picture is a cube that stands before it. With a low sun the ground is dark where that rule has a hill before the sun, and light elsewhere. A chart with known opacities shows that the textures mix as they have to, in each quarter and along both axes.

Its steps with bumps and gloss are in `tests/picture/shapes.rs`, on a flat cell under one lamp. Eight strips have directions that lean to eight sides, and each is as bright as its angle to the lamp says. On black ground only the shine is seen. There is none until the setting is on, and then a high exponent makes it brighter in its middle and smaller, and with the mark of the set or with an alpha of 0 there is none.

Its steps with the surfaces of things are in `tests/picture/surfaces.rs`. Tiles lie, stand and hang in rows, some in a mirror and some without the directions of their corners, and each of eight leaning textures makes them as bright as the angle to the lamp says. In the dark each tile glows in the colours that are worked out by hand. Twelve tiles without light lie over a grey one, each mixed in another way, and are compared with numbers too, some of them in a fog. One of them is a sheet of light in the air, and it has the number of its light by the files, weaker, brighter than white, and right before the eye.

Its step with many things is in `tests/picture/many.rs`: 8,000 things of 100 models with five kinds of surfaces, on 16 cells of land. It holds two counts and no time, because a time says something about one machine at one moment: how often the graphics card is told to draw (`Work`), and how many places are written while the camera moves. Neither may follow the number of things.

Its steps with the normals and the movement are in `tests/picture/before.rs`. The yard, the hills, a room, the ground with bumps, the tiles that lean and a person are the same to the last bit when a part asks for both. A box that the game moves, an arm that bends and somebody who takes the place of somebody else have the movement that their places say, and the strips of the ground and the tiles face to the sides to which their textures lean.

Its steps with what is mixed are in `tests/picture/mixed.rs`. Tiles of two kinds stand by turns, some before others, and each colour is one that is worked out by hand. They may take a few draw calls. Sheets with one side and with two lie over each other in one call, others show their backs, and glass hangs before a lamp: what has one side is not seen from behind and throws no shadow there. 600 sheets with one mesh lie over each other like the tiles of a roof, and in each of 40 frames they look as they do when every sheet has a mesh of its own. 150 panes of three kinds, large and small, near and far, then make the same picture as in the order of Bevy, to the last bit and in fewer calls.

Its steps with frames that follow each other are in `tests/picture/flow.rs`. 24 steps that take a while are all done by one thread. A frame that is drawn beside the game comes one later and is the same. While the maps of the shadows take turns the camera runs and turns and a box moves away, and at any moment the picture is the one with all maps drawn anew.

Its step with the bindings that are kept is in `tests/picture/kept.rs`. Things come and go, the picture gets another size, a second camera wakes, sleeps and goes, and each of these frames is the same to the last bit as with all bindings made anew. So is a place after a door, and one with a new page of textures. While the camera turns and a box moves nothing is made.

Where there is no driver at all, this program has another test in its place, and the name says so: `all_left_out_because_there_is_no_graphics_driver`.

`WGPU_ADAPTER_NAME=llvmpipe` picks a driver by a part of its name. That is a variable of Bevy.

## Open

- **The ground of a far cell just ends.** There is no far view yet.
- The parts of a cell that a plugin hides are drawn, because which bit hides which quarter is open.
- **Nobody lists this group.** `nvengine-app` gets it with the program that plays a game.
- A backend tells nothing after a frame, such as how long it took.
- The moon is a smooth ball: its mountains throw no shadows.
- [What a body of the game has](#what-a-body-of-the-game-has-and-this-leaves-out) and is not drawn yet.
- A shader that cannot be compiled makes `Picture::of` panic with the reason. In a window nothing that needs it is seen, a skin too, and Bevy writes the reason to the log.
- Shadows of lamps that are marked have hard edges and as many points as Bevy gives them. When more lamps are marked than the card has room for, Bevy says which ones throw one. In the files of the games only a spot has a mark for it.
- With llvmpipe of Mesa 26 a surface with holes crashed when the sun was worked out before the lamps, so `light.wesl` has the lamps first.
- A window does not wait for shaders. When everything needs other ones, as when the real sky is switched on, all that is drawn can be missing for some frames, and people too.
- Somebody more than ten metres behind the camera keeps their last pose, and so does the shadow that they throw into the picture.
- The compressed formats of textures need a graphics card that has them, as those of desktops do. What happens on one without them was not tried.
- What an alpha mixes is drawn in the order of the distance of its middle, as Bevy does it, wherever two things may cover each other. Two that go through each other are never both right.
- A picture of a window is not checked by a test, because the machines of the checks have no screen.
