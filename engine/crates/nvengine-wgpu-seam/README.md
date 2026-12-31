# nvengine-wgpu-seam

What the backend that draws and its parts share. A **part** draws one kind of thing with shaders of its own, such as water or grass, and is a crate of its own beside [nvengine-render-wgpu](../nvengine-render-wgpu). With this crate a part is built and tested without that backend.

Role: `adapter`. The design is in [original-places.md](../../../docs/design/original-places.md#parts).

| Item | Is |
| --- | --- |
| `SeamPlugins` | The one plugin group of this crate. Who adds Bevy's renderer adds it after that and before the parts. A part does not add it. |
| `SceneCamera` | The mark of the camera through which the scene is seen |
| `PartSystems` | The set in which the systems of a part find the scene of this frame, in `Update` |
| `ReadyMaterialPlugin` | Adds a material as the `MaterialPlugin` of Bevy does, and has the textures that come with it ready before it. With that of Bevy a new thing can be [a frame late](#a-material-and-its-textures) |
| `ViewValues`, `Sunlight` | What every surface of a place shares: the time, the light around and how that of the sun is added to it, the fog, the wind, the square of near cells, and how wet the ground is |
| `ViewBuffer` | The same on the graphics card, as one buffer that every material has among its bindings |
| `Beams`, `nvengine_wgpu_seam::beams` | How much is seen of the light in the air: of the beams at windows and lamps and the glow around them. By default it is what the files say. A setting of another crate can have them weaker, and then there is none right before the eye: `before_the_eye` |
| `nvengine_wgpu_seam::place` | The piece of shader that every material of a place calls: `in_place`, for the light around and the fog, or `behind_fog` for what has no light on it |
| `nvengine_wgpu_seam::numbers` | The piece that turns a colour into what light is multiplied with: `by_power` ([why](#colours-and-light)) |
| `nvengine_wgpu_seam::light` | The piece for a material that is lit: `lit`, for the light of the sun and of the lamps |
| `nvengine_wgpu_seam::gloss` | The piece for a material whose files have gloss: `reflectance_of` or `reflectance_by_colour`, and `roughness_of`, give Bevy's `PbrInput` its numbers |
| `mixture::draw`, `nvengine_wgpu_seam::mixture` | What a material that one can see through calls in its `specialize`, and `mixed`, through which its shader gives its colour: see [what one can see through](#what-one-can-see-through). `mixture::IsLightAgain` is the set of the pass after which the picture is light again |
| `nvengine_wgpu_seam::mixture::soft` | `soft(position, over, values)`: how much is left of a pixel of smoke before a wall, from 0 to 1. It is 1 without `ViewValues::soft` and for a camera without a picture of depths |
| `own_light::ADDED`, `nvengine_wgpu_seam::own_light` | What a material of fire is mixed with and gives back, `added`, so that a pass after the scene knows how much of a pixel shines by itself: `is_a_light`. What a lamp lights says with `mark_of_lamps` how much of its hue it has from that: `is_of_lamps` |
| `own_light::mixture`, `own_light::word` | How a thing is mixed by the two factors of its file, and what its shader has to know for `hiding`: see [what becomes of the mark](#what-becomes-of-the-mark) |
| `nvengine_wgpu_seam::surface::bumps` | The piece for a material whose files have directions: `way_of` reads one, and `in_world` turns it to where the texture lies |
| `RoofValues`, `ROOFS`, `nvengine_wgpu_seam::roofs` | [The roofs](#the-roofs) of the place, the buffer with them on the graphics card, and the piece that asks how much of the sky is open over a place |
| `WallValues`, `WALLS`, `nvengine_wgpu_seam::walls` | [Where the light of a lamp ends](#where-the-light-of-a-lamp-ends): who gives a lamp its map, the buffer with all of them, and the piece of shader that asks it |
| `nvengine_wgpu_seam::wet` | The piece that makes a surface [wet](#what-gets-wet): `wetted` |
| `SceneSun`, `SceneLamp` | The marks of the entities that are the [light from one side and the lamps](#the-marks-of-the-lights) |
| `sun::SunSeen`, `sun::SunBuffer`, `nvengine_wgpu_seam::sun::seen` | [How much of the sun is seen](#how-much-of-the-sun-is-seen), for everything that the sun does to an eye |
| `SharesShadows` | The mark of a second camera that looks into the shadow maps of the scene and draws none of its own |
| `CameraNeeds` | What the parts need of the camera: pictures of the depths, the [normals and the movement](#the-normals-and-the-movement), and colours brighter than white. The camera of the scene always has the last ones: what is seen through is mixed by its numbers, and that takes them |
| `nvengine_wgpu_seam::normals::stored`, `normals` | The piece that reads and writes a stored normal, and what a material says so that its normals are right |
| `nvengine_wgpu_seam::movement::corners` | The piece for a material that moves its corners by itself |
| `Samplers` | One sampler for each way in which a texture is read. Who puts a texture on the graphics card takes its sampler from here, because all materials share a list with little room |
| `alone` | An app in which a part draws into memory without the backend, for its tests |
| `pane` | A pane before the camera that shows the normals or the movement as colours, for tests and for whoever builds with them |

## A part

A part is a Bevy plugin. It reads the [`Scene`](../nvengine-render) and nothing else of the engine.

1. **Its systems** are in `PartSystems`. They bring entities of its own up to date with what the scene lists as changed.
2. **Its materials** are added with `ReadyMaterialPlugin` and have `ViewBuffer` as a storage buffer. The values change in every frame and the materials do not.
3. **Its shaders** work out the colour of a pixel and give it to `in_place`, with the share of the light around that the surface gives back. So the light around and the fog are the same on every surface. A surface that the sun and the lamps light fills Bevy's `PbrInput` and calls `lit`, whose answer is what `in_place` takes. The colour in there has to go through [`by_power`](#colours-and-light) once. One that shines by itself gives its colour to `behind_fog` alone. When it is added to what is behind it, as fire is, it also uses `own_light::ADDED`.
4. **What it needs of the camera** it sets in `CameraNeeds` when it is built. Every camera of the scene gets it, also one that was there before the part.

`tests/part.rs` has the smallest one. Its shader is `tests/square.wesl`.

## A material and its textures

Bevy hands new textures to the graphics card in the same step in which it binds them for new materials, and does not say which of the two comes first. When it is the material, Bevy tries again in the next frame, and until then nothing with this material is drawn. The ground of a cell that comes is a hole for one frame then.

Which of the two comes first is chance, and it changes when anybody adds or removes a step of the drawing. So every material of the engine is added with `ReadyMaterialPlugin`. The test `drawn` of [nvengine-app](../nvengine-app) asks Bevy for all pairs without an order and fails when a material is among them.

## The normals and the movement

Both are drawn before the scene has a colour, for every camera of the scene, while a part asks for them in `CameraNeeds`. When none asks, no camera has them and a frame costs what it did. The camera of a mirror image is no camera of the scene, so it has neither.

| | The normals | The movement |
| --- | --- | --- |
| Asked for with | `CameraNeeds::normals` | `CameraNeeds::movement` |
| A pixel has | The direction in the world to which its surface faces | How far that came since the last picture what it shows: to the right, where 1 is the whole width, and down, where 1 is the whole height |
| It is stored as | Three numbers of 10 bits, `normal * 0.5 + 0.5` | Two half numbers |
| In a material, a pixel is read with | `prepass_normal` of `bevy_pbr::prepass::utils`, or `from_picture` of `normals::stored` on the stored number | `prepass_motion_vector` of the same |
| A pass of its own finds the picture in | `ViewPrepassTextures::normal` | `ViewPrepassTextures::motion_vectors` |
| Where nothing is but the sky | Black. `from_picture` makes no direction of it, a vector of length 0 | How far the turn of the camera moved the sky. A sun or a moon that goes over the sky by itself has none |

What a reader has to know:

- **What one can see through is in neither.** Water, glass and whatever else is mixed with what is behind it have there the surface behind them, also a part that is cut and mixed. A material with holes is in both, without its holes.
- **With several samples for each pixel** both pictures have as many. The shader gets `texture_multisampled_2d`, and `MULTISAMPLED` is set in a material.
- **With a render scale below 100 percent** the pictures are as large as before and only their corner is filled, as that of the depths. So a pass multiplies the place that it reads by the share that is drawn. The numbers of the movement are shares of the drawn part, so they are the same with every scale.
- **What a pixel shows was at `place - movement` in the last picture**, with places from 0 to 1. That can be outside of it.
- **Something that is new has not moved**: ground that comes, a thing that appears, and somebody who comes into the picture.
- **When the camera jumps**, such as through a door, the movement is that of the jump, and what it leads to is not what was there. A part that keeps what it drew has to begin anew then.

### What a material has to do

Most have to do nothing. Bevy knows the place and the bones of a thing in this picture and in the last one, and its own shader draws both. That is so for a material that is made from Bevy's one as an `ExtendedMaterial`, too.

| A material that | Does this |
| --- | --- |
| uses Bevy's `PbrInput` | Calls `normals::work_out` where it says how it is drawn. Bevy would take the rounded normals from the picture otherwise: the scene would look a little different as soon as a part asks, and bumps would be there twice |
| turns the normal by itself, by a texture that Bevy does not know | Has a shader for the picture of the normals that turns it in the same way, and calls `normals::draw_with` with it. `ground.wesl` and `surface.wesl` of the backend are two |
| moves its corners by itself, by the time or the wind | Has a shader for the corners in `prepass_vertex_shader`, which its shadows need anyway, and says there where the corner was |
| can be seen through | Nothing. It is in neither picture |

For the third one the values of the view have the time and the wind of the last picture. Put what moves a corner into a function of the corner and of `ViewValues`, and call it twice:

```wgsl
out.world_position = vec4(swayed(corner, values), 1.0);
@if(MOTION_VECTOR_PREPASS)
out.previous_world_position = vec4(swayed(corner, as_before(values)), 1.0);
```

`as_before` is in `movement::corners`, and `tests/swaying.wesl` is a whole shader that does it. The rest is Bevy's. A shader of its own for the pixels writes `moved(place, before)` from the same file. A thing that is carried and moves its corners as well takes the corner of the last picture from `get_previous_world_from_local` of `bevy_pbr::render::mesh_functions`.

Water has nothing to do, because one can see through it. Grass, trees and flags in the wind have to do this.

### What they cost

`cargo bench -p nvengine-render-wgpu --bench before` draws the made-up village and the hills with each of them while the camera turns. This is what the passes take that draw the pictures, on a Radeon RX 7900 XTX, village and hills:

| | 1920 by 1080 | The same with four samples | 3840 by 2160 |
| --- | --- | --- | --- |
| None of them | 0 | 0 | 0 |
| The normals | 0.03 and 0.03 ms | 0.06 and 0.04 ms | 0.14 and 0.12 ms |
| The movement | 0.03 and 0.03 ms | 0.05 and 0.05 ms | 0.10 and 0.07 ms |
| The normals and the movement | 0.03 and 0.04 ms | 0.08 and 0.07 ms | 0.17 and 0.14 ms |
| Both, and the depths | 0.04 and 0.04 ms | 0.16 and 0.10 ms | 0.19 and 0.18 ms |

The scene itself takes no longer with the normals and the movement. With four samples and the depths too it does, by 0.07 ms in the village and 0.01 ms on the hills. 2,000 parts that fill the picture and all have bumps cost most: both pictures make them 0.01 ms slower at 1920 by 1080 and 0.11 ms at 3840 by 2160 (`--bench surfaces`). The machine had other work, and at the larger size the time of the scene went up and down by 0.05 ms. Nobody has measured on a smaller card, nor four samples at the larger size.

## The roofs

Rain falls, and the ground gets wet, where nothing is above. `RoofValues` has how high the highest solid thing is over each of 256 by 256 points, half a metre apart. The backend writes it when it draws anything that needs it, and the seam sends it to the graphics card when it is another one: 256 KiB, into the same buffer each time. So a material has [`ROOFS`](src/roofs.rs) among its bindings and is never made anew.

A shader reads the heights of the four points around a place with `around`, and `open_sky` makes of them how much of the sky is open there. Beside the square and without roofs that is all of it. No function can be given a buffer, so each shader reads the four by itself.

### What gets wet

`ViewValues::wet` says how wet the ground is under the open sky, from 0 to 1. A material that can get wet multiplies it with the open sky over the pixel and calls `wetted` before `lit`: the surface gets darker, by 45 in 100 of its number when it is rough and by 20 when it is smooth, and what faces down stays dry. On what is level there is water too: it stands in hollows, which are patches some metres wide where the ground and its bumps are flat, and what is above them has a thin film, which counts a third.

The answer of `lit` goes through `mirrors_the_sky` before `in_place`. The water lies on top: it hides a part of the ground, with its light and shadows, and shows what it mirrors there instead. That part follows from the angle, 2 in 100 from straight above and more the flatter one looks, but never more than 30 in 100 for a film, because asphalt is rough, and 60 for standing water. Straight up there is the sky to mirror, in the colour of the fog and never brighter than the mean of the sky, so a bright fog before a dark sky makes no milk of the water. At the horizon are houses and hills, as bright as a grey of 0.45 in the light around. So a road gets darker by the rain, also far away. A lamp shines in the water, and the sun does not, because it is behind the clouds. The games have nothing like all of this.

## Where the light of a lamp ends

A lamp can have a map of what is around it, `WallsState` of [nvengine-render](../nvengine-render): how far something is in each direction. `WallValues::put` gives it one, and says what goes into `shadow_depth_bias` of its light. Bevy uses that number only for shadows of its own, which such a lamp does not have. So the number of the map comes to the shader with the lamp, and no lamp needs a second list. The part after the point is how much of the shadows is there.

- **What is sent.** All maps are in one buffer of 16 KB for each lamp. A map is sent when it is another one, and nothing is sent while nothing changes. The buffer grows with the number of lamps, and a new one is made only when they become more than twice as many. Without any map it has 8 bytes.
- **What a pixel does.** For each lamp with a map it reads the four directions around its own. When nothing ends before the pixel, that is all. Otherwise what ends in each of the four has to be nearer to the lamp and some centimetres higher than the surface of the pixel. What ends on the surface itself is not higher, however slant the light is, so no wall has a pattern of its own shadow on it. That a window lies deeper than the solid shape of its wall is not for the shader to know: whoever makes the map lets light go a little way into a wall.
- **How fine it is.** Two neighbours are 3 degrees apart, which is 25 centimetres at five metres. A thing can be narrower than that, such as a shelf. So where a thing ends, a number says two distances, that of the thing and that of what is beside it, and how much of what is around the direction the thing is: of a square twice as wide as the step to the next one. It takes only that part of the light, and the four are mixed by how near they are. So an edge is as soft as three steps, and the shadow of a shelf is wider and weaker than it should be but the same along all of it. With one distance for each direction it is a row of dots.
- **What a material has to do.** `lit` asks the map, so a material that calls it has `WALLS` at binding 58. One whose bindings are one list for all surfaces, as those of the backend are, sets `of_material` first.

## The marks of the lights

A part finds the light from one side with `With<SceneSun>` and the lamps with `With<SceneLamp>`. It may read them, and switch on what Bevy has for a light: a field such as `contact_shadows_enabled`, or a component beside it such as `VolumetricLight`. It does so once for each light that is new (`Added<SceneLamp>`), in `PartSystems`, and that stays for as long as the light is there. The colour, the strength, the reach, the cone, the place and whether there is a shadow at all come from the scene, and the backend writes them whenever they change. A part never moves a light and never takes one away.

A lamp that becomes a spot is a new light.

## What the shaders do

| File | Holds | Whose |
| --- | --- | --- |
| `place.wesl` | `in_place`: adds the light around, takes away what a negative lamp takes, never goes below black, and makes of the product the light of a screen. Then `behind_fog` lays the fog over it. Past the end of a place there is nothing but its fog. A part that is added to what is behind it or multiplied with it takes `before_fog`, and then `added_behind_fog` or `multiplied_behind_fog`, because that has its fog already. `hidden_sky`, `sky_in_fog` and `added_to_sky` are for whoever draws the sky, and for a mirror image of it | Ours |
| `numbers.wesl` | `by_power` and `shown`: a colour before light is multiplied with it, and the product after that. `to_number` and `to_light`: the curve of a screen | Ours, by claim C36 of [the spec](../../../specs/weather/weather-climate-and-day.md), a `[hypothesis]` |
| `fog.wesl` | `fog_curve`: how the fog grows from its near end to its far one, with the power of the record. A power of 1 is a straight line. `behind`: what is seen through so much of it, mixed in the numbers of a screen and not as light, inside and outside. `added_behind`: the same for light that is added to a picture with fog in it. `fog_of_sky`: how much of it is before the sky, all of it at the horizon and little straight up, as if the fog were 150 metres high. `fog_of_bright_sky`: the same for a sky that is brighter than the fog, which goes down to it over many degrees | Ours, a `[hypothesis]`: the request [`fog-curve`](../../../specs/observations/fog-curve.md). That the sky has fog is a choice of this engine |
| `clouds.wesl` | `from_above`: how much of the light that comes down from clouds reaches a surface. What faces up gets all of it, a wall half and an underside nothing. It comes only as far as the sun does, looked up in twelve spots within a metre and a half, or in three for smoke: so a room under a roof stays as dark as without clouds, and a small shadow gets weak. A side that is turned away from the sun gets nothing of it either, because the map of the sun cannot tell such a wall from a roof | Ours |
| `falloff.wesl` | `lamp_falloff`: how the light of a lamp gets less, by its radius and its exponent | Ours, a `[hypothesis]`: the request `lamp-falloff` |
| `gloss.wesl` | `reflectance_of` and `roughness_of`: how strongly and how widely a surface shines, by the gloss and the exponent of its files | Ours, a `[hypothesis]`: the request [`nif-surface-gloss`](../../../specs/observations/nif-surface-gloss.md) |
| `surface/bumps.wesl` | `way_of`, `along_corners`, `along_pixels` and `in_world`: from the numbers of a texture of directions to a direction in the world, with the directions of the corners or without them | Ours. Which way the numbers go is `[observed]`, claims C18 and C20 of [surfaces](../../../specs/nif/surfaces.md) |
| `roofs.wesl` | `around` and `open_sky`: whether something is above a place | Ours |
| `walls.wesl` | `comes_through`: how much of the light of a lamp comes to a place | Ours |
| `wet.wesl` | `wetted` and `mirrors_the_sky`: what water makes of a surface, and what is seen in it | Ours, after what Lagarde says of wet stone |
| `normals/stored.wesl` | `to_picture` and `from_picture`: a normal as the picture has it, and back | Ours |
| `movement/corners.wesl` | `as_before`: the values of the view with the time and the wind of the last picture. `moved`: how far a pixel came, from its place in the world now and before | Ours |
| `movement/sky.wesl` | The movement of the sky, for a pass of Bevy whose own shader is wrong while the camera turns | Ours |
| `sun/count.wesl`, `sun/seen.wesl` | How much of the sun is seen, and how much of its glare is left | Ours, a `[hypothesis]`: the request [`sun-glare-and-stars`](../../../specs/observations/sun-glare-and-stars.md) |
| `light.wesl` | `lit`: the sun and every lamp that reaches the pixel. Which lamps those are, the shadows, the cone of a spot, the light of the sun and the gloss come from functions of Bevy. That a lamp follows `lamp_falloff`, that it can take light away, and that a white wall close to a white lamp is white are ours. So is what a surface makes of the lights in a weather and in a room of the game: they follow the angle alone, the gloss comes on top, and the light is added by numbers, a `[hypothesis]`: claim C36 of [the spec of the weather](../../../specs/weather/weather-climate-and-day.md) and C33 of [that of rooms](../../../specs/light/rooms-and-lamps.md). `of_lamps_alone` is for a part that adds its light by itself, as the grass does, and `on_a_flake` is what a drop or a flake gives back of the sun. | Both |

An answer to one of the three requests changes one file.

### Colours and light

The games multiply the number of a colour with that of a light and show the product. Here light is multiplied, and that gives the same only when a number becomes light by a plain power. The curve of a screen is none, and it is steeper in the dark. When this engine used it, a grey of 51 in a blue-green shade of 70, 130 and 160 showed 6, 21 and 28 of 255, and the numbers give 14, 26 and 32. So dark things in the shade were too dark, and since shade has less red than blue, they were too blue.

Now a number is a power everywhere where light is multiplied: `light_of_number` of [nvengine-render](../nvengine-render) for the light of a weather, of a room and of a lamp and for the colours of the ground, and `by_power` for what a texture gives. `shown` makes the light of a screen of the product. In white light a colour comes back as it was.

- **Whoever reads a colour from a texture and calls `lit` or `in_place` calls `by_power` once.** Things, people, the ground, grass, trees, water and lit smoke do. A new part that forgets it has things that are lighter in the dark than all others.
- **What has no light on it** does not need it: fire, a beam of light, the sky, the fog, the menus.
- **The colours of the corners of a thing** are multiplied with its texture before that, by Bevy, with the curve of a screen. So a dark corner is still a little darker than in the games: at most by 7 of 255, where both are dark and the light is white. The ground has its corners right.

### What one can see through

The graphics card mixes a part that one can see through with what is in the picture, and that is light. A tenth of white over black is a tenth of the light then, and a screen shows that with 89 of 255 and not with 26. So thin mist over a dark floor was thick, and with every layer more so. The games mix the numbers, `[hypothesis]`: claim C32 of [surfaces](../../../specs/nif/surfaces.md), with the request [`nif-surface-mixture`](../../../specs/observations/nif-surface-mixture.md).

So the picture has numbers while such parts are drawn. One pass turns it before them and one after (`mixture/turn.wesl`), and between the two the graphics card mixes numbers by itself. That is exact for any number of layers, and no material has to know what is behind it. A picture in which nothing is seen through has neither pass.

| A material that | Does this |
| --- | --- |
| is mixed with what is behind it | Calls `mixture::draw(descriptor, key.mesh_key)` at the end of its `specialize`, and gives `mixed(light)` to the picture instead of `light`. The alpha stays as it is |
| is mixed by the factors of its file | Does the same with the mixture `own_light::mixture`, and gives back `hiding(light, alpha)` |
| only adds light of its own, such as fire | Does the same, has the mixture `own_light::ADDED` and gives back `added(light, alpha, values)` |
| copies what is behind it, such as water that bends it | Nothing: it is drawn before the first pass, and gives light |

- **Fire** adds its number in the original look, as in the games `[hypothesis]`: two flames of a half are white together. With `ViewValues::adds_light` it adds its light, so it keeps its colour before a bright sky and a faint beam stays faint before a wall. The picture has numbers all the same then. The mark of the fire in the alpha says how much of a pixel is such light, and the second pass takes that out before it turns the rest. Which of the three colours it has is what came on top of the numbers from before the first pass, which are kept in a picture with a step for each of a screen. Where smoke is before the fire too, its colour is a little nearer to that of the smoke.
- **A lamp or a sign that hides what is behind it** has a mark too, for the colours of the place. In the picture of numbers it has a number like a wall, and glass and smoke before it mix that. So the option for fire changes nothing on it. The numbers from before keep its mark, and only what the mark has grown by since then is fire. With a fire, a sign behind it and smoke before both, a small part of the fire counts as a number.
- **Light in the air** adds its number in each look, whatever `ViewValues::adds_light` says. Its sheets are so faint that with their light they would be a veil: a tenth of white adds 89 of 255 to a black wall as light, and 26 as a number. It has no mark either, because it belongs to the air of the place
- **The alpha of the picture is the mark of what shines by itself and of the light of lamps, and nothing else.** It is 1, and `added` and `mark` of `own_light.wesl` alone add to it. `mark_of_lamps` alone takes from it, a sixty-fourth at most and only with `ViewValues::lamps_have_a_mark`, for the part of the hue of a surface that lamps give it. What hides the light [takes its part of the mark](#what-becomes-of-the-mark). Between the two passes nobody reads it: a mixture that asks for it stops a test (`own_light::reads_the_mark`). The second pass reads it, and after that the colours of the place do. The last of the two gives back what the lamps took. A finished picture has 8 bits, where everything from 1 on is 1, so a screenshot, a picture beside a save and the preview in the settings are whole
- **The heart of a fire** is yellow in both looks. In the original one that comes by itself: the numbers of many flames are more than a screen has, red first and green after it. With light the second pass does the same with the hue and leaves how bright it is. It goes from red to yellow and not beyond, and a flame of another colour keeps its hue. That is a choice of this engine
- **Only a camera with `Hdr` and one sample** has numbers, and in every place of a game the camera has `Hdr`, because the colours of the place need it. With several samples light is mixed as before.
- **What comes after what one can see through**, such as light in dust, is drawn after `IsLightAgain`.
- While the two passes are compiled nothing is drawn that one can see through, or it would be far too bright for some pictures.

## How much of the sun is seen

The backend says in `SunSeen` where the sun is and how wide, or the moon while that one gives the light. Before the scene has a colour, 16 places of that disc are looked up in the depths. From them come two numbers, which stay on the graphics card in `SunBuffer`: the share of the disc that nothing hides, and how much of the glare is left. A leaf hides what it covers. The sky, the glare of the original and the rays around the sun all read the second one.

- **The glare** is 0 when nothing of the disc is seen. Else it goes from `SunSeen::least` to 1 with the share. In the original look the least is 0.25, the number of a setting of both games, and what that does there is a `[hypothesis]`: claim C53 of [the spec](../../../specs/weather/weather-climate-and-day.md). In the enhanced look it is 0.
- **It never jumps.** A number changes by 6 in a second at the most, so a pole that goes past the sun changes the glare by a tenth from one frame to the next at 60 frames in a second. A sun that is new, or somewhere else after hours of waiting, is right at once.
- **At the edges.** What of the disc is below the horizon is hidden. What is outside of the picture is looked up at its edge. With the sun behind the camera both numbers stay as they were.
- **The places** come in pairs on both sides of the middle, so a straight edge through the middle hides half of them whichever way it goes.

It needs the depths of the camera. Clouds have none: those of the original lie over the glare, and the real sky is told by its weather how much comes through.

#### What becomes of the mark

What a thing leaves of the colour behind it, it leaves of the mark. Otherwise light would be taken for a number or a number for light, and a sign behind glass would be dark. These are all ways of mixing in the files of a Tale of Two Wastelands installation, `[observed]` by a count of the factors of all models. A white thing has a colour of 1, and a clear one an alpha of 0.

| Its own factor, and that of what is behind | Parts, systems of particles | What is left of the colour behind it | What is left of the mark | Such as |
| --- | --: | --- | --- | --- |
| alpha, rest of the alpha | 7,737, 1,202 | The rest of the alpha | The same | Smoke, glass, leaves |
| 0, rest of the alpha | 3, 0 | The rest of the alpha | The same | A stain that is black |
| alpha, 1 | 2,916, 596 | All of it | All of it | Fire, and dirty glass with light on it |
| 1, 1 | 371, 9 | All of it | All of it | The same without an alpha |
| colour, 1 | 12, 0 | All of it | All of it | Light in the air |
| 0, colour | 1,207, 0 | Its colour times that of the thing | As much as of the brightest of the three | A painted shadow |
| colour, colour | 3, 0 | The same, and the square of its own colour comes on top | The same | |
| alpha, colour | 4, 0 | Its colour times that of the thing | All of it, because the colour needs the alpha | |
| 1, 0, or none | 4, 91 | Nothing | Nothing | What hides everything and is drawn late |
| colour, 0, and 0, 0 | 2, 0 | Nothing | Nothing | |

What shines by itself, such as fire, adds its own mark on top. A colour of what is behind as the first factor and 0 as the second is another way to write a painted shadow. No file has it, and it is drawn like one. A way that no file has and that does not go by the alpha leaves the mark as it is.

## Who fills it

The backend puts `SceneCamera` on its camera, adds `SeamPlugin`, and writes `ViewValues` before `PartSystems`, and `SunSeen` in every frame. `ViewValues::of` works them out from a frame. In `alone` the app does it.

The sun and the lamps are not among the values, because Bevy has lights of its own, and every shader finds them with the view. The backend makes one light of Bevy with `SceneSun` and one with `SceneLamp` for each lamp of the scene. The exponent of a lamp stands where Bevy has the size of a lamp.

The light of a sky is worked out by the backend, so `ViewValues::of` has none for it. `adds_light` and `soft` belong to settings of other crates, which write them in `PartSystems` of every frame.

## Tests

The unit tests need no graphics card. `tests/part.rs` draws a made-up part through the seam and counts pixels: a lamp of the scene is a square of its colour, in its place and in its size, as seen from the camera of the scene. The shader draws the square without its colour when one of the values of the view is another than the one that the scene has. Then the square is white, and the test compares the light around and the fog on it with numbers that are worked out by hand.

`tests/mixture.rs` puts glass, flames and a lamp before a black, a grey and a white wall, in one and in several layers, and compares each with what its numbers or its light give, within 2 of 255: without `Hdr`, with it, with flames that add light, in a quarter of the picture and with four samples. Then a flame and a sign are behind two panes of each way of mixing in the table above, with four alphas and with smoke before them.

`tests/pictures.rs` shows the normals and the movement on the pane and compares every pixel with what the places of a box and of the camera give: the box turns and is carried, the camera turns and walks, and between that everything rests. It does so with one sample and with four, in the whole picture and in a quarter of it. Then a material moves its corners by the time and the wind.

A part writes its test in the same way: `alone::main` runs one function, which begins with `alone::app` and looks at `alone::picture`. Where there is no graphics driver, the test has the name `all_left_out_because_there_is_no_graphics_driver`.

## Open

- What `can_draw` in `src/alone.rs` asks is what `adapter` of the backend asks too. The backend links this crate now, so one of the two can go.
- Soft edges of the shadow of a lamp need its size, and `lit` reads the exponent of the lamp from there. Who adds them has to find another place for one of the two.
- A part that needs one more value of the view has to ask for it here, so that every part has the same.
