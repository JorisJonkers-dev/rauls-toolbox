# Engine feature map: rendering, second level

Date: 2026-12-24. Status: research note for Task #69. It deepens the capability `rendering` of
[the first level](engine-feature-map-2026-12-15.md). The rows are in `catalogue/nvengine/rendering/`:
12 feature sets with 119 features, 77 of them for the first usable version and 5 of those built in whole or in part on
25 December ([below](#what-is-built-on-25-december-2026)). The world, distant land,
physics and platform are in `engine-map-world-2026-12-24.md` beside this file (Task #70), and rows here name
ids from there.

This note is not a spec. A row says what a player or a mod author would notice, and where that is known
from. What the engine copies is written in a spec before it is built.

## How to read a row

- `status = "missing"`: part of the first usable version, and not built. `partial` and `implemented`: part
  of it too, and a test shows what works. `deferred`: comes later, and the reason says why. A deferred row
  stays in the total of the engine and counts as not built.
- `Built:` what works and `Missing:` what does not, in a row that is partial. `evidence` names the tests that
  show it.
- `Original:` what the game does, with a tag and a source. Where only a source stands there, the title
  itself says what the game does. `[hypothesis]` names the observation that would settle it.
- `RTX:` what New Vegas RTX does differently. A row without it: the public pages say nothing about it.
- `Bevy:`, `Rapier:`, `OpenMW:`, `NUMOS:` what public documentation says these projects have. `Ours:` how
  this project does it. A row that adds something to the original has `origin = "ours"`.
- `Needs:` ids of rows that have to exist first, tickets, and in words the parts of other capabilities.
  No row of the first version needs a deferred one, and there is no circle.
- "Foundations" are the shared readers of files (`nvdata`). The engine never reads a format itself.

## What is built on 25 December 2026

Compared with `main` on that day. A row counts as built when a test shows it. A player can use none of this
yet: the program of the engine starts no game, and what draws is an example with a made-up world.

| Row | State | Shown by |
| --- | --- | --- |
| `rendering.scene.frame_drawing` | partial | The picture of a made-up world, before and after a box moves |
| `rendering.scene.static_meshes` | partial | The same picture: each model is where its plugin puts it |
| `rendering.scene.missing_assets` | implemented | A cube in the picture for a model that is not there, and tests of the report |
| `rendering.materials.colour_and_shape_maps` | partial | The colours in the same picture. Normal and gloss maps are not used |
| `rendering.materials.transparency` | partial | A fence with holes, through which the ground is seen |

The test of the picture needs a graphics driver. In CI it draws on Windows and macOS and leaves itself out on Linux,
whose machines have no driver. So what only this test shows cannot be proven on all three systems there.

Begun, and not counted because no test shows the row: colours stored in a model are handed to the renderer
(`rendering.materials.vertex_colours`), shapes without light are drawn without their fade
(`rendering.effects.glowing_shapes`), and there is a sun and a light from the sky with fixed numbers
(`rendering.lighting.sunlight`, `ambient_light`). The reader of the land (`nvdata-land`) and the places of sun, moon
and stars (`nvsim-almanac`) are there, and nothing draws them.

Being built in tickets that are open: the ground (#422), skins and skeletons (#456), and a sky that is the real one for
a date and a place, with its light and shadows (#446, #451). The rows of `rendering.sky` say what the original does.

## What the first usable version is

A person can walk through the whole game, outdoors and indoors, by day and night, talk and fight, and
sees what the original shows, without new effects. Some things that the original has come later on purpose:
reflections of objects and what bends in water, soft edges of shadows and the shade under trees, lightning, depth
of field, gore, and the wind in plants. None of them stands in the way of playing. The rows are the full list: each
`deferred` one says why.

Everything the original does not have starts switched off, ray tracing included ([PLAN.md](../PLAN.md)
8.7).

## Order of work

Counted from the `Needs` of the rows; a step can start when the step before it works.

1. The thin line, which is done: one placed object reaches a digest, without a graphics card.
2. `rendering.scene.frame_drawing` and `static_meshes` with `rendering.materials.colour_and_shape_maps`,
   on one graphics system. Begun with the first picture (#410): models at rest, with their colours.
3. Light and air, which can be built side by side: `rendering.lighting.sunlight`, `ambient_light`,
   `room_light` and `lamps`; `rendering.sky.sky_colours` and `distance_fog`; `rendering.land`;
   `rendering.water.surface`.
4. People: `skinned_meshes`, `first_person_view`, `skin_hair_eyes`, `faces`, `actor_shadows`. Needs the
   poses of the Animation capability.
5. Culling by rooms, boxes and planes. It changes no picture, so it can wait until a crowded place is too
   slow, but the levels of the game were built for it.
6. Things that happen: particles, shots, explosions, impacts, marks, weather that changes, effects on the
   whole picture. Needs `physics.queries` and `physics.projectiles`.
7. Settings and speed, measured on every graphics system.
8. The deferred rows. `sun_shadows` first, then ray tracing.

## How it is tested without game files

- **Digest (T2, no graphics card).** `DigestBackend` turns the scene of a frame into a hash. A test
  changes one thing and expects a different hash, or none. Most rows are tested here: which objects are
  drawn, with which material, which lamps, which colours of the sky at which hour.
- **Values (T0).** Colours by time of day, fog by distance, the flicker of a lamp and the choice of the
  weather are pure functions. A unit test compares them with numbers worked out by hand.
- **Golden pictures (T4, one per graphics system).** Self-made scenes from `nvdev-synth` and
  `nvdata-testkit`: coloured boxes, a ramp, a ball with a normal map, a lamp in a room, a pool, a person
  made of boxes with six bones. No model, texture or name comes from the game.
- **Points in a picture.** Where a number can be worked out, the test reads a point and compares it: the
  middle of a lit wall, a shadow, the shore of the pool. This survives a new driver better than a whole
  picture.
- **Side by side with the original (T3, owner's machine only).** For the look. Pictures stay in the private
  store; only a score leaves it.

Scenes that several sets share, all made by code from a seed:

| Scene | Holds | Used by |
| --- | --- | --- |
| Box room | one room, one door, one lamp | scene, lighting, shadows |
| Row of rooms | ten rooms with portals between them | scene |
| Lamp field | 1 to 1,000 lamps over a floor | lighting |
| Material wall | one tile for each kind of surface | materials, decals |
| Day in a minute | open land, a pole, a pool, the sky from hour 0 to 24 | sky, water, land, screen |
| Crowd | 100 people of boxes, walking | scene, shadows |
| Crowded cell | 20,000 placed objects of 500 models | speed |

## Which numbers count as good

These are our own aims, not facts about the game. They are provisional until the owner agrees and the first
bench has run. Speed is measured by `bench_run` (median of five passes, with the noise of the machine), on
the self-made scenes first and on the owner's game later. A release may not be slower than the last one
([PLAN.md](../PLAN.md) section 10).

Two kinds of computer: **middle** is six cores from 2020 or later, 16 GB of memory, an SSD and a graphics
card with 8 GB; **small** is a hand-held with a built-in graphics chip and 16 GB for both.

| What | Middle, 1920 × 1080 | Small, 1280 × 800 |
| --- | --- | --- |
| Frame time, half of all frames | at most 8.3 ms | at most 16.6 ms |
| Frame time, 99 of 100 frames | at most 12 ms | at most 25 ms |
| Longest frame on a ten-minute walk | 33 ms | 50 ms |
| Work of the main thread for drawing, crowded cell | at most 4 ms | at most 8 ms |
| Memory of the graphics card, textures of the game's size | at most 3 GB | at most 2 GB |
| Longest frame when an effect is seen for the first time | 33 ms | 50 ms |

The times in the sets below are for the graphics card of the middle computer. Together they are 8.1 ms, so a
frame that holds everything at once still meets the aim.

| Picture | Good |
| --- | --- |
| Same build twice, same card | no difference at all |
| Golden picture on the same graphics system | SSIM at least 0.98 and a mean error of at most 2 of 255 |
| Between two graphics systems | SSIM at least 0.95 |

What others measured, as a check that the aims are possible (their numbers, their scenes, their machines):

- Bevy 0.16: a large game scene fell from 33.6 to 10.2 ms with drawing led by the graphics card, on a
  mobile RTX 4090 with Vulkan.
- Bevy 0.19: a city of 55,000 objects took 11.8 ms standing still and 16.2 ms with all of it moving.
- No RTX project publishes frame rates on the pages that were read, so ray tracing has no aim yet. The first
  traced version sets one from its own measurements.

## The feature sets

"Bevy gives" is what version 0.20 documents. All of it still needs the mirror, the settings and the tests.

### Scene and visibility (`rendering.scene`)

- **First:** objects, people, the weapon in hand, culling by view, rooms, boxes and planes, see-through
  things in the right order, a stand-in for missing files.
- **Later:** culling without the author's help, the picture for the local map, scopes with a real view.
- **Test:** digest of the row of rooms: with one door shut the rooms behind it are gone from the scene, and
  no visible object is ever missing. The large-world test moves the box room to three far corners and
  expects the same picture.
- **Good when:** the crowded cell costs the graphics card at most 2 ms and the main thread 0.5 ms for culling, and nothing
  visible is ever hidden.
- **Bevy gives:** drawing led by the graphics card (complete on Vulkan, less on the other two), culling by
  view, bones. **Not:** rooms, portals and author's planes; these are ours.

### Materials (`rendering.materials`)

- **First:** the maps of a texture set, blending and cut-outs, stored colours, glow, glow from outside,
  reflections from a surrounding map, skin, hair, eyes and faces, textures that move.
- **Later:** depth from height maps, bent pictures, materials by mods, physically based shading.
- **Test:** the material wall, one golden picture for each tile; a unit test for each flag that changes the
  chosen shader.
- **Good when:** every kind of surface that the self-made models can hold has a tile and a picture, and the
  number of shader versions is counted and bounded.
- **Bevy gives:** a physically based material and custom ones. The original shading is a custom material:
  gloss and a mask are not roughness and metal.

### Lighting (`rendering.lighting`)

- **First:** sun, ambient light, room light with templates, lamps, spotlights, flicker, lamps that take
  light away, moving lights, the hand light, and the amount of light at a point for the rules.
- **Later:** light from the moon, dark corners, shafts of light.
- **Test:** points in the box room against numbers worked out by hand. The amount of light at a point is a
  T0 test without a graphics card, since sneaking depends on it.
- **Good when:** 1,000 lamps in the lamp field, 100 of them in view, cost at most 1.2 ms, and no lamp switches off because another one came near.
- **Bevy gives:** a sun, lamps, spotlights, sorting of lamps by place. **Not:** lamps that take light away.

### Shadows (`rendering.shadows`)

- **First:** shadows of people from the main light, faded by distance, with a limit.
- **Later:** soft edges, the shade of trees, shadows of the world from the sun, shadows from lamps.
- **Test:** the crowd at a low sun: a point beside each person is dark, a point on the other side is not.
- **Good when:** the crowd costs at most 0.8 ms. Sun shadows, once switched on, may add 2 ms.
- **Bevy gives:** shadow maps for the sun in steps, for lamps and spotlights, and soft edges as an
  experiment. Nothing has to be built from the ground up.

### Sky and weather (`rendering.sky`)

- **First:** colours by weather and hour, sun, moon and stars, four layers of clouds, choice and change of
  the weather, also by scripts, rain and snow, fog, glare.
- **Later:** lightning, dry places under a roof, a modern sky.
- **Test:** T0 for the colour at any minute between two hours; the same seed gives the same weather on every
  machine; the day in a minute as 24 small pictures.
- **Good when:** the sky costs at most 0.3 ms and no colour jumps by more than 2 of 255 between two frames
  of the change of a weather.
- **Bevy gives:** a physically based atmosphere, fog and a sun disk. **Not:** a sky from the colours of the
  original, weather, cloud layers, rain. The atmosphere is for the modern sky only.

### Water (`rendering.water`)

- **First:** a surface at the right height, pools placed as objects, waves, colour by depth and angle, the sky in it, the view below.
- **Later:** objects in the reflection, bent light, rings.
- **Test:** the pool: the colour at three depths, the horizon in the reflection, the view from below.
- **Good when:** a view that is half water costs at most 0.8 ms.
- **Bevy gives:** reflections in screen space. **Not:** water.

### Land and plants nearby (`rendering.land`)

- **First:** land with blended textures, hidden quarters, grass, trees.
- **Later:** wind in plants.
- **Test:** a hill with four textures: points in the middle and at the edge of each quarter; no gap between
  two cells of different heights; the same seed grows the same grass.
- **Good when:** 25 cells of land cost at most 0.6 ms and 100,000 blades of grass at most 0.7 ms.
- **Bevy gives:** nothing for land or grass. Drawing of many equal shapes helps.
- **Blocked:** trees can be in files of a tree program that no public page describes. Until the data files
  show how many trees need them, the flat picture of the tree stands in.

### Particles and effects (`rendering.effects`)

- **First:** particle systems, glowing shapes, shots, explosions, impacts, splashes, effects on bodies.
- **Later:** soft particles, casings, gore, small effects attached to models, effects by mods.
- **Test:** a particle system is a function of its seed and its age, so its number of particles and their
  box are T0 tests; one golden picture at a fixed age.
- **Good when:** 20,000 particles in view cost at most 0.8 ms, and a fight of ten people drops no frame below
  the aim.
- **Bevy gives:** its documentation names no particle system. Whether an outside crate fits is a dependency question
  for the owner.

### Marks on surfaces (`rendering.decals`)

- **First:** marks of shots, marks inside models, a limit.
- **Later:** blood, marks that stay on moving things.
- **Test:** a mark on each side of a box: visible on the side that was hit, on no other; the oldest is gone
  after the limit.
- **Good when:** 1,000 marks in view cost at most 0.3 ms.
- **Bevy gives:** marks as boxes and as flat shapes. At the time of version 0.16 the first kind did not work
  on Metal, so this is checked on every system first.

### Effects on the whole picture (`rendering.screen`)

- **First:** eyes that adapt, bloom, colours by place, timed effects, the highlight of V.A.T.S.
- **Later:** depth of field, motion blur, modern tones.
- **Test:** a grey picture of a known brightness in, a number out; a timed effect at three moments.
- **Good when:** all of them together cost at most 0.6 ms.
- **Bevy gives:** adapting, bloom, colour grading, depth of field, motion blur, several tone curves. The
  curve of the original has to be found by measuring.

### Graphics settings (`rendering.settings`)

- **First:** everything new is off, screen and window, wide screens, presets, distances, smooth edges.
- **Later:** drawing at a lower resolution.
- **Test:** a list of all settings: each new one is off in a fresh configuration; each preset changes the
  digest; no setting changes the state of the rules.
- **Good when:** a change is visible within one second and needs no restart.
- **Bevy gives:** windows, several kinds of smoothing, DLSS on RTX cards under Windows and Linux.

### Ray tracing (`rendering.ray_tracing`)

- **First:** nothing. The set is optional and comes after the normal picture.
- **First traced version:** the backend for RTX Remix on Windows, an honest refusal elsewhere, traced
  lamps, people and textures, menus and effects on top.
- **Later:** scopes, quality steps, and a way without RTX Remix.
- **Test:** the list of calls that the backend would make is compared in T2 with the scene, against a
  stand-in for the runtime, on every system. A picture needs a card and runs on the owner's machine.
- **Good when:** the traced and the normal picture show the same objects, lamps and hour. A speed aim follows
  the first measurement.
- **Bevy gives:** its own ray tracing as an experiment: it needs an RTX card for a clean picture and does not
  light from lamps yet. So it does not replace the plan with RTX Remix today.

## What the RTX projects do

Read: public pages only. No source file of any of them was opened.

**New Vegas RTX** (MIT). It sends the world to a path tracer through the interface of RTX Remix instead of
catching draw calls: objects, land, distant land, water, plants, particles, people with their bones. Lamps,
sun, moon and weather come from the game. HUD, menus and some draws stay on the normal path. It switches off
what a path tracer replaces: shadow maps, the HDR of the game, edge smoothing, depth of field, reflections in
water. It needs one version of the program, a script extender, its own build of the runtime and an RTX card,
and does not work with other tools that change the graphics.

What it had to repair after its first release says what an engine must get right from the start: lamps inside
their fixtures, rooms that darken by day, the size of the sun, the colour grading of places, land blends,
effects on the whole picture.

Its page `fnv-api-only.md` was not opened, because it may name parts of the game's program. The summary in
[PLAN.md](../PLAN.md) 8.7 was used.

**RTX Remix runtime** (dxvk-remix, Zlib). Takes meshes of triangles, many copies of a mesh, solid and
see-through materials, lamps as balls, spots, rectangles, disks, tubes, a sun and a sky, a camera, and its own
options. 64-bit and Windows only. A lamp cannot be changed; it is removed and made again. The page does not
describe bones, although New Vegas RTX uses them through its own build of the runtime. The interface may
change, and a program and a runtime of different versions may not fit.

**NUMOS** (Apache-2.0). A sky with a physically based atmosphere, volumetric clouds, cloud shadows, haze,
weather presets, stars and moon. Its reference is Vulkan 1.3. It publishes no speed numbers. It stays a
reference for `rendering.sky.modern_sky`.

**Fallout 4 RTX.** By the same author as New Vegas RTX, who also uses the name sparkles. No public repository
was found, so there is no licence and nothing to use. It is in early access for paying supporters. Known from
the press only: the hard part is turning the materials of the game into physically based ones. The
repository FO4-Remix has no licence and was not opened.

## Open questions, by what they block

Each is a `[hypothesis]` in a row, together with the observation that settles it. The first five are worth an
observation request before the code is written. Questions that only a row for later has are left out here.

| Question | Blocks |
| --- | --- |
| Which kinds of file the tree records name, and how many trees need the undescribed one | `rendering.land.trees` |
| How the field of view follows a wide screen | `rendering.settings.wide_screens` |
| How the textures of a face are blended | `rendering.materials.faces` |
| What the original shows for a missing model | `rendering.scene.missing_assets` |
| Which mark goes first at the limit | `rendering.decals.mark_limit` |
| Whether shaking grows with the distance from the middle of the world | `rendering.scene.large_coordinates` |
| Whether a lamp with the shadow flag casts one | `rendering.shadows.lamp_shadows` |
| Whether rain stops under a roof | `rendering.sky.rain_shelter` |

## Where the first level went

Every id of the first level still leads somewhere: it is an alias of the row that carries it on.

| First level (`rendering.features.…`) | Now |
| --- | --- |
| frame_drawing, static_meshes | `rendering.scene`, same names |
| lighting | the set `rendering.lighting`, and `rendering.shadows`; alias on `sunlight` |
| sky_weather | the set `rendering.sky`; alias on `sky_colours` |
| water | the set `rendering.water`; alias on `surface` |
| effects | `rendering.effects`, `rendering.decals`, `rendering.screen`; alias on `particles` |
| graphics_settings | `rendering.settings.additions_off` |
| raytraced_backend | `rendering.ray_tracing.remix_backend` |

## Sources

Pages of the wiki, the guides and the forum were read as copies in the private archive, saved on 2026-11-21
(see [source-archive.md](../source-archive.md)). The others were read on 2026-12-24. Nothing is quoted. Every page of the
wiki and every claim of `specs/` that a row names was looked up again on 2026-12-25.

| Name in the rows | Address |
| --- | --- |
| GECK Wiki, *page* | `https://geckwiki.com/index.php?title=<page>` |
| NVIDIA tweak guide | https://www.nvidia.com/en-us/geforce/news/new-vegas-tweak-guide/ |
| Modding Linked performance guide | https://performance.moddinglinked.com/falloutnv.html |
| Viva New Vegas, bugfix and visuals | https://vivanewvegas.moddinglinked.com/bugfix.html, https://vivanewvegas.moddinglinked.com/visuals.html |
| Wasteland Survival Guide | https://wastelandsurvivalguide.github.io/docs/ambience |
| fopdoc, *record* (description of the plugin format) | `https://github.com/TES5Edit/fopdoc/blob/master/Fallout3/Records/<record>.md` |
| record layout *record* | `crates/nvdata-records/layouts/fnv/<record>.json`, which names its own sources |
| NifTools nif.xml (description of the model format) | https://github.com/niftools/nifxml |
| New Vegas RTX README and releases | https://github.com/Kim2091/New-Vegas-RTX |
| dxvk-remix README and SDK page | https://github.com/NVIDIAGameWorks/dxvk-remix |
| NUMOS README | https://github.com/Kim2091/numos-sky |
| Press article on the presets | https://wccftech.com/fallout-new-vegas-rtx-path-tracing-performance-fallout-4-rtx/ |
| Press interview on Fallout 4 RTX | https://wccftech.com/fallout-4-new-vegas-rtx-remix-modder-interview-kim2091/ |
| Bevy documentation and notes | https://docs.rs/bevy/0.20.1, `https://bevy.org/news/bevy-0-<version>/` |
| wgpu documentation | https://docs.rs/wgpu |
| OpenMW documentation | https://openmw.readthedocs.io/en/latest/reference/modding/settings/water.html |

The fopdoc pages describe Fallout 3. Every field that a row takes from them was looked up in the layouts for New
Vegas in this repository and is there too.
