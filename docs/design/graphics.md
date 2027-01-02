# A very good-looking picture

Status: draft for the owner's review, 2026-12-26, Task #596. The decisions D1 to D42, S1 to S11 and
P1 to P39 hold here, and so do P40 to P46 of `existing-mods.md` (Task #597). P47 to P53 are
new, provisional, and stand [below](#provisional-choices) until the [README](README.md#decisions)
has them. A type or a crate marked `today` exists in the code;
every other name is a proposal. A number that is called an aim is a choice of this engine: it is not
measured, and it says nothing about the original games.

The owner said on 2026-12-26 that the game shall be very pretty: anisotropic filtering, bloom, god
rays, proper light sources and more, and that the graphics mods that exist shall work.
[original-places.md](original-places.md) says how a place is drawn as its files have it, and
`existing-mods.md` (Task #597) what mods need. This page says what comes **on top**: every
graphical feature that a player would name, what of it is there, which package brings it, what it
costs, and in which order. The wishes are [the owner's list of 26 December](../research/graphics-of-others-2026-12-26.md)
and [what the owner's fork has today](../research/graphics-of-others-2026-12-26.md#what-the-owners-fork-has-today).

## The rules

1. **The original look stays whole.** What the files say is drawn as they say it, by the groups V0
   to V14. Nothing on this page changes a number of a record or replaces a part of that work.
2. **Two looks, chosen in one step.** `Original` is what the files give. `Enhanced` is the same
   place with a named set of additions. Whatever compares a picture with the original game, or with
   an earlier picture, runs with `Original`, as it runs with the real sky off (ADR 0059).
3. **An addition still starts off by itself** ([PLAN.md](../PLAN.md) 8.7). A look is a table that
   says which additions are on; the settings check of `today` holds for every single one. A line of the
   table comes together with its setting, from the package that declares it, so a look never names a setting that is not there yet.
4. **Every effect has a switch and a strength.** A single change of the player stays when the look
   or the preset changes. Blur of motion, depth of field, grain and the faults of a lens can each be
   off in every look.
5. **Nothing here counts in the game** (D1). No setting of the picture changes what a script, a
   rule, a save or another player can find out. Each player has their own look.
6. **No shader, no file and no number of a game or of a mod is read for an effect**
   ([LEGAL.md](../../LEGAL.md), rules 1, 2 and 9). An effect is built from Bevy and from public
   papers, and a piece that is copied from a free kit gets a ledger entry.
7. **A place always appears.** A card that lacks what an effect needs gets the picture without it,
   and the settings page shows the effect as not available (`RenderCaps`, `today`).
8. **A cost is an aim until a bench has measured it.** Each package measures its rows on the
   made-up scenes and says in its pull request when an aim is missed. Then the preset changes, not
   the budget of a frame.

## The two looks and the four presets

The names of the settings are those that players know from other games, on the screen and in the file: the owner asked for
that on 2026-12-26. All of them stand on the page Graphics and begin with `graphics.`; the key that compares
the two looks stands with the other keys, as `input.bind.graphics.toggle-style`.

`graphics.style` chooses what is drawn, `graphics.preset` how fine. They are two settings, so that a
weak machine can have the enhanced look at a low cost and a strong one the original look at its
finest.

| | `Original` | `Enhanced` |
| --- | --- | --- |
| What is drawn | Everything that the records and files of the game say, and nothing else | The same, and the additions of the table below |
| Sharpness | Textures at a slant and smooth edges as the player sets them: both are settings of the original | 16 steps for textures, smooth edges over time, a light sharpening |
| Light | The light of the place, its lamps, the shadows that its records mark | Shadows from the nearest lamps too, shade in corners and at contact, glow that lights, the light of the sky on every wall, starlight, lamps that light from far away |
| Air | The fog and the clouds of the weather | God rays, light in dust and fog, later fog with height and shadows of clouds |
| Surfaces | Colour, normal and gloss as the files have them | Roughness and metal worked out from them, reflections, finer skin, hair and eyes |
| The eye | The image space of the place, with the glow and the adapting of its numbers | The same numbers, with a finer glow and tones that keep colour in bright light |
| Compared with the original | always in this look | never |

| Step of `Enhanced` | Low | Medium | High | Ultra |
| --- | --- | --- | --- | --- |
| Steps for textures | 4 | 8 | 16 | 16 |
| Smooth edges | by filter, fast | by filter, fine | over time | over time |
| Inner picture | 67 %, scaled up | 77 %, scaled up | 100 % | 100 % |
| Glow, adapting, tones | on | on | on | on |
| God rays | on the screen | on the screen | and light in fog, 32 steps | 64 steps |
| Shade in corners | off | low | low | highest |
| Shade at contact | off | off | on | on |
| Lamps with a shadow | 0 | 2 | 4 | 8 |
| Light of lamps ends on walls | on | on | on | on |
| Shadows of the sun | 2 steps, 1024 | 3 steps, the far one at half | 3 steps, 2048 | 4 steps, soft edges |
| Glow that lights, sky on walls | sky only | both | both | both |
| Reflections | off | off | on the screen | on the screen; in water by #657 |
| Aim, card of the middle class at 1920 by 1080 | 8.3 ms | 8.3 ms | 13.3 ms | 16.6 ms |
| Aim, small machine at 1280 by 800 | 16.6 ms | not meant | not meant | not meant |

`High` gives the shade in corners `low` rather than `high`, because it is the step a new installation starts at and `high`
costs 0.37 to 0.50 ms there on a Radeon RX 7900 XTX at 1920 by 1080 in the crowded cell, two runs, against 0.17 ms for
`low`: the default stays below the quarter of a millisecond that #608 asks only with `low`.

The steps of `Original` are those of [original-places.md](original-places.md#limits): its table is
the budget of this look, and its presets take things away in the order that the page gives.

**The budget of `Enhanced` is its own.** The frame of the original look is full: 8.3 ms with 0.1
kept free. So `High` has an aim of 13.3 ms for half of all frames on the card of the middle class,
which is 75 pictures in a second, and the additions together may take 5.0 ms. `Low` and `Medium` stay
at 8.3 ms by drawing fewer pixels: at 77 % of each side the card fills six tenths of them, which
frees about 2 ms of the rows that grow with the pixels. The smaller picture comes into the two presets with
G8, which scales it up well; until then they draw all pixels. All of this is an aim (rule 8).

**Shadows of the sun and the moon need a sky with one of the two**: the real one, which is on from the start (ADR 0059), or that of
the game. The plain sky of a made-up world has none. Light in fog and god rays need the real sky.

## Where each part joins the frame

```mermaid
flowchart LR
  SCENE[SceneFrame today] --> BACK[nvengine-render-wgpu today: ground, models, people, sky, lamps, shadows]
  SCENE --> SCREEN
  LOOKS[nvengine-looks: the two looks and the presets as one table] --> SET[Settings today]
  SET --> BACK & SCREEN & PARTS
  SEAM[nvengine-wgpu-seam today: the camera, what it must give, the values of a view] --> SCREEN & PARTS
  subgraph SCREEN[nvengine-wgpu-screen: one folder for each package]
    direction TB
    SHADE[shade: corners, contact] --> AIR[air: light in fog, god rays]
    AIR --> TIME[over_time: smoothing, upscaling]
    TIME --> EYE[eye: adapting, glow, tones]
    EYE --> IMGS[image_space: the sums of V4]
    IMGS --> LENS[lens: focus, motion, grain, flares]
    LENS --> SHARP[sharp: edges by filter, sharpening, the inner picture]
  end
  PARTS[The parts of V5, V6, V8b, V9: far land, water, particles, plants] --> SCREEN
  PLACES[nvengine-places: glow, shade: which lamps light and throw shadows] --> SCENE
  SHARP --> UI[Menus and the display, at the size of the window]
```

The order inside the box is the order in which a frame is worked on. It is ours where the passes
are ours; the order of Bevy's own passes is Bevy's, and the first package reads it from the
documentation of the version in use.

| Crate | Role | Holds for this page | State |
| --- | --- | --- | --- |
| `nvengine-looks` | `domain` | The two looks and the four presets as one table of data: for each, the value of every setting that it sets. No Bevy renderer | new |
| `nvengine-wgpu-screen` | `adapter` | What is added through the camera: one folder for each package, found by the build, as in `nvengine-places`. [original-places.md](original-places.md#parts) names the crate for V4 | new; it has its area `today` |
| `nvengine-wgpu-seam` | `adapter` | The mark of the camera, the depths, colours brighter than white, the normals and the movement of a picture, and a mark on the sun and on each lamp | `today` |
| `nvengine-places` | `adapter` | Two folders: `glow/`, which makes lamps of shapes that glow, and `shade/`, which chooses the lamps that throw a shadow. Plain data, no renderer | grows |
| `nvengine-render-wgpu` | `adapter` | Two folders in the queue of the backend: `shadows/` and `surface/fine/` | grows |

**No two packages change the same file.** A package has its own folder in the screen crate, and
its own file of rows in the catalogue. Where a row that it finishes is in a file of another group
(`lighting.toml`, `materials.toml`), the row moves in a change of at most 25 lines after that group
has landed.

**Where original-places.md has to change**, in the same pull request as this page or right after:

| Place there | Change |
| --- | --- |
| Rule 6 | An addition starts off by itself; the look `Enhanced` puts a named set on at once (rule 3 here) |
| Parts, and "After V0 only V1 edits the seam" | Then package G5 once: the normals, the movement, the marks |
| The row of `nvengine-wgpu-screen`, and V4 | The crate is made by G1. V4 keeps its forms, its mirror and its pass of plain sums, in the folder `image_space/`. Adapting, glow and depth of field are built by G3 and G9 and take the numbers of V4 from `ScreenState` |
| "Not used at first" under what Bevy gives | Fog with volume, dark corners, shadows of contact and shadows from lamps are packages G4, G6 and G7 |
| Limits | Its table is the budget of the look `Original`. That of `Enhanced` is here |
| Files that several want, the backend | The queue is #504, #556, V1, then G7, V3, V10, then G10 and G11. Each of the G adds one folder and one line where the plugin lists its systems |
| P38 | Stays: a shadow from a lamp without the mark is an addition. `Enhanced` puts it on for a number of lamps |

## Every feature

The column **Original** repeats in a few words what the notes of the catalogue row say; the tag and
the source are there. A dash means that no page that was read names such a thing, which is no
claim that the original lacks it. **Aim** is the time on the card of the middle class at 1920 by
1080 in the step `High`. **In `Original`** says what the original look shows of it. A mod can always
change the records and files that a row reads; the last column says what it can say beyond that,
as values with a type and a range (D40, package E10 of existing-mods.md).

### Sharpness

| What a player sees | Row | Original | Built | Package | Aim | Setting and steps | In `Original` | A mod can say |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Textures sharp at a slant | `sharpness.anisotropic_filtering` | up to 15 steps | the ground, 8 steps, fixed | G2 | 0.1 ms | `graphics.anisotropic-filtering`: 1, 2, 4, 8, 16 | the player's steps | nothing |
| Smooth edges by several samples | `settings.sharp_edges` | 2, 4 or 8 samples | off, fixed | G2 | 0.6 ms at 4 | `graphics.anti-aliasing`: off, 2, 4, 8, filter-fast, filter-fine, over-time | the player's choice | nothing |
| Smooth edges by a filter | `sharpness.edges_by_filter` | — | no | G2 | 0.3 ms | the same setting | off | nothing |
| Smooth fences, leaves and hair | `sharpness.smooth_cut_outs` | a choice of its own | no | G2 | with the samples | on with several samples | with the samples | nothing |
| Smooth in motion | `upscaling.edges_over_time` | — | no | G8 | 0.4 ms | the same setting | off | nothing |
| Sharpening | `sharpness.sharpening` | — | no | G2 | 0.1 ms | `graphics.sharpening`: 0 to 100 | 0 | a strength |
| A smaller inner picture | `settings.scaled_picture` | — | no | G2 | saves time | `graphics.render-scale`: 50 to 100 % | 100 % | nothing |
| Upscaling on every card | `upscaling.upscaling_any_card` | — | no | G8 | 0.5 ms | `graphics.upscaling`: plain, fine | plain | nothing |
| AMD's free upscaler, FSR 3.1 | `upscaling.fsr_any_card` | — | no | #688, after G8 | saves time | `graphics.upscaling`: FSR, three steps | off | nothing |
| Only the seen sizes of a texture on the card | `memory.seen_sizes` | — | no | #686 | saves memory | `graphics.texture-memory` | on | nothing |
| The upscaler of the card's maker | `upscaling.upscaling_by_maker` | — | no | none: P50 | | `graphics.upscaling`: maker | off | nothing |
| Frames in between | `upscaling.made_up_frames` | — | no | none | | | off | nothing |
| A larger inner picture | `sharpness.finer_picture` | — | no | none | | `graphics.render-scale` above 100 % | 100 % | nothing |
| Sharp menus | `sharpness.sharp_interface` | — | no | G2 | 0 | always | always | nothing |

### Light

| What a player sees | Row | Original | Built | Package | Aim | Setting and steps | In `Original` | A mod can say |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Sun, moon, the light of a room | `lighting.sunlight`, `moonlight`, `room_light`, `ambient_light` | the light at night came from where the sun is | sun and moon under the real sky, in the light of the weather by day | #577, #592, #748, V3 | in the frame | none | as the files say | records |
| Shading as in the real world | `lighting.sunlight` | numbers of the screen are added, so a side that the sun grazes is dark | #748 | #748 | in the frame | `graphics.natural-shading` | off | nothing |
| Soft light under a grey sky | `sky.clouds` | the same hard shadows under every sky `[hypothesis]` | #755 | V3 | twelve looks into the map of the sun for each pixel, under clouds only | `graphics.soft-light-under-clouds` | off | nothing |
| Lamps as true sources: colour, radius, fade, flicker | `lighting.lamps`, `spotlights`, `flicker_and_pulse`, `negative_lamps` | as the record says | no | #577, #592 | in the frame | `graphics.light-distance` | all | records |
| Many lamps on one surface | `lighting.many_lamps` | the land took 3 | no | #592 | in the frame | none | all of them, as a correction | nothing |
| Shadows of the sun and the moon | `shadows.sun_shadows`, `shadow_steps` | none of the world | 3 steps to 150 m | G7 for the steps | 1.1 ms in the frame | `graphics.shadow-quality`: off, low, medium, high, for 2, 3 and 4 steps | on with the real sky | nothing |
| Shadows from lamps | `shadows.lamp_shadows` | a mark on a spot | no | #592 for the mark, G7 for more | 0.2 ms a lamp | `graphics.local-light-shadows`: 0 to 8 | only the marked ones | nothing |
| The light of a lamp ends on walls | `shadows.lamps_and_walls` | no, light goes through everything | no | #783 | in the frame | `graphics.lamp-shadows` | off | the solid shapes |
| Soft edges of shadows | `shadows.soft_edges` | a setting | plain | G7 | 0.2 ms | `graphics.soft-shadows`: plain, soft, by distance | plain | nothing |
| Shade in corners | `lighting.ambient_occlusion` | — | no | G6 | 0.6 ms | `graphics.ambient-occlusion`: off, low, high, highest | off | a strength, a radius |
| Shade at contact | `shade.contact_shadows` | — | no | G6 | 0.3 ms | `graphics.contact-shadows` | off | a length |
| Glow that lights | `light_around.glow_that_lights` | — | no | G12 | with the lamps | `graphics.emissive-lighting` | off | a strength |
| The sky on every wall | `light_around.lit_by_the_sky` | — | no | G12 | 0.2 ms | `graphics.sky-lighting` | off | nothing |
| Starlight | `light_around.starlight` | — | no | G12 | with the sky | `graphics.starlight`: 0 to 100 | 0 | a strength |
| Shade that stays readable | `light_around.balanced_fill` | an even light from all sides (`lighting.ambient_light`) | no | G12 | 0 | follows the sky light and the shade in corners | the even light as the files say | nothing |
| Lamps and signs that light from far away | `light_around.lamps_from_afar` | — | no | #592 for the setting, G12 for the soft coming in | in the frame | `graphics.light-distance` | the distance of the files | nothing |
| Light from surfaces around | `light_around.light_from_around` | — | no | none: P52 | 1.2 ms | `graphics.global-illumination` | off | a strength |
| Light in dust, and god rays | below, under Air | | | | | | | |

### Surfaces

| What a player sees | Row | Original | Built | Package | Aim | Setting and steps | In `Original` | A mod can say |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Normal, gloss, glow, the mirror of the surroundings | `materials.colour_and_shape_maps`, `glow`, `environment_maps` | maps and a mask | read, colours drawn | #556 | in the frame | none | all | files |
| Height | `materials.parallax` | two flags | read | E11 of existing-mods.md | 0.3 ms | `graphics.parallax-mapping` | off, on with a mod for it (P45) | a height map |
| Roughness and metal | `materials.physically_based`, `fine_surfaces.roughness_from_gloss` | colour and gloss only | no | G10 | 0.3 ms | `graphics.enhanced-materials` | off | a material as data |
| Reflections of what is around | `fine_surfaces.live_reflections` | a fixed picture | no | G10 | 0.8 ms | `graphics.reflections`: off, screen | the fixed picture | nothing |
| Glass | `fine_surfaces.glass`, `materials.refraction` | a shape can bend what is behind | no | G10 | 0.2 ms | with `graphics.enhanced-materials` | see-through | nothing |
| Wet ground | `fine_surfaces.wet_surfaces` | — | darker and glossy, and water stands in the hollows | #755 | 0.1 ms | `graphics.wet-surfaces` | off | a strength |
| Skin, hair, eyes | `materials.skin_hair_eyes`, `skin.light_through_skin`, `hair_shine`, `eye_depth` | kinds of shader of their own | read | #556, then G11 | 0.3 ms | `graphics.skin-shading` | the way of the original | nothing |

### Air

| What a player sees | Row | Original | Built | Package | Aim | Setting and steps | In `Original` | A mod can say |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Fog by distance, clouds | `sky.distance_fog`, `clouds` | as the weather says | #755 | #592, #575, V3 | in the frame | none | all | records |
| Rain and snow | `sky.rain_and_snow` | no weather names a model, and scripts switch on some emitters `[observed]` | #755 | V3 | 0.2 ms | `graphics.rain-and-snow` | off | records |
| Lightning | `sky.lightning` | as the weather says | #755 | V3 | nothing | `ui.lightning`, and off with `ui.less-motion` | on | records |
| God rays | `air.god_rays` | — | no | G4 | 0.2 ms | `graphics.god-rays`: 0 to 100 | off | a strength, a length |
| Light in dust and fog | `lighting.light_shafts`, `air.fog_banks` | — | G4, #606 | G4, #685 | 0.3 ms with High, 0.5 ms with Ultra | `graphics.volumetric-lighting`: off, high, ultra | off | a density |
| Fog with height, haze | `air.fog_with_height`, `air.far_haze` | — | no | none: after #592 and V3 | 0.1 ms | `graphics.height-fog` | off | two numbers |
| Clouds that throw shadows | `air.cloud_shadows` | — | no | none: after V3 | 0.1 ms | `graphics.cloud-shadows` | off | nothing |
| A sky worked out from the air, clouds with depth | `sky.modern_sky` | — | the air of the real sky | none | open | | the real sky, or that of the game | nothing |

### Water, plants, effects, far land

| What a player sees | Row | Original | Built | Package | Aim | Setting and steps | In `Original` | A mod can say |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| The surface, waves, colour by depth, the sky in it | the set `water` | as the kind of water says | no | #657, #658 | 0.4 ms in the frame | none | all | records |
| Things in the reflection, bent light, rings, a soft shore, light below | `water.object_reflections`, `refraction`, `ripples`, `soft_shore`, `light_under_water` | marks for the first two | no | #657 for the first two and the soft shore; the rest after it | 0.5 ms | `graphics.water-reflections`: steps | the marked ones | nothing |
| Grass, trees | `land.grass`, `trees` | as the records say | no | V9 | 0.5 ms in the frame | `graphics.grass-distance` | all | records |
| Light through leaves, grass that bends | `land.light_through_leaves`, `grass_bends` | — | no | none: after V9 | 0.1 ms | `graphics.foliage-quality` | off | nothing |
| Wind on plants | `land.plants_in_the_wind`, `wind.one_wind` | a wave of the grass, and trees that rock | no | V9, then N1 of [wind-and-plants.md](wind-and-plants.md) | 0.1 ms with the next row | `graphics.wind-animation`: off, plants, everything | plants | nothing |
| Flags, cloth, signs and hanging lamps in the wind | the set `wind` | what a model moves by itself | no | N2 to N4 | with the row above | the same setting | as the file says | a file with marks |
| Solid grass and trees, made from the pictures of the files | the set `solid_plants` | flat cards | no | N5, N6 | 0.9 ms, a part of it instead of cards | `graphics.plants-3d`: off, grass, grass and trees; `graphics.plants-3d-distance` | off | textures |
| Land without edges, stones out of sand | `land.smooth_land`, `land_blend_by_height` | — | no | none | 0.1 ms | `graphics.terrain-quality` | off | a height map |
| Fire, smoke, sparks, marks | the sets `effects`, `decals` | as the models say | no | #590, V8b, V10 | in the frame | none | all | files |
| Smoke that takes light, soft where it touches | `effects.lit_particles`, `soft_particles` | — | no | none: after V8b | 0.2 ms | `graphics.particle-quality` | off | nothing |
| Warm air | `materials.refraction` | a shape can bend | no | with G10 | with glass | | as the file says | nothing |
| Far land, things and trees | the capability `distant_lod` | blocks in four levels | read by #591 | #591, then the part that draws | 1.5 ms in the frame | `graphics.view-distance`, `graphics.object-distance`, `graphics.tree-distance` | all | files |
| A soft change, far shadows, lit windows at night | `distant_lod.distance.soft_change`, `distant_lod.land.far_shadows`, `distant_lod.objects.lights_at_night` | — | no | none: after V5 | 0.3 ms | `graphics.distant-detail` | off | nothing |

### The eye, and the picture on the screen

| What a player sees | Row | Original | Built | Package | Aim | Setting and steps | In `Original` | A mod can say |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| The eye adapts | `screen.eye_adaptation` | numbers of the image space | no | G3 | 0.1 ms | `graphics.auto-exposure` | by the numbers | records; a speed |
| Bloom | `screen.bloom` | numbers of the image space, at a quarter of the size | no | G3 | 0.3 ms | `graphics.bloom`: off, as the place says, fine; 0 to 100 | as the place says | records; a strength |
| Tones | `screen.modern_tones` | bright places burn out | none | G3 | 0.05 ms | `graphics.tone-mapping`: as the game, soft | as the game, when V4 has measured it | a curve by name |
| Skies and fog without bands | `output.smooth_gradients` | — | no | G3 | 0.05 ms | `graphics.dithering` | off | nothing |
| The player's own brightness, warmth, saturation and contrast | `output.own_colours` | — | no | G3 | 0.05 ms | `graphics.brightness`, `graphics.colour-temperature`, `graphics.saturation`, `graphics.contrast`: −100 to 100 | 0 | values |
| Colour of a place, timed effects | `screen.colour_grading`, `timed_effects` | image spaces and modifiers | the colours of a place and of a weather, not the effects | V4 | in the frame | `graphics.colour-filter`: 0 to 100, how much of the tint | all | records |
| Depth of field | `screen.depth_of_field` | in a modifier | no | G9 | 0.4 ms | `graphics.depth-of-field`: off, as the game says, always | as the game says | a strength |
| Blur of motion | `screen.motion_blur` | in a modifier | no | G9 | 0.3 ms | `graphics.motion-blur`: off, as the game says, always | off | a strength |
| Grain, flares, fringes, dark corners | `lens.film_grain`, `lens.lens_effects` | — | no | G9 | 0.1 ms | `graphics.film-grain`, `graphics.chromatic-aberration`, `graphics.vignette`, `graphics.lens-flares`: 0 to 100 each, all off | 0 | strengths |
| Two looks, presets, a switch for each | `settings.two_looks`, `presets`, `effect_switches` | presets from low to ultra | no | G1 | 0 | `graphics.style`, `graphics.preset` | | a look as data (`look_by_place`, later) |
| One key for before and after | `settings.look_key` | — | no | G1 | 0 | a key; it changes no setting | works | nothing |
| What each effect costs | `settings.effect_cost` | — | no | G1 | 0 | beside each switch | works | nothing |
| A photograph | `output.photo_mode` | — | no | G13 | 0 | a key | works | nothing |
| An HDR screen, less delay | `output.hdr_display`, `low_latency` | — | no | none | | | | nothing |

### Ray tracing

The rows of `ray_tracing` stay for later, as the [rendering map](../research/engine-map-rendering-2026-12-24.md)
has them: first the normal picture. Two ways are open, and neither is ready. RTX Remix needs Windows
and an RTX card. Bevy's own traced lighting takes the sun, the sky and shapes that glow, and no lamps
yet, and wgpu calls rays in shaders an experiment (both read on 2026-12-26). So five rows were added
for what a player would name (traced shadows, reflections, shade in corners, light that comes back,
a traced photograph), and no package: P53 says when one is written.

## The order

What changes the most pixels comes first, with what is on `main` today. The owner's four wishes are
in the first two steps.

1. **At once, one small package:** G1, the two looks and the crate of the screen. Then three side by
   side, which need nothing but G1 and the seam of `today`: **G2** (anisotropic filtering, smooth
   edges, sharpening, the inner picture), **G3** (bloom, the eye, tones) and **G4** (god rays, light
   in fog). After them the made-up village looks different in every pixel.
2. **Proper light sources** are #577 and #592, which are open: every lamp of a place lights with
   its colour, its radius and its fade, and none goes out. On them stands **G7** (shadows from lamps,
   soft edges, the steps of the sun).
3. **After #592 has left the seam:** G5, which is small, then **G6** (shade in corners and at
   contact), **G8** (smooth in motion, upscaling) and **G9** (the lens).
4. **After the surfaces of #556:** G10 and G11, and **G12** (glow that lights, the sky and the stars on every
   wall), which reads the glow maps and takes the shade of G6 into account.
5. **With the first walk** (#569): G13.
6. **Later, each after its group of original-places.md:** air with height and shadows of clouds
   (V3), finer water (V6), finer plants (V9), smoke that takes light (V8b), the finer far land (V5).
   They get their tickets when their group has one.

Group V4, the look that a place names, is waited for by nobody: G3 and G9 begin with values of ours, and the step
"as the place says" is there as soon as V4 gives its numbers.

| # | Ticket | Goal | Folder of its own | Waits for | Size |
| --- | --- | --- | --- | --- | --- |
| G1 | #603 | The two looks and the four presets as one table; the crate of the screen with folders that the build finds, each timed by its name; a key for before and after; an example that draws the made-up village in both looks | `nvengine-looks/`, `nvengine-wgpu-screen/` without `src/*/` | none | S |
| G2 | #604 | Textures sharp at a slant, smooth edges by samples and by a filter, sharpening, a smaller inner picture, sharp menus | `nvengine-wgpu-screen/src/sharp/` | G1 | M |
| G3 | #605 | The eye adapts, bright things glow, tones keep colour, skies have no bands, and the player has four colour settings of their own | `nvengine-wgpu-screen/src/eye/` | G1 | M |
| G4 | #606 | God rays, and light that is seen in dust and fog | `nvengine-wgpu-screen/src/air/` | G1 | M |
| G5 | #607 | The seam gives a part the normals and the movement of a picture, and marks the sun and each lamp | `nvengine-wgpu-seam/` | #592 | S |
| G6 | #608 | Shade in corners and where things touch | `nvengine-wgpu-screen/src/shade/` | G1, G5 | M |
| G7 | #609 | Lamps throw shadows, shadows have soft edges, and the shadows of the sun have steps | `nvengine-places/src/shade/`, `nvengine-render-wgpu/src/shadows/` | #592 | M |
| G8 | #610 | Edges stay smooth in motion, and a smaller picture is scaled up on every card | `nvengine-wgpu-screen/src/over_time/` | G2, G5 | L |
| G9 | #611 | The lens: depth of field, blur of motion, grain, flares | `nvengine-wgpu-screen/src/lens/` | G3, G5 | M |
| G10 | #612 | Metal, glass and polished floors mirror what is around them | `nvengine-render-wgpu/src/surface/fine/` | #556, #592 | L |
| G11 | #613 | Skin, hair and eyes take the light as they should | `nvengine-render-wgpu/src/surface/skin/` | #504, #556, G10 | M |
| G12 | #614 | Signs that glow light the street, also from far away; the sky and the stars light every wall, and shade stays readable | `nvengine-places/src/glow/`, `nvengine-wgpu-screen/src/around/` | G1, G6, #556, #592 | M |
| G13 | #615 | A photo mode | `nvengine-wgpu-screen/src/photo/` | G1, #569 | S |

**What other tickets bring, so that none is built twice.** #571: things stand turned and in their
size. #591: the far land is read. #577 and #592: the light, the lamps and the fog of a room, and the
normal and gloss of the ground. #594: the page of settings on which all of the above appears. #556:
every map of a surface. #598 to #600 and E10, E11 of existing-mods.md: packs of textures, height on
surfaces, and presets of effects that a mod brings.

## How each is tested without a game

Every package has three kinds of test, in the form of the [rendering map](../research/engine-map-rendering-2026-12-24.md#how-it-is-tested-without-game-files).
The scenes are made by code; no model, texture or name comes from a game.

| Package | A made-up scene and a number | One picture that a person looks at |
| --- | --- | --- |
| G1 | For each look and preset: every setting that it names exists, and its value is one of the setting. With `Original` the digest of the scene and the picture are the same to the last bit as with no look at all | The village in both looks, side by side |
| G2 | A floor of stripes to the horizon: the contrast of the stripes at a tenth of the height of the picture, for 1 and for 16 steps. A slanted edge of black on white: the number of grey levels along it, for each kind of smoothing. At 50 % the menus have the sharpness of 100 % | The floor, in four steps |
| G3 | A slow ramp of one colour: with smooth gradients no step wider than a few pixels, and a value that a screen can show stays as it is. With the four colour settings at 0 the picture is the same to the last bit. A grey card of known brightness in, a number out, after the eye has come to rest; the time that it takes. A white square on black: how wide its glow is, and that the sum of light stays. A ramp from dark to four times white: no step and no loss of colour with the soft tones | A lamp at night, with and without |
| G4 | A pole before a low sun: the rays lie on the lines from the sun, are there on the side away from it, and are gone when the sun is behind the camera or below the horizon. A box of fog in a beam: bright in the beam and dark in the shadow | The pole at sunset |
| G5 | A made-up part draws the normals and the movement as colours: a box that turns has the colours that its turn gives | none |
| G6 | A box on a floor: the pixels beside its foot are darker than those a step away, by a share that is worked out by hand; a floor alone stays as it was | The corner of a room |
| G7 | A lamp field of 100: with a budget of 4, the four that the rule names throw a shadow, and they do not change while the camera stands. A pole beside a lamp has a shadow on the far side | A room with two lamps |
| G8 | A camera that moves along a fence for 60 frames: the brightness of a pixel on the fence changes by less than a share between frames. A picture at 67 % scaled up, against the same at 100 %: SSIM of at least an aim | The fence in motion, as a strip of frames |
| G9 | Two cards at two distances: the far one is blurred by the width that the numbers give. A box that moves by a known way is smeared along it. With every strength at 0 the picture is the same to the last bit | A face before a far street |
| G10, G11 | The material wall of the map, one tile for each kind: a ball of metal shows the lamp beside it; a point of the floor shows the colour of the wall that it mirrors. An ear before a lamp is redder than a cheek | The wall; a head |
| G12 | The made-up village at noon and at night, in both looks: the mean brightness of the shaded walls stays within a share of the original look, so that the enhanced one is neither washed out nor black. A red sign beside a white wall in a dark room: the wall is red near it and by the square of the distance less far away. A wall under a red sky is red without a lamp | A street of signs at night |
| G13 | The world does not step while the mode is on, and the hash of the simulation is the same before and after | none |

Every drawing test runs on the software driver too, and a package that has a bench runs it on the
scenes "Lamp field", "Crowded cell" and "Day in a minute" of the map, before and after its change.

## Limits

- **The small machine gets `Enhanced` at `Low` only**, about 1 ms on top of its frame: textures,
  edges by a filter, glow and god rays on the screen.
- **What goes first when a frame is late**, in `Enhanced`: light in fog, reflections, shade at
  contact, shadows of lamps, shade in corners. Then the order of original-places.md. Nothing steps
  down by itself at first, as there.
- **A card without what an effect needs**: reflections on the screen need Bevy's second way of
  drawing, which the material of the game may not fit; G10 tries that first and says so. Marks in
  clusters and many lamps have their stand-ins in original-places.md.
- **Memory of the card**: the additions of `High` may keep 250 MB, which is what the table of
  original-places.md keeps free.

## Left out, each with its reason

| Wish | Why |
| --- | --- |
| A shader that a mod brings; the numbers of a preset of another program | D40 and P44: values and presets of ours, never a program or the numbers of another one |
| Tools that make larger textures, finer models or new maps from the files of the game | Not the engine. Such a tool would write files that are made from the game on the player's machine; question 4 |
| Patches of the original program (nine names of the list) | There is no such program here. The [research note](../research/graphics-of-others-2026-12-26.md#performance) has a line for each |
| Another way to draw surfaces first and light afterwards | A choice inside the backend, taken by the package that needs it (G10), and no feature |

## Provisional choices

The recommended answer is the choice until the owner says otherwise.

| # | Question | Recommended | Alternatives |
| --- | --- | --- | --- |
| P47 | Which look a new installation has | `Original`, and the first screen asks once, with both pictures. It is one constant, so it is the easiest to change | `Enhanced` from the start, which changes rule 6 of original-places.md and PLAN 8.7 as the real sky did |
| P48 | Whether a look is one setting or two | Two: the look, and the step of quality | One list from "original, low" to "enhanced, ultra" |
| P49 | The budget of `Enhanced` on the card of the middle class | 13.3 ms at `High`, 8.3 ms at `Low` and `Medium` by a smaller inner picture | 8.3 ms always, with fewer additions; 16.6 ms |
| P50 | The upscalers of NVIDIA and Intel | Not built. Their kits are closed programs. The upscaler of ours works on every card, and the free one of AMD (FSR 3.1) comes after it (#688). What was found out about all three: [the note of 26 December](../research/upscalers-and-neural-textures-2026-12-26.md) | Build them as an optional feature that a release leaves out |
| P51 | Where the additions through the camera live | In folders of one crate, `nvengine-wgpu-screen`, found by the build | A crate for each, with five more lines in `areas.toml` |
| P52 | Light that comes back from surfaces | First the sky on every wall and glow that lights (G12). A pass in screen space only after a trial has shown that it holds still | Build it at once; wait for the traced way |
| P53 | When the traced picture gets a package | When Bevy's traced lighting takes lamps, or when the owner wants RTX Remix first | Now, as a trial with the sun alone |

## Questions only for the owner

1. **Which look does a new player get (P47)?** Recommended: the first screen asks once, and
   `Original` is what counts until then. The other way is one constant and one sentence in PLAN 8.7.
2. **Is 75 pictures a second enough for `Enhanced` at `High` on a card of the middle class (P49)?**
   Recommended: yes; whoever wants 120 takes `Medium`.
3. **May the engine ever load the closed upscalers of NVIDIA and Intel (P50)?** Recommended: no;
   P50 keeps them out.
4. **Shall Raul get a tool that makes finer textures or models from the player's own files, on the
   player's machine?** Recommended: not now. The files it writes are made from the game.
5. **Which of the later packages first:** water, plants, air with height, or the far land?
   Recommended: the far land, because it is in every view outdoors.

## Sources

| Name in the text | Address | Read |
| --- | --- | --- |
| The owner's list of 26 December | [graphics-of-others-2026-12-26.md](../research/graphics-of-others-2026-12-26.md), which names a public page for each technique | 2026-12-26 |
| Bevy | The documentation of 0.20.1 in its crates `bevy_pbr`, `bevy_light`, `bevy_camera`, `bevy_image`, `bevy_core_pipeline`; https://docs.rs/bevy_anti_alias/0.20.1; https://docs.rs/bevy_post_process/0.20.1; https://bevy.org/news/bevy-0-20/ | 2026-12-26 |
| wgpu | https://docs.rs/wgpu/30.0.2/wgpu/struct.Features.html | 2026-12-26 |
| AMD's kit | https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK, the first page | 2026-12-26 |

Also read: original-places.md, engine-side.md, existing-mods.md, ADR 0059, the rendering map, the
catalogue of the engine, the READMEs of `nvengine-render-wgpu` and `nvengine-wgpu-seam`, and the
tickets #556, #571, #591 to #594. Of the owner's fork only its page of features and the
notes on its own graphics settings were read, no code and no page on the game's program. Not read: the code
of any other engine, of a graphics mod or of an extender, no shader of a game, and no file of a game.
