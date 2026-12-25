# Engine feature map: world, distant land, physics and platform, second level

Date: 2026-12-24. Status: research note for Task #70. It deepens the capabilities `world_streaming`,
`distant_lod`, `physics` and part of `platform` of
[the first level](engine-feature-map-2026-12-15.md). The rows are in `catalogue/nvengine/`, in the folders of
the same names: 17 feature sets with 124 features, 94 of them for the first usable version and 12 of those built in
whole or in part on 25 December ([below](#what-is-built-on-25-december-2026)). Rendering is in
[engine-map-rendering-2026-12-24.md](engine-map-rendering-2026-12-24.md), which also says how to read a row.

This note is not a spec. What the engine copies is written in a spec before it is built.

## What the first usable version is

A person can walk from one end of the game's world to the other, go through every door, come back, and find
things as they were left. The ground, walls, doors, triggers, shots, explosions and falling bodies work as
the rules of the game expect. The land is visible to the horizon. The game runs at the same speed on every
computer and does not stop while it loads.

Left for later: loading ahead, keeping places in memory, a larger grid, soft changes in the distance,
objects that break in stages, things on chains, floating, torn limbs, and a way to make ground for paths.

What belongs elsewhere: finding and following a path is the Actors and AI capability; damage and speed values
are the Gameplay capability; poses are the Animation capability; saving is the Saves capability. This map
says what those need from the world.

## What is built on 25 December 2026

Compared with `main` on that day. A row counts as built when a test shows it. A player can use none of this
yet, because the program of the engine starts no game.

| Row | State | Shown by |
| --- | --- | --- |
| `world_streaming.worlds.object_placement` | partial | Position only, in the state of the rules and in a picture |
| `world_streaming.worlds.mod_changes_combined` | partial | The last plugin wins for an object and a placed reference; cells are not read |
| `world_streaming.changes.changed_objects` | partial | An object is moved, saved and there again |
| `world_streaming.changes.new_objects` | partial | An object placed by a command is there again after a load |
| `world_streaming.loading.broken_files` | partial | Damaged models, textures, archives and records are left out and named |
| `platform.frame.steady_speed` | implemented | The same input gives the same game at every frame rate |
| `platform.frame.smooth_motion` | implemented | A box is seen half way between two steps |
| `platform.frame.slow_machine` | implemented | The steps of one frame have a limit, and the rest is dropped |
| `platform.graphics.system_choice` | partial | The test of the picture draws on Windows and macOS in CI |
| `platform.graphics.no_card_needed` | implemented | The rules, the scene and its digest run without a card |
| `platform.work.background_jobs` | partial | Files are read and saves written on other threads; there is no time limit |
| `platform.work.many_mod_files` | partial | 300 plugins in one check |

Of the older rows of `platform.features`, which this map leaves as they are, the run log is there, and the native
builds and the launch plan are in part. The engine cannot check ownership yet, and a panic ends up in the run log
but makes no crash report.

Begun, and not counted because no test shows the row: a program can ask whether there is something to draw with
(`platform.graphics.clear_refusal`), and recorded commands give the same hashes on three systems, though the rules use
one core so far (`platform.work.same_on_any_number_of_cores`).

Nothing of distant land and physics is built. Cells and their land are being built in #422.

## Where each part lives

| Part | Home | Runs without a graphics card |
| --- | --- | --- |
| Worlds, cells, placed objects, loading, what stays changed | `nvsim-world` | yes |
| Collision, movement, bodies, shots, triggers, questions about space, ground for paths | `nvsim-physics` | yes |
| Distant land and objects | the picture side, from files that lodwright or the game made | no |
| Time, jobs, memory | the engine around both | yes |

The rules own the state and the picture follows ([engine-side.md](../design/engine-side.md), decision D1). So
every row of the first two parts can be tested on any machine, and a server or a co-op peer gets the same
result.

## Order of work

Counted from the `Needs` of the rows; a step can start when the step before it works.

1. The thin line, which is done: it gave `object_placement` without turns, `steady_speed` and `smooth_motion`.
2. `worlds.world_cells`, `cell_settings`, `persistent_objects`, `loading.cells_around_the_player`,
   `work.background_jobs`. Now a world can be walked by a point without a body.
3. `collision.solid_world`, `collision.land`, `collision.layers`, `queries.first_hit`. Needs the collision
   shapes in `nvdata`.
4. `character.walking`, `steps_and_slopes`, `jump_and_fall`, `worlds.load_doors`, `loading.ground_first`. Now a
   person can walk the world. This is the first thing worth showing.
5. Side by side: distant land (`distant_lod`), loose objects (`physics.bodies`), triggers, ground for paths,
   and what stays changed.
6. `physics.projectiles`, then `physics.ragdoll`. Both need skeletons.
7. The deferred rows. `loading.loading_ahead` and `cell_buffer` first, since they are felt most.

Steps 2 to 4 and the rendering steps 2 and 3 can be built at the same time.

## How it is tested without game files

- **Values (T0).** Which cells are around a point, which level a block has, whether a place has expired, how
  far a grenade flies: pure functions with numbers worked out by hand.
- **Made-up worlds (T1 and T2, no graphics card).** `nvdev-synth` makes plugins, land and models from a seed.
  A test walks a scripted path through them with a clock of its own and compares the state after a number of
  steps. The same path has to give the same state on Linux, Windows and macOS, as the replay of `nvsim-game` does.
- **Slow disk (T2).** A file source that answers late, out of order or with an error. It shows what a fast
  computer hides: holes in the ground, objects that appear twice, a wait on the main thread.
- **Long walk (T2, nightly).** Two hours of game time in fast steps, there and back. Memory at the end may
  not be higher than after the first tenth.
- **Broken files (fuzzing).** Collision shapes, land and ground for paths from random bytes: an error, never a
  crash and never a hang.
- **Observation (T3, owner's machine).** Numbers of the original that nobody has documented, listed at the end.

Made-up worlds that several sets share:

| World | Holds | Used by |
| --- | --- | --- |
| Flat grid | 32 by 32 cells of flat land, one box in each | loading, distance |
| Hills | land with slopes from 10 to 80 degrees, steps from 4 to 64 units | character, collision |
| House | outdoors, a door, three rooms, a cellar with hidden land | worlds, doors, changes |
| Range | targets in a row, walls of several materials, a mine | projectiles, triggers |
| Junk room | 500 loose objects on shelves | bodies |
| Far corner | the same house, very far from the middle of the world | collision, worlds |

## Which numbers count as good

These are our own aims, not facts about the game. They are provisional until the owner agrees and the first
bench has run. "Middle" is six cores from 2020 or later, 16 GB of memory and an SSD; "small" is a hand-held
with a built-in graphics chip. The rules take 60 steps a second, which is the default of a setting.

| What | Middle | Small |
| --- | --- | --- |
| One step of the rules, 25 cells, 20 people nearby, 99 of 100 steps | at most 6 ms | at most 12 ms |
| Of that, all physics | at most 2 ms | at most 4 ms |
| Loading work on the main thread, in any frame | at most 1 ms | at most 2 ms |
| Extra time of the slowest frame while cells load | at most 4 ms | at most 8 ms |
| Five new cells, from the request to complete | at most 1 s | at most 2.5 s |
| Through a door into a room | at most 1.5 s | at most 4 s |
| Fast travel to a place that is not in memory | at most 4 s | at most 10 s |
| Memory of the engine without mods | at most 3 GB | at most 3 GB |
| Growth of memory on the long walk | none after the first tenth | the same |

A row of new cells has to be complete before a person has crossed one cell. How long that takes at the
highest speed of the original is not known here; it is the first number to observe, and it may tighten the
fifth line.

Existing practice, as a check: OpenMW uses one thread for preparing cells and does not advise four or more,
keeps 12 to 20 cells, drops a prepared cell after 5 seconds, and spends on the main thread only what is left of
a frame at 60 a second. For Spider-Man (2018) its makers named about one new piece of city each second at full
speed.

## The feature sets

"Bevy gives" is what version 0.20 documents, and "Rapier gives" is its user guide.

### Worlds and cells (`world_streaming.worlds`)

- **First:** the grid, rooms, placed objects, persistent objects, settings of a cell, small worlds inside large
  ones, doors, objects that depend on others, regions, the edge of the world, changes of several mods.
- **Later:** worlds larger than any of the game.
- **Test:** the house: each object of the plugin is there once, at its place; two plugins that move the same
  object give the place of the winner; the door leads to its other side and back.
- **Good when:** a load order of 200 made-up plugins gives the same list of objects as the shared load-order
  code, and the list of one cell is made in at most 5 ms.
- **Bevy gives:** entities and their hierarchy. **Not:** cells.

### Loading around the player (`world_streaming.loading`)

- **First:** the grid around the player, no jumps in the picture, doors and fast travel, ground before feet, the
  event for scripts, broken files.
- **Later:** near things first, loading ahead, places kept in memory, a larger grid.
- **Test:** walk a straight line, a circle and back and forth over one edge with the slow disk. In every step
  the loaded cells are those that should be, nothing is there twice, and nobody falls.
- **Good when:** the lines on loading in the table above are met, and walking back and forth over an edge loads
  nothing twice within ten seconds.
- **Bevy gives:** reading files in the background. **Not:** a budget for what they cost when they arrive.

### What stays changed (`world_streaming.changes`)

- **First:** moved, taken, new and hidden objects, places that reset after a time or never, leftovers that go away.
- **Later:** a reset by a script.
- **Test:** change one thing of each kind, walk away until the cell is gone, come back; then the same with a
  save between; then with the clock moved past the time of reset.
- **Good when:** 100,000 changed objects take at most 50 MB and come back exactly.
- **Bevy gives:** nothing; the state is ours.

### Distant land and water (`distant_lod.land`)

- **First:** land in four levels with its textures, a clean join to the near land, water to the horizon.
- **Later:** distant land without files.
- **Test:** lodwright makes the files for the hills. Points along a line from near to far have the height of the
  source within the tolerance of their level, and every point of the ground is covered once.
- **Good when:** all distant land of a world of 128 by 128 cells costs at most 0.5 ms and 200 MB on the
  graphics card.
- **Bevy gives:** nothing for land.

### Distant objects and trees (`distant_lod.objects`)

- **First:** merged blocks, marked objects, flat trees, no copy of something that is gone.
- **Later:** lights at night, objects that move.
- **Test:** the flat grid: at each place on a path every box is shown exactly once, near or far. Then one box is
  removed by a script and may not be shown from anywhere.
- **Good when:** 100,000 distant trees and 500 blocks cost at most 1 ms.
- **Bevy gives:** drawing of many equal shapes.
- **Open:** one object of a merged block cannot simply be left out. How the original does it decides whether
  lodwright has to write more than it does now. Settle this before `gone_is_gone` is built.

### Distance and change-over (`distant_lod.distance`)

- **First:** the level by distance, the start of the grid, never twice, a steady horizon, sliders.
- **Later:** simpler models nearby, soft change, no drawing behind the fog.
- **Test:** T0 for the level at each distance, with a margin so that standing on a border changes nothing.
  A golden picture of two walls, one unit apart, as far away as the world is wide.
- **Good when:** a full turn of the camera changes no level, and a walk over 32 cells shows no hole.
- **Bevy gives:** showing by distance with a soft change, for forms that we provide.

### Collision (`physics.collision`)

- **First:** solid shapes and land, kinds that meet or pass each other, materials, moving solids, placed walls,
  the same behaviour everywhere.
- **Later:** walking through walls for testers.
- **Test:** one body of each shape against one of each other shape; the table of kinds as a list of pairs; the
  house and its copy in the far corner give the same result.
- **Good when:** the solid shapes of one cell are ready in at most 20 ms on a background thread, and a cell of
  1,000 objects takes at most 20 MB.
- **Rapier gives:** all shapes that the public description of the models names, groups, sensors and rules for
  friction. It advises against triangle meshes on things that move. **Not:** the 44 kinds that the row on layers names, moving with the land.

### Movement of the player and of actors (`physics.character`)

- **First:** walking, steps and slopes, jumping and falling, swimming, low openings, the camera, the same at every
  frame rate.
- **Later:** a tighter hold of the ground, pushing.
- **Test:** the hills: 46 degrees can be climbed and 48 cannot, because the row names 47 as the limit; the height and time of a jump; ten minutes of
  scripted input give the same place at 30, 60 and 240 frames a second.
- **Good when:** 50 moving people cost at most 0.8 ms in a step.
- **Rapier gives:** a controller with a steepest slope, steps and a hold of the ground. **Not:** gravity for it,
  pushing, swimming.

### Loose objects (`physics.bodies`)

- **First:** falling and stacking, rest until touched, carrying, pushes.
- **Later:** bouncing, breaking in stages, hanging things, floating.
- **Test:** the junk room: after loading and one minute nothing has moved; a shot moves what it hits and what
  lies on it; everything is at rest again after ten seconds.
- **Good when:** 500 objects at rest cost less than 0.1 ms, and 100 moving ones at most 1 ms.
- **Rapier gives:** weight, friction, damping, bounce, rest and joints.

### Falling bodies (`physics.ragdoll`)

- **First:** a body with joints, the push of the last hit, knocking down and standing up, coming to rest.
- **Later:** a soft start, torn limbs.
- **Test:** a person of boxes falls on flat land, on stairs and into a corner: no part leaves its joint by more
  than one unit, none passes the ground, all rest within five seconds.
- **Good when:** ten bodies falling at once cost at most 1 ms.
- **Rapier gives:** ball and hinge joints with motors. Its guide names ball joints for shoulders. That limits on
  the angle of a ball joint are good enough for a knee and a neck has to be tried first.

### Shots and explosions (`physics.projectiles`)

- **First:** instant and flying shots, no shot through a wall, bouncing and sticking, beams and flames, the part of
  the body, explosions and cover, mines.
- **Later:** shots through glass.
- **Test:** the range: every speed from 1 to 100,000 units a second hits the first wall, also one that is
  1 unit thick; a wall covers a target from an explosion; the same seed gives the same hits.
- **Good when:** 500 shots in the air cost at most 0.5 ms.
- **Rapier gives:** a sweep for fast bodies, which leaves out triangle meshes unless it is asked for, and not
  between two fast bodies. So a shot is a question about space and not a body.

### Triggers (`physics.triggers`)

- **First:** entering, staying and leaving, boxes and balls, only who counts.
- **Later:** bodies that pass in one step.
- **Test:** ten bodies enter in one step: ten events, in the same order each time, none twice; leaving comes for
  each that entered, also when a body is removed inside.
- **Good when:** 1,000 triggers that nobody touches cost less than 0.1 ms.
- **Rapier gives:** sensors with events.

### Questions about space (`physics.queries`)

- **First:** the first thing on a line, sight between two people, the object under the crosshair.
- **Later:** rays for scripts, free ground.
- **Test:** a slow search through all shapes is the reference; 10,000 random lines give the same answer.
- **Good when:** 1,000 lines through a full cell take at most 1 ms.
- **Rapier gives:** lines and shapes against the whole world, with a filter.

### Ground for paths (`physics.navmesh`)

- **First:** the ground of each cell, joined across edges and doors, the nearest point, on and off, cover, and
  marks such as water, ledges and preferred ways.
- **Later:** obstacles, ground made by the engine.
- **Test:** the house: from every triangle the triangles that can be reached are those of a slow search, also with one
  cell missing or a piece switched off.
- **Good when:** the nearest ground among 25 cells is found in at most 0.01 ms.
- **Bevy and Rapier give:** nothing.

### Graphics systems (`platform.graphics`)

- **First:** the three systems, a clear refusal, shaders that are ready, switching programs, no card at all.
- **Later:** going on after a reset of the driver, a choice between two cards.
- **Test:** the digest runs in every pull request without a card. One picture on each system runs nightly. A
  made-up card without a needed feature leads to the message and to an exit code, not to a crash.
- **Good when:** no frame is longer than 33 ms because of a shader after the first minute.
- **Bevy gives:** the choice of the system and, since 0.19, a way back after a lost card.

### Frames and time (`platform.frame`)

- **First:** the same speed at every rate, smooth motion, a slow machine, a limit, a report.
- **Later:** rest in the background.
- **Test:** a made-up clock gives frames of 1, 7, 16, 100 and 3,000 ms; the number of steps and the place between
  two steps are worked out by hand.
- **Good when:** at a limit of 60, 99 of 100 frames are within 1 ms of 16.7 ms.
- **Bevy gives:** windows, vertical sync and its own fixed step, which is not used: the rules have their own clock.

### Background work and memory (`platform.work`)

- **First:** jobs beside the game, the same result on any number of cores, limits for memory and for the graphics
  card, many open files.
- **Test:** the same walk with 1, 2 and 16 workers and in a shuffled order gives the same state; with a limit of
  half the memory it still finishes.
- **Good when:** the memory lines above are met, and the main thread never waits for a job except at a door.
- **Bevy gives:** pools of threads. **Rapier gives:** the same result on several threads in its strict mode, which
  cannot be used together with its widest vector mode.

## Surveyed projects

- **OpenMW** (public documentation only). The best described open engine for a game of this family. Taken from it
  as ideas: a budget from spare frame time, loading behind doors, a tree of squares for distant land, merging
  distant objects, background work for paths.
- **NVForever, ByroRedux, fnv-rewritten** (public README only). NVForever names Metal, Windows and Linux and says
  nothing on streaming, distance or physics. ByroRedux names Rapier with 60 steps a second, streaming of the grid
  and distant levels. fnv-rewritten names loading behind near doors and a limit in bytes for each frame, without
  numbers. They were read for what an engine needs; no row rests on them for how the game behaves.
- **openfnv** was not opened: [ports/sources.toml](../../ports/sources.toml) leaves out its README, and its code is
  not a source for this map.

## Open questions, by what they block

Each is a `[hypothesis]` in a row, together with the observation that settles it. The first eight are worth an
observation request before the code is written. Questions that only a row for later has are left out here.

| Question | Blocks |
| --- | --- |
| Highest speed of a person, and the time to cross a cell | the aims for loading |
| Order of the three turns of a placed object | `world_streaming.worlds.object_placement` |
| Whether a later plugin replaces a record as a whole | `world_streaming.worlds.mod_changes_combined` |
| Which kinds of collision meet which | `physics.collision.layers` |
| Highest step, height of a jump, gravity | `physics.character.steps_and_slopes`, `jump_and_fall` |
| How a merged distant block leaves out one object | `distant_lod.objects.gone_is_gone` |
| The other fields of the settings file of distant land (#36) | `distant_lod.distance.start_of_the_grid` |
| Which changes of a cell are kept | `world_streaming.changes.changed_objects` |
| Whether a dropped object stays, and how long bodies and casings lie | `world_streaming.changes.new_objects`, `bounded_leftovers` |
| How long the original loads behind a door | `world_streaming.loading.jump_to_a_place` |
| How the damage of an explosion falls with distance | `physics.projectiles.explosions` |
| What the cover value of a triangle means | `physics.navmesh.cover_edges` |
| Whether shelves settle after loading | `physics.bodies.rest_until_touched` |
| How low an opening a crouching person fits through | `physics.character.sneak_height` |
| How far a person can reach | `physics.queries.crosshair_pick` |
| How wide beams and flames are, and how often they hit | `physics.projectiles.beams_and_flames` |
| How long a person lies after a knock, and whether a body keeps its pose over a reload | `physics.ragdoll.knockdown`, `bodies_come_to_rest` |
| How often the noise of distant land repeats | `distant_lod.land.land_colours` |
| From where to where sight is tested | `physics.queries.line_of_sight` |
| How distant land is hidden under the near land | `distant_lod.land.joined_land` |

## Where the first level went

Every id of the first level still leads somewhere: it is an alias of the row that carries it on.

| First level | Now |
| --- | --- |
| `world_streaming.features.world_cells`, `object_placement` | `world_streaming.worlds`, same names |
| `world_streaming.features.cell_streaming` | `world_streaming.loading.cells_around_the_player` |
| `world_streaming.features.background_loading` | `world_streaming.loading.steady_while_loading` |
| `world_streaming.features.world_state` | the set `world_streaming.changes`; alias on `changed_objects` |
| `distant_lod.features.distant_terrain` | `distant_lod.land.distant_terrain` |
| `distant_lod.features.lod_models` | `distant_lod.objects.merged_objects` |
| `distant_lod.features.lod_selection` | `distant_lod.distance.level_by_distance` |
| `physics.features.collision` | the set `physics.collision`; alias on `solid_world` |
| `physics.features.character_movement` | the set `physics.character`; alias on `walking` |
| `physics.features.physics_bodies` | the set `physics.bodies`; alias on `loose_objects` |
| `physics.features.ragdoll` | the set `physics.ragdoll`; alias on `dead_bodies` |
| `physics.features.spatial_queries` | `physics.queries.first_hit` |
| `platform.features.job_scheduling` | `platform.work.background_jobs` |

The other five rows of `platform.features` keep their text: native builds, ownership, launch plan, crash reports
and run log do not belong to this Task. Only their states were brought up to date.

## Sources

Pages of the wikis, the guides and the forum were read as copies in the private archive, saved on 2026-11-21
(see [source-archive.md](../source-archive.md)). The others were read on 2026-12-24. Nothing is quoted. Rows that
name a file under `specs/` rest on a claim there, which names its own page. Every page of the wiki and every such
claim was looked up again on 2026-12-25.

| Name in the rows | Address |
| --- | --- |
| GECK Wiki, *page* | `https://geckwiki.com/index.php?title=<page>` |
| Nexus wiki, LOD Generation | https://wiki.nexusmods.com/index.php/LOD_Generation_For_New_Vegas_and_Fallout_3 |
| fopdoc, *record* (description of the plugin format) | `https://github.com/TES5Edit/fopdoc/blob/master/Fallout3/Records/<record>.md` |
| record layout *record* | `crates/nvdata-records/layouts/fnv/<record>.json`, which names its own sources |
| NifTools nif.xml (description of the model format) | https://github.com/niftools/nifxml |
| NVIDIA tweak guide | https://www.nvidia.com/en-us/geforce/news/new-vegas-tweak-guide/ |
| Modding Linked performance guide | https://performance.moddinglinked.com/falloutnv.html |
| Viva New Vegas, bugfix | https://vivanewvegas.moddinglinked.com/bugfix.html |
| Wasteland Survival Guide, optimizations | https://wastelandsurvivalguide.github.io/docs/optimizations |
| OpenMW documentation | https://openmw.readthedocs.io/en/latest/reference/modding/settings/cells.html, and the pages terrain, physics and navigator beside it |
| Rapier documentation | https://rapier.rs/docs/user_guides/rust/character_controller, and the pages colliders, joints, rigid_body_ccd and determinism beside it |
| Bevy documentation and notes | https://docs.rs/bevy/0.20.1, `https://bevy.org/news/bevy-0-<version>/` |
| Fix Your Timestep | https://gafferongames.com/post/fix_your_timestep/ |
| Interview on Spider-Man | https://blog.playstation.com/2018/09/06/insomniac-interview-the-tech-behind-marvels-spider-man |
| READMEs | https://github.com/LootJunkieAzza/NVForever, https://github.com/matiaszanolli/ByroRedux, https://github.com/m8es/fnv-rewritten |

The fopdoc pages describe Fallout 3. Every field that a row takes from them was looked up in the layouts for New
Vegas in this repository and is there too.
