---
id: water-of-the-files
spec: records/water
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-27
game: the owner's New Vegas and Fallout 3 data folders, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: none
scenario: none
capture: count-of-water-2026-12-27
runs: 2
reproduced-by: none
---

# Observation: how many cells have water, and what numbers their kinds of it have

## Question

How many cells of the two games have the mark for water, which of them say themselves how high it stands and of which kind it is, what do the others get from their worldspace, and do the numbers of the kinds of water fit the guesses of the spec: a height that stands for none (C2, C3), the opacity (C12), the reflection (C14, C15), the fog (C16), the waves (C18 to C21), and what the pictures of the waves hold (C9, C23)?

## Hypothesis

Nearly every cell outside takes the height of its worldspace. The largest and the lowest number stand for something else than a height. Every number of a kind is in the range that its name lets one expect, or was never set.

## Tried above

- rung 1: the pages name every field and most numbers of a kind. They do not say what a cell without a height has, in which order the kinds of cell and worldspace count, in which unit the numbers of the waves are, and what the three colours of a picture of waves are.

## Inputs

Run `cargo xtask game-data` on a machine that has the games, as [the page of the lane](../../docs/features/game-data-lane.md) says, and take the report on every original file. Its table on the start of the game counts the cells and the kinds with the code that the engine uses. It prints counts under fixed words, and no name of a thing or of a file.

The ranges of the numbers and what the pictures hold are from a second reading, which used `nvdata_esm`, `nvdata_records`, `nvdata_bsa` and `nvdata_dds` and printed numbers alone.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| cells with the mark | count | cells | Cells whose DATA has the bit 0x02, outside and rooms |
| the height of a cell | count | cells | No XCLW, the largest 32-bit float, the lowest signed whole number, or another number |
| kinds | count | records | WATR records, how many of them some cell has, and how long the subrecord with the look is |
| the numbers of a kind | float | the unit of the field | The lowest and the highest one that is set, and how many are not |
| the pictures of waves | count | files | How many there are, their sizes, how long a direction is that the three colours of a point give, and how much two points beside each other differ |
| placed water | count | references | References to a PWAT, and to an ACTI that names a kind of water |

## Expected

No height but the two special ones is far from the land of its cell. All directions are from 0 to 360 degrees. Opacity goes to 100, and the other amounts go to 1.

## Proved wrong by

Many cells outside with a height that is neither their land's nor a special one, directions above 360, or pictures whose colours give directions of the length 1.

## Result

Supported. Read on 27 December 2026 as data, with the main plugin of each game alone. New Vegas first, Fallout 3 second.

**The cells**

| What | Of which | New Vegas | Fallout 3 |
| --- | --- | ---: | ---: |
| cells | all | 30,497 | 42,410 |
| outside with the mark | all | 30,109 | 41,988 |
| | no height | 0 | 34,841 |
| | the largest 32-bit float | 29,672 | 6,822 |
| | a height of their own | 437 | 325 |
| | a kind of their own | 384 | 107 |
| rooms with the mark | all | 84 | 51 |
| | -2147483648 | 44 | 50 |
| | the largest 32-bit float | 3 | 0 |
| | a height of their own | 37 | 1 |
| cells with a picture of waves of their own | all | 37 | 36 |

Nearly every cell outside has the mark, and most of them have all their land above the water, so the mark alone says little. The largest lake of New Vegas has 412 cells that say the same height, and 349 of them name its kind. The river of Fallout 3 has no height in its cells: they get that of the worldspace.

In the main worldspace of New Vegas the water is over some land in 767 cells, and in that of Fallout 3 in 3,217. In both of them the height and the kind of the far water (NAM4 and NAM3) are those of the near water.

**The kinds**

| What | New Vegas | Fallout 3 |
| --- | ---: | ---: |
| kinds | 78 | 53 |
| kinds that a cell names | 21 | 10 |
| look in DNAM, 196 bytes | 69 | 41 |
| look in DNAM, 184 bytes, without the strengths of the waves | 1 | 1 |
| look in DATA, 186 bytes | 8 | 11 |
| kinds with the bit 0x02 of FNAM | 34 | 13 |

