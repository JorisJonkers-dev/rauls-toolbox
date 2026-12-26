# Wind, and plants with a shape

Status: accepted by the owner's request of 26 December 2026. The numbers marked "aim" are not measured yet.

The owner asked for things that swing in the wind: grass, trees, flags and more, as mods do it for the original games. And
the flat pictures of plants in the original files should become solid. This page says how. It adds to
[original-places.md](original-places.md) (package V9, grass and trees as the files have them) and to
[graphics.md](graphics.md) (the looks, the presets and the costs).

## The rules

1. **Everything is made on the player's machine from the player's files.** Nothing of a game is shipped, and no solid shape made
   from one enters this repository. Tests use plants and flags that code makes.
2. **One wind.** Grass, trees, flags, signs, lamps, smoke, rain and water ask the same function for the wind at a place and a
   time. So a gust that bends the grass moves the flag behind it a moment later.
3. **It only looks.** Nothing here is saved, sent to other players or felt by a body in the game. The strength and the direction
   come from the weather, which counts and is the same for everybody (P37).
4. **What a file moves, we do not move again.** A model with a movement of its own plays that.
5. **The look Original keeps the pictures flat** and moves only what the original moves. The look Enhanced has all of this.
   Each part has a setting, and off is always possible.

## The wind at a place

A pure function of the place, the time and the weather gives a direction and a strength. It has three parts:

- **the steady wind**: the direction and the speed of the weather that is on;
- **gusts**: two soft waves of strength that travel with the wind, one about 40 metres long and one about 12. At a wind of 0
  there are none. In a storm they come faster and closer together;
- **flutter**: a small, fast tremble with its own beat for each leaf, blade and corner of cloth, from its place.

Indoors the wind is 0 unless a place says otherwise. Behind a hill or a house it is the same as in front of it; shelter is left
out for now. The rule stands in plain Rust with its tests, and the same rule stands in one piece of shader that every part of the
backend uses. A test compares the two at a thousand places.

People near grass push it aside (`land.grass_bends`). Shots and explosions make a short gust when fights exist.

## What moves, and how

| Kind | What it is | How it moves | How the engine knows |
| --- | --- | --- | --- |
| Grass | What a land texture lists | Each blade bends from its root and keeps its length | It comes from a grass record |
| Bush | A model of leaves on cards | The whole bends a little from its foot, and the leaves flutter | A property of leaves or tall grass in the model, or most of its surface is cut out of a texture and it has no hard solid |
| Tree | A tree record, or a model with a trunk | The trunk sways slowly, the branches follow later, the leaves flutter | The record; its numbers for rocking and rustling `[documented]` (fopdoc, TREE) |
| Cloth | Flags, banners, awnings, curtains, tents, tarps, washing | A wave runs from the fastened edge to the free one. It hangs down when the wind is weak | The material "cloth" of its solid `[documented]` (the public description of the model format), or a mark |
| Hanging thing | Signs, lamps, traffic lights, chimes, chains | It swings about the point from which it hangs, and calms down again | A joint in its solid, or a mark |
| Line | Cables and ropes between two points | It sways in its middle and stays fixed at both ends | A mark |
| Own movement | A model that has its movement in the file | As the file says | A controller in the model |

**Marks.** Many files will say too little. How many do is an open question: `wind-model-counts` asks the player's files for the
number of models with the material cloth, with a joint, with a movement of their own, and with leaves on cards. For the rest there
is a small text file that a player, a mod or Raul can write, one line for each model:

```toml
[[model]]
file = "clutter/made-up/banner.nif"
moves = "cloth"            # cloth, hanging, line, bush, tree, or still
fastened = "left"          # top, left, right, bottom, or corners
stiff = 0.3                # 0 is silk, 1 is a board
```

`moves = "still"` stops a thing that our rule moves by mistake. Files of several mods are stacked in the order of the mods, and the
last one wins, as with everything else. Lamps that hang take their light with them, so the light on the wall swings too.

**Cloth has too few corners.** A flag in the files can be two triangles. When it is loaded, such a surface is cut into a grid of
at least 12 by 8, which keeps the picture on it. Its both sides are drawn, and light shines through it a little.

**Movement in files.** The reader of movements (in `nvdata-nif`) has places, turns and sizes today. Mods for flags and market cloth
often change the shape itself, corner by corner, with a controller that is named and not read yet. Reading it comes first,
because then those mods work as they are.

## From a flat picture to a solid plant

The original draws a tuft of grass as two crossed cards with a picture of the whole tuft. From the side one sees the cards. A
solid tuft is made once from the same picture:

1. **Find the blades.** The mask of what is not see-through is read from the lower edge up, row by row. A run of filled pixels
   that touches a run of the row below belongs to the same blade. A run that splits makes a branch. A small island that touches
   nothing, such as a flower, becomes a small card of its own.
2. **Make each blade a ribbon** of three to five steps along its middle line, as wide as the mask is there, with a fold along the
   middle, so that light falls differently on its two halves.
3. **Take it out of the plane.** Each blade gets a lean and a place in the depth from its number, inside the circle of the tuft.
   Seen from the front of the card, the tuft still has the outline of the picture, within a few pixels. From the side and from
   above it is a tuft and no longer two cards.
