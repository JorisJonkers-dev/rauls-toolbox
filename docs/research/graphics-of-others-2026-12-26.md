# Graphical features that the owner wants: the list of 26 December

Date: 2026-12-26. Status: research note for Task #596. It is the list behind
[the design of a very good-looking picture](../design/graphics.md) and behind the rows that this Task
added to `catalogue/nvengine/rendering/`.

## What this list is

The owner asked on 2026-12-26 for anisotropic filtering, bloom, god rays, proper light sources "and
more", and named a project of his own as the place where the wishes are written down. From that
project this note has **names only**: 93 names of graphical features in 12 groups, handed over as a
plain list (one row of the last table holds two of them). It is called **the owner's list of 26 December** here.

- **The names came first, without any page of that project.** Later the same day the owner allowed
  its feature list and its own graphics work to be used, and
  [the table below](#what-the-owners-fork-has-today) was added from its page of features and its notes
  on its own graphics settings. Before anybody read a page, a script dropped every one that holds an address, a
  name out of the game's program or a word about its analysis. No code of the project was opened
  ([LEGAL.md](../../LEGAL.md), rules 2, 3 and 7).
- **A name is a wish and no claim.** It says nothing about what the original games do, and nothing
  here is tagged from it. What the original does is in the notes of the catalogue rows, each with its
  own tag and source.
- **What a name means** comes from general knowledge of graphics and from the public page in the
  third column. Where a name could mean two things, the row says which one was taken.
- **What makes no sense in an engine of our own** has one line that says why. Most of these are
  patches of the original program.

The fourth column names the row of the catalogue (without the leading `rendering.`, except where
another part of the engine has it), or says where the wish is met without a row.

## The list

### Framework

| Name | What it means here | A public page on the technique | Where it goes |
| --- | --- | --- | --- |
| Native effect chain | The effects on the finished picture run in one fixed order, inside the engine | Bevy, `bevy_post_process` and `bevy_anti_alias` | The order of the screen in the design; no row |
| Replacement-shader path | A mod brings a shader that takes the place of one of the game | none needed | Not offered (D40): the shader files of the game are never read. A mod brings values, not programs |
| In-game graphics menu | The settings of the picture can be changed while playing | [engine-settings.md](../features/engine-settings.md) | `settings.display`, `settings.presets`, `settings.effect_switches`; the page of settings is #594 |
| Readable depth | An effect can read how far each pixel is | Bevy, `DepthPrepass` | `CameraNeeds` of the seam has it today; no row |
| Normals target | An effect can read which way each pixel faces | Bevy, `NormalPrepass` | One more need of the camera in the seam; no row |
| (not on the list) | An effect can read how far each pixel moved since the last frame. Smoothing over time, upscaling, frames in between and the blur of motion need it | Bevy, `MotionVectorPrepass` | One more need of the camera in the seam: package G5; no row |
| Preset importer | The numbers of a preset of another program are read | none | Not built (P44 of `existing-mods.md` (Task #597)): those numbers belong to another program |
| Presets by place and time | A look changes with the place and the hour | none | `settings.look_by_place` |

### Post

| Name | What it means here | A public page on the technique | Where it goes |
| --- | --- | --- | --- |
| Tone mapping | Bright light is brought into what a screen can show without burning out | Bevy, `Tonemapping` | `screen.modern_tones` |
| Colour grading | A place and an hour have their own colours | Bevy, `ColorGrading` | `screen.colour_grading` |
| Eye adaptation | The brightness follows the eye from dark to bright | Bevy, `auto_exposure` | `screen.eye_adaptation` |
| Bloom | Bright spots bleed into what is around them | Jimenez, Next Generation Post Processing in Call of Duty: Advanced Warfare, SIGGRAPH 2014; Bevy, `bloom` | `screen.bloom` |
| Ambient occlusion | Corners and gaps are darker | Jimenez and others, Practical Real-Time Strategies for Accurate Indirect Occlusion, 2016; Bevy, `ScreenSpaceAmbientOcclusion` | `lighting.ambient_occlusion` |
| Indirect light (SSIL) | Light comes back from what is on the screen | Ritschel and others, Approximating Dynamic Global Illumination in Image Space, 2009 | `light_around.light_from_around` |
| Depth of field | What is out of focus is blurred | Bevy, `dof` | `screen.depth_of_field` |
| Anti-aliasing | Edges have no steps | Lottes, FXAA, NVIDIA 2009; Jimenez and others, SMAA, 2012; Bevy, `bevy_anti_alias` | `settings.sharp_edges`, `sharpness.edges_by_filter`, `sharpness.smooth_cut_outs` |
| Sharpening | A soft picture is made crisp again | AMD, FidelityFX Contrast Adaptive Sharpening; Bevy, `contrast_adaptive_sharpening` | `sharpness.sharpening` |
| Sun rays | Rays around the sun where something stands in front of it | Mitchell, Volumetric Light Scattering as a Post-Process, GPU Gems 3, chapter 13 | `air.god_rays` |
| Lens effects | Flares, coloured fringes, darker corners | Bevy, `effect_stack` | `lens.lens_effects` |
| Film effects | Grain | none needed | `lens.film_grain` |
| Motion blur | What moves fast is blurred along its way | McGuire and others, A Reconstruction Filter for Plausible Motion Blur, 2012; Bevy, `motion_blur` | `screen.motion_blur` |
| Screen effects | Blur, double sight, fades and tints for a time | [original-places.md](../design/original-places.md#fog-distance-and-image-spaces) | `screen.timed_effects` |

### Upscaling

| Name | What it means here | A public page on the technique | Where it goes |
| --- | --- | --- | --- |
| FSR upscaling | A smaller picture is scaled up, on any card | AMD, the FidelityFX SDK on GitHub and gpuopen.com | `upscaling.upscaling_any_card` |
| Temporal anti-aliasing | Edges are smoothed over several frames | Karis, High Quality Temporal Supersampling, SIGGRAPH 2014; Bevy, `taa` | `upscaling.edges_over_time` |
| DLSS super resolution and ray reconstruction | The upscaler of NVIDIA, on its RTX cards | NVIDIA, developer.nvidia.com/rtx/dlss; Bevy 0.20 notes | `upscaling.upscaling_by_maker` |
| Frame generation | Frames are worked out between two drawn ones | AMD, the FidelityFX SDK | `upscaling.made_up_frames` |
| XeSS | The upscaler of Intel | Intel, the XeSS repository on GitHub | `upscaling.upscaling_by_maker` |
| Neural rendering (DLSS 5) | Not known to this note: no public page was read that describes it | none read | With `upscaling.upscaling_by_maker`, if the maker's public kit offers it |
| Render scale | The world is drawn smaller or larger than the window | Bevy, `MainPassResolutionOverride` | `settings.scaled_picture`, `sharpness.finer_picture` |

### Output

| Name | What it means here | A public page on the technique | Where it goes |
| --- | --- | --- | --- |
| HDR display output | A screen that can show more than white gets it | Bevy 0.20 notes, under what comes next | `output.hdr_display` |
| Presentation and V-Sync | How finished frames reach the screen | wgpu, `PresentMode` | `settings.display` |
| Frame limiter and pacing | Frames come evenly, at most so many a second | none needed | `platform.frame.frame_limit`, `platform.frame.frame_report` |
| Latency reduction | Less time between a key and the picture | NVIDIA, Reflex; AMD, Anti-Lag 2 | `output.low_latency` |
| Window mode | A window, a window without a border, the whole screen | Bevy, `WindowMode` | `settings.display` |
| Photo mode | The game stops for a picture with a free camera | none needed | `output.photo_mode` |

### Lighting

| Name | What it means here | A public page on the technique | Where it goes |
| --- | --- | --- | --- |
| Night and emitted light | The light of the night comes from the moon, and what glows gives light | [ADR 0059](../adr/0059-the-sky-is-the-real-one.md) | `lighting.moonlight`, `materials.glow`, `light_around.glow_that_lights` |
| More lights per surface | No lamp goes out because another came near | Olsson and others, Clustered Deferred and Forward Shading, 2012; Bevy, `cluster` | `lighting.many_lamps` |
| Sun shadows | Land, buildings and people throw shadows | Bevy, `CascadeShadowConfig` | `shadows.sun_shadows`, `shadows.shadow_steps` |
| Light shadows | Lamps throw shadows | Bevy, `PointLight` and `SpotLight` | `shadows.lamp_shadows`, `shadows.soft_edges` |
| Physically based specular | Shine follows roughness and metal | Karis, Real Shading in Unreal Engine 4, 2013; Bevy, `StandardMaterial` | `materials.physically_based`, `fine_surfaces.roughness_from_gloss` |
| Deferred lighting | A way to draw: surfaces first, light afterwards | Bevy, `deferred` | A choice inside the backend and no feature. The design keeps Bevy's forward way; reflections on the screen are the one thing that asks for the other |
| Volumetric fog | Fog that takes light, with shafts in it | Wronski, Volumetric Fog, SIGGRAPH 2014; Bevy, `VolumetricFog` | `lighting.light_shafts`, `air.fog_banks` |
| Clustered lighting | Lamps are sorted by place, so their number matters little | as "More lights per surface" | `lighting.many_lamps` |

### Shading

| Name | What it means here | A public page on the technique | Where it goes |
| --- | --- | --- | --- |
| Terrain shading | The ground has its own normal and gloss, and takes every lamp | [original-places.md](../design/original-places.md#grass-plants-trees-and-wind) | `land.land_textures`, with #592; `land.land_blend_by_height` |
| Parallax | Bricks and stones have depth from a height map | Tatarchuk, Practical Parallax Occlusion Mapping, 2006; Bevy, `parallax` | `materials.parallax`; package E11 of existing-mods.md |
| Soft particles | Smoke fades where it touches a wall | Lorach, Soft Particles, NVIDIA 2007 | `effects.soft_particles` |
| Skin shading | Light goes softly into skin | Jimenez and others, Separable Subsurface Scattering, 2015 | `materials.skin_hair_eyes`, `skin.light_through_skin` |
| Alpha and view-model fixes | Faults of the original with see-through things and with the weapon in hand | none | A fault that is not built needs no repair. Each is a test of `materials.transparency` and `scene.first_person_view` |
| Live reflections | What is around is mirrored as it is now | McGuire and Mara, Efficient GPU Screen-Space Ray Tracing, 2014; Bevy, `ssr` | `fine_surfaces.live_reflections`, `water.object_reflections` |
| Water depth fog | Water is clearer where it is shallow | [original-places.md](../design/original-places.md#water) | `water.colour_by_depth`, `water.under_water`, `water.soft_shore` |
| Water shader | The surface, its waves and its colours | Finch, Effective Water Simulation from Physical Models, GPU Gems, chapter 1 | The set `water` |
| Wet world | Rain makes the ground dark and shiny | Lagarde, Observe rainy world, 2012 | `fine_surfaces.wet_surfaces` |
| Grass interaction | Grass bends where somebody walks | Sousa, Vegetation Procedural Animation and Shading in Crysis, GPU Gems 3, chapter 16 | `land.grass_bends` |
| Smooth terrain | Taken as: hills without edges between the points of the land | none needed | `land.smooth_land` |

### World

| Name | What it means here | A public page on the technique | Where it goes |
| --- | --- | --- | --- |
| Clouds | Layers of clouds that move, and clouds with depth | Schneider, The Real-time Volumetric Cloudscapes of Horizon: Zero Dawn, SIGGRAPH 2015 | `sky.clouds`, `sky.modern_sky`, `air.cloud_shadows` |
| Sky | Colours, sun, moon and stars | [engine-sky.md](../features/engine-sky.md) | `sky.sky_colours`, `sky.sun_and_moon`, `sky.stars` |
| Rain and weather logic | Which weather is on, how it changes, what falls | [original-places.md](../design/original-places.md#weather) | `sky.weather_choice`, `sky.weather_change`, `sky.rain_and_snow`, `sky.lightning`; #575 |
| Fog control | Fog by distance, by height, and by the hour | Bevy, `DistanceFog` | `sky.distance_fog`, `air.fog_with_height`, `air.far_haze` |
| Image-space data | The look of the screen that a place names | [original-places.md](../design/original-places.md#fog-distance-and-image-spaces) | `screen.colour_grading`, `screen.eye_adaptation`, `screen.bloom`, `screen.timed_effects` |
| Data-driven object swap | A text file exchanges placed things | none | No graphics. It is a way in which mods work (W10 of existing-mods.md) |
| Atmosphere model | The air is worked out from physics | Hillaire, A Scalable and Production Ready Sky and Atmosphere Rendering Technique, 2020; Bevy, `Atmosphere` | The real sky has one `today`; `sky.modern_sky` |

### Far view, interface

| Name | What it means here | A public page on the technique | Where it goes |
| --- | --- | --- | --- |
| Far-view behaviour | Land, buildings and trees beyond the loaded cells | [original-places.md](../design/original-places.md#the-far-land) | The capability `distant_lod`; `distant_lod.land.far_shadows`; #591 |
| Sharp interface | Menus and the display stay sharp when the world is drawn smaller | none needed | `sharpness.sharp_interface` |

### Tracing

| Name | What it means here | A public page on the technique | Where it goes |
| --- | --- | --- | --- |
| Ray-tracing scene | The world in a form that rays can be sent through | Khronos, Ray Tracing in Vulkan; wgpu, `Features` | `ray_tracing.traced_on_any_system` |
| Traced shadows | Shadows by rays | Bevy 0.20 notes, on its traced lighting | `ray_tracing.traced_shadows` |
| Traced ambient occlusion | Shade in corners by rays | the same | `ray_tracing.traced_corner_shade` |
| Traced reflections | Reflections of what is not on the screen | the same | `ray_tracing.traced_reflections` |
| One-bounce global illumination | Light that comes back once | Bitterli and others, Spatiotemporal Reservoir Resampling, 2020 | `ray_tracing.traced_bounce_light` |
| Path-traced mode | The whole picture by rays | [the rendering map](engine-map-rendering-2026-12-24.md#what-the-rtx-projects-do) | `ray_tracing.remix_backend`, `ray_tracing.traced_on_any_system` |
| Path-traced photo mode | A still picture that is traced to the end | the same | `ray_tracing.path_traced_photo` |
| Screen-space GI | As "Indirect light (SSIL)" | as there | `light_around.light_from_around` |
| Contact shadows | The small gap where a thing touches the ground is shaded | Bevy, `ContactShadows` | `shade.contact_shadows` |

### Materials

| Name | What it means here | A public page on the technique | Where it goes |
| --- | --- | --- | --- |
| Material data | A mod describes a surface as data | [engine-side.md](../design/engine-side.md#rendering) | `materials.materials_by_mods` |
| Texture filtering | Textures stay sharp at a slant | Khronos, `EXT_texture_filter_anisotropic`; Bevy, `ImageSamplerDescriptor` | `sharpness.anisotropic_filtering` |
| Decals | Marks on surfaces | Bevy, `decal` | The set `decals` |
| Eye and hair shading | Eyes are wet, hair has a band of shine | Scheuermann, Practical Real-Time Hair Rendering and Shading, 2004 | `skin.eye_depth`, `skin.hair_shine` |
| Lit particles | Smoke takes the light of the place | none needed | `effects.lit_particles` |
| Asset remaster pipeline | A tool makes new files from those of the game | none | Not in the engine. It would be a tool of Raul on the player's own machine; a question for the owner in the design |
| AI texture upscaling | A tool makes larger textures | none | The same |
| PBR maps from old textures | Roughness and metal for textures that have none | none needed | In the engine, with no file written: `fine_surfaces.roughness_from_gloss` |
| Mesh enhancement | A tool makes finer models | none | As "Asset remaster pipeline" |

### Performance

Nine of these twelve rows change or repair the program of the original games or its files. This engine is
a program of its own, so there is nothing to patch. What a pack of mods brings for them is named by
Raul (#600).

| Name | Why it is not needed, or where it goes |
| --- | --- |
| DXVK (Direct3D 9 to Vulkan) | The engine speaks to Vulkan, Direct3D 12 and Metal itself (`platform.graphics.system_choice`) |
| 4 GB patcher | A 64-bit program has no such limit |
| NVTF (tick fix, texture pool, flip model) | The clock of the engine is its own (`platform.frame`), and so are its textures and the way it shows frames |
| lStewieAl's Tweaks and Engine Optimizations | Small rules of the original, each with a switch: options of ours one by one (`specs/rebuilds/tweaks.md`); the speed-ups patch a program that is not there |
| zlib Updated | By its name, a newer unpacking library for the original program. The readers of `nvdata` unpack by themselves |
| Cell Offset Generator | By its name, a tool that repairs a table in plugins for the original program. The engine finds a cell through its own index |
| Mod Limit Fix | No fixed limit on plugins ([ADR 0049](../adr/0049-no-fixed-limit-on-plugins-and-mods.md)) |
| Heap replacers (NVHR and similar) | The engine has the memory handling of its own language |
| Vanilla BSAs Patcher | By its name, a tool that rewrites the archives of the game. The engine reads them as they are, and never changes a player's file |
| Threads and draw thread | Bevy can draw on a thread of its own beside the simulation; `platform.work.background_jobs`, `platform.work.same_on_any_number_of_cores` |
| Instancing and GPU culling | Bevy draws many equal shapes as one batch and lets the card leave out what is not seen; `scene.view_culling`, `scene.automatic_occlusion` |
| Texture streaming | `platform.work.card_memory`; package E3 of existing-mods.md |

What the three names with "by its name" do was not looked up. The answer is the same whatever
they do, because each works on the original program or on files that the engine reads as they are.

## What the owner's fork has today

The fork ([JorisJonkers-dev/nv-rs](https://github.com/JorisJonkers-dev/nv-rs), the stopgap of
[ADR 0053](../adr/0053-nv-rs-as-the-stopgap-engine.md)) has a preset `modern` of its own effects. They are
additions of the owner and say nothing about the original games. All of them come here:

| In the fork | Here |
| --- | --- |
| Three presets: `original` by default, `modern`, `performance` | `settings.two_looks` and `settings.presets`: `original` and `modern` are the two looks, and `performance` is the step Low |
| A panel over the game that lists every setting, says where its value comes from, and changes it in the next frame | `settings.display`, `settings.effect_switches`; the page of settings is #594 |
| A key that changes the new light while playing, without writing a setting | `settings.look_key` |
| Shade in corners, with levels and a strength | `lighting.ambient_occlusion` |
| Shadows from the sun and the moon, with levels | `shadows.sun_shadows`, `shadows.shadow_steps` |
| Light balance: less even light where shade and sky take its place. A first version was too dark, so the brightness of shade is a test here | `light_around.balanced_fill` |
| Light from the sky by the direction of a surface | `light_around.lit_by_the_sky` |
| Light of the moon by its phase and height, and a dim starlight | `lighting.moonlight` with the real sky, `light_around.starlight` |
| Glossy things catch the moon | No row: here every light shines on gloss, `materials.colour_and_shape_maps` |
| Lamps and lit signs light from further away | `light_around.lamps_from_afar` |
| Every lake and river mirrors the land and the buildings, not only the sky | `water.object_reflections` |
| Textures sharp at a slant, up to 16 steps | `sharpness.anisotropic_filtering` |
| Smooth gradients: the picture is finer than 8 bits until it is shown | `output.smooth_gradients` |
| Smooth edges by a filter (SMAA) | `sharpness.edges_by_filter` |
| Sharpening (CAS) | `sharpness.sharpening` |
| Brightness, warmth, saturation, contrast | `output.own_colours` |
| Dark corners and grain | `lens.lens_effects`, `lens.film_grain` |
| How frames are shown, and a limit of frames | `settings.display`, `platform.frame.frame_limit` |
| The time of each effect by its name | `settings.effect_cost` |

**Its code.** The owner allows the fork's own effects to be taken over. Bevy has most of them already:
smooth edges, sharpening, the step against bands and the colour settings, so those are used first. Where Bevy
lacks one, such as grain, a piece may be ported after the upstream scan has marked it clear, with an
entry in the ledger ([ADR 0048](../adr/0048-third-party-code.md)).

## What was read

| Source | Address | Read |
| --- | --- | --- |
| Bevy 0.20.1, the documentation in its crates | `bevy_pbr`, `bevy_light`, `bevy_camera`, `bevy_image` and `bevy_core_pipeline` as published on crates.io | 2026-12-26: contact shadows, ambient occlusion, reflections, fog with volume, light textures, rect lights, shadow filtering, the fields of its material, fog, the sampler, the inner resolution |
| Bevy 0.20.1, `bevy_anti_alias` and `bevy_post_process` | https://docs.rs/bevy_anti_alias/0.20.1, https://docs.rs/bevy_post_process/0.20.1 | 2026-12-26: the lists of modules and of the effect stack |
| Bevy 0.20 notes | https://bevy.org/news/bevy-0-20/ | 2026-12-26: traced lighting, DLSS, what comes next |
| wgpu 30 | https://docs.rs/wgpu/30.0.2/wgpu/struct.Features.html | 2026-12-26: rays, texture formats, what needs a feature of the card |
| AMD FidelityFX SDK | https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK | 2026-12-26: the first page, for its licence and its list of techniques |
| The pages of this repository | the design pages, ADR 0059, the rendering map, the catalogue | 2026-12-26 |

The papers, talks and book chapters of the third column are named so that whoever builds a row
finds the technique. They were **not opened** for this note; each package reads its own before it
starts, and writes what it took into its pull request. Of the fork: its page of features and nine notes
on its own graphics settings, 2026-12-26. Not read at all: the code of any engine, of a graphics mod or of an extender, a shader of a game,
and a file of a game.