| Number | From | To |
| --- | ---: | ---: |
| opacity | 0 | 100 |
| reflectivity | 0 | 1 |
| Fresnel amount | 0.02 | 0.86 |
| sun power | 0 | 1,000 |
| near distance of the fog above | -1,000 | 1,000 |
| far distance of the fog above | 0 | 1,000 |
| scale of the normals | 0.2 | 26 |
| texture coordinate scale of the normals | 101 | 1,500 |
| the same of a layer, in percent | 0 | 200 |
| direction of a layer | 0 | 360 |
| strength of a layer | 0 | 1 |

The scale of the normals, the directions and the speeds of three to five kinds of each game are about -431600000, which is what bytes of 0xCD are, or so close to 0 that they are no number of an author. Of the strengths of the waves 1, 0.5 and 0.25 are the most frequent three: 16 of 69 kinds in New Vegas and 9 of 41 in Fallout 3.

**The pictures of waves**

| What | New Vegas | Fallout 3 |
| --- | ---: | ---: |
| fields that name one | 121 | 111 |
| of them with the two folders in front | 121 | 111 |
| different pictures, all of them there | 7 | 6 |
| pictures of 256 by 256 points, not compressed, with all smaller sizes | 7 | 6 |

The share of the points whose three colours give a direction of about the length 1 is 0 to 0.05 in most pictures and never above 0.65, and the mean of blue is 96 to 151 of 255, where a picture of directions of a level surface has nearly 255. Red differs from one point to the next by 1.5 to 7.9 of 255. One picture of New Vegas, which only cells name, has no red at all.

**The same with the add-ons of both games, and of both games in one** (Tale of Two Wastelands), as the engine reads them. These are the lines of the report of the lane.

| What | New Vegas | Fallout 3 | Both in one |
| --- | ---: | ---: | ---: |
| cells with the mark, outside and rooms | 44,128 | 50,238 | 94,376 |
| cells outside with water | 44,025 | 50,155 | 94,278 |
| of them with all their land above it | 40,193 | 40,362 | 80,598 |
| cells that say themselves how high it stands | 494 | 492 | 955 |
| rooms with water, and marked rooms without | 46, 57 | 5, 78 | 27, 71 |
| kinds, and those that some cell has | 83, 26 | 62, 15 | 90, 45 |
| kinds whose look is read | 83 | 62 | 90 |
| pictures of waves in cells, and missing ones | 6, 0 | 4, 0 | 6, 0 |
| worldspaces with water far away | 28 | 42 | 68 |

Both in one have fewer rooms with the mark than each game alone, because their patches take it away: from 62 of the 103 rooms of New Vegas, and 24 of those state a height.

Every kind has a number in each of the four fields without a name. The other numbers that nothing uses are set in nearly all kinds too: the forces of rain and of what falls in, the distortion, the shininess, the radius and the brightness of the lights, the multiplier of the mirror image in 70 and 51, and the distance at which the waves end. The distance at which they get weaker is above 0 in 4 and 5.

**What a worldspace takes from its parent.** 17 worldspaces of New Vegas and 30 of Fallout 3 have a parent, add-ons included. Four of them, all of Fallout 3, have the bit 0x01 of PNAM, and those four are the only ones without DNAM. Three of the four do not have the bit 0x08, so it is the first bit that brings the usual height of the water with it. The bit 0x08 is set in one worldspace, which names no kind of water itself.

**Water that is placed as a thing**, which the spec leaves out: 102 references to a PWAT in New Vegas and 259 in Fallout 3, 24 and 65 of them in the main worldspace, and 893 and 1,326 to an activator with a kind of water. The models of the PWAT records, 29 and 56 of them, are level rectangles of two triangles and some discs.