4. **Colours stay those of the picture**: each corner keeps its place in it. So a texture mod for grass changes the solid grass too.

**Leaves of bushes and trees** stay cards near the camera, but bent ones: a card becomes a grid of 4 by 4 whose height comes
from how far a pixel is from the edge of the mask, so a leaf is a shallow bowl and a twig is round. All leaves of a crown take the
direction of a ball around it for the light, which makes a crown soft and round and not a heap of plates.

**A tree of a tree record** has a file that only the tree program reads, and no public page describes it (`tree-file-layout`). Until
then V9 draws two crossed cards. A solid tree is made from what the files do have: the picture of the whole tree, and the picture
of its leaves:

1. The lower, narrow part of the mask is the trunk. Its middle line and the distance to the edge give a round trunk that gets
   thinner, and where the mask splits, branches.
2. The rest is the crown. The outline turned around the middle line gives a volume, and leaves from the leaf picture fill it,
   more at the outside, with the colours of the picture at that height.
3. The size is that of the record.

It will not be the tree of the original from every side. From where the picture was taken it is close, and from the others it is a
tree. When the tree file can be read, that takes its place.

**Where it is used.** Near the camera only. A solid plant fades into the card of the same plant with small dots over a few metres,
because both have the same outline. The shapes are made in the background when a plant is first seen, and kept in the cache of the
engine, which may be emptied at any time. They are made anew when the picture changes.

A picture that this does not fit keeps its cards: one without see-through pixels, one whose mask is a single block, and one with
more than 40 blades. Raul's report names these.

## Settings

| Name | Steps | Original | Enhanced: Low, Medium, High, Ultra |
| --- | --- | --- | --- |
| Wind animation (`graphics.wind-animation`) | Off, Plants, Everything | Plants | Everything on all |
| 3D plants (`graphics.plants-3d`) | Off, Grass, Grass and trees | Off | Off; Grass; Grass and trees; Grass and trees |
| 3D plants distance (`graphics.plants-3d-distance`) | 5 to 60 metres | — | —, 12, 20, 35 |

Grass density and Grass distance come with #677.

## What it costs

| What | Aim at the middle class, 1920 by 1080 | How it stays there |
| --- | --- | --- |
| Wind on everything | 0.1 ms | A few sums for each corner. Bones and joints are not used |
| Solid grass | 0.5 ms | At most 12 blades for each tuft and 90 triangles, only near the camera; it takes the time of the cards that it replaces |
| Solid trees | 0.4 ms | At most 2,500 triangles for each tree, one batch for each kind |
| Cloth and hanging things | 0.1 ms | At most 200 at once, the nearest first |
| Making a shape | nothing in a frame | On another thread, about 5 ms for each picture, once |

Shadows use the same movement, else a shadow stands still below grass that moves. So does the picture of the movement that
smoothing over time needs (#607, #610).

## Mods

- **Grass and plant mods** for either game are textures, models and plugins. They work without anything special, because every rule
  here reads the files that win.
- **Mods that move trees, flags or cloth** do it with movements in the model files. They play as made (package N2).
- **Mods that change the engine of the original** to make grass swing more, or to light it at each corner, do not run here. What they
  give is here as a setting.
- **A mod for this engine** ships a file with marks, and can ask for the wind at a place and make a gust (a later version of the
  interface of code mods).

## The work

| Package | What | Where | Needs |
| --- | --- | --- | --- |
| N1, #689 | The wind: the rule, the shared piece of shader, the weather that feeds it | `engine/crates/nvengine-wgpu-seam/`, `engine/crates/nvengine-places/src/wind/` | #677, which writes the first form of it; #592 |
| N2, #683 | Shapes that change: the reader of that controller, its writer for tests, and playing it | `crates/nvdata-nif/`, `engine/crates/nvengine-assets/`, `specs/nif/` | none |
| N3, #690 | What moves: the rule from the files, the marks and their stacking, the count for the report | `crates/nvsim-scenery/src/moving/`, `crates/nvdev-systest/` | none |
| N4, #691 | Cloth, hanging things and lines in the picture, with their lamps | a new `engine/crates/nvengine-wgpu-moving/`, `engine/crates/nvengine-places/src/moving/` | N1, N3 |
| N5, #684 | From a picture to solid blades, bent leaves and a tree: pure functions over a mask | a new `crates/nvdata-shapes/` | none |
| N6, #692 | Solid grass and trees in the picture, the fade to the cards, the cache | `engine/crates/nvengine-wgpu-plants/` | #677, N5 |

N2, N3 and N5 can be built at once and now: they touch none of the files of the graphics packages that are in work.

## Choices that can still change

| What | Now | The other way |
| --- | --- | --- |
| Original look | Flat plants; only plants move, as in the original | Everything as in Enhanced |
| How a flag moves | A wave by a formula | A sheet that is worked out corner by corner, for the nearest few. It costs more and can come later |
| Solid trees from their picture | Yes, until the tree file can be read | Cards until then |
| Where marks come from | Files of players and mods, and what Raul finds by rule | A list for both games in this repository. It would hold names of game files, so it needs a decision of its own |

## For observation

- `wind-model-counts`: over the models of a player's own copy, how many have the material cloth, a joint, a movement of their own
  (and of which kind), leaves on cards, and a tree file. Numbers only.
