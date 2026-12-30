---
topic: water
system: records
status: draft
---

# Water: where it is, how high it stands and how a kind of it looks

## Scope

What the records CELL, WRLD and WATR of Fallout 3 and New Vegas say of water: which cell has some, how high it stands, of which kind it is, the water far away, and the look of a kind. The two games have the same fields. Water that is placed as a thing (PWAT, and an activator with a kind of water), what water does to a body, its sounds, and scripts that change it are not here.

The other fields of a cell and of a worldspace are in [cell-world-land](cell-world-land.md), whose claims C4 to C6 and C22 to C26 this page builds on.

## Sources

Nothing is quoted from the pages.

| Page | Address | Saved |
| --- | --- | --- |
| fopdoc, WATR of Fallout 3 | https://tes5edit.github.io/fopdoc/Fallout3/Records/WATR.html | read 2026-12-27 |
| fopdoc, WATR of Fallout: New Vegas | https://tes5edit.github.io/fopdoc/FalloutNV/Records/WATR.html | read 2026-12-27 |
| fopdoc, CELL of Fallout: New Vegas | https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html | read 2026-12-27 |
| fopdoc, WRLD of Fallout: New Vegas | https://tes5edit.github.io/fopdoc/FalloutNV/Records/WRLD.html | read 2026-12-27 |
| GECK Wiki, GetWaterTrait | https://geckwiki.com/index.php?title=GetWaterTrait | 2026-11-21, as claim C3 of [this page](../script/jip-textures-water-weather-worldspace.md) has it |
| GECK Wiki, GetWaterNoiseTexture | https://geckwiki.com/index.php?title=GetWaterNoiseTexture | 2026-11-21, claim C4 there |
| GECK Wiki, GetCellFlag, GetWorldspaceFlag | https://geckwiki.com/index.php?title=GetCellFlag | 2026-11-21 |
| GECK Wiki, WaterType, and the page of the same name in the CreationKit Wiki | https://geckwiki.com/index.php/WaterType and https://ck.uesp.net/wiki/WaterType | only a summary by a web search, 2026-12-27 |
| GECK Wiki, GetWaterImmersionPerc | https://geckwiki.com/index.php?title=GetWaterImmersionPerc | 2026-11-21, claim C2 of [this page](../script/jip-actors-4.md) |

## Claims

**Where water is**

### C1

- claim: A cell has water when the bit 0x02 of its DATA is set. Without that bit its height, its kind and its picture of waves say nothing.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html
- method: read 2026-12-27. That the other fields say nothing then is only our reading of the name of the bit
- tried: rung 1
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A cell without the bit in which the original shows water.

### C2

- claim: A cell that has water and no XCLW, or the largest 32-bit float there, has its water at the usual height of its worldspace: claim C6 of [cell-world-land](cell-world-land.md), for both games.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the pages name the field and no usual height. Rung 2: [water-of-the-files](../observations/water-of-the-files.md): nearly every cell outside is so, and the usual height of the main worldspace of Fallout 3 is that of its river
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A river of Fallout 3 that stands at another height than the DNAM of its worldspace says.

### C3

- claim: A height far below every place, such as the -2147483648 of most rooms with the water bit, says that there is no water in the cell.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: no page says it. Rung 2: [water-of-the-files](../observations/water-of-the-files.md): 44 of 84 marked rooms of New Vegas and 50 of 51 of Fallout 3 say this number, and it is the lowest signed whole number
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A room with this number in which the original shows level water.

### C4

- claim: A height that is no number, is infinite, or is more than 1048576 units above zero counts as not said, and one more than that below zero as none. The limit is a choice of this engine.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: no page says what the original does with such a number
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The original shows water at such a height.

### C5

- claim: A room has level water only where it says a height itself, because it has no worldspace to ask.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: no page says it. Rung 2: [water-of-the-files](../observations/water-of-the-files.md): the rooms of Fallout 3 that are flooded have placed water
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Level water in a room that says no height.

### C6

- claim: A worldspace with the bit 0x08 in PNAM takes its water from the worldspace that WNAM names, and with the bit 0x01 the usual heights.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/WRLD.html
- method: read 2026-12-27. The page names the bits. Which fields each of them covers is only our reading: 0x01 covers DNAM, and 0x08 the kinds, the far height, the mark for no far water and the picture of the waves
- tried: rung 1. Rung 2: [water-of-the-files](../observations/water-of-the-files.md): the four worldspaces with 0x01 are the only ones with a parent and no DNAM, and three of them do not have 0x08
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A worldspace with 0x08 whose own NAM2 the original uses.

### C7

- claim: The kind of the water of a cell is its XCWT, or else the NAM2 of its worldspace, or else the record 0x18 of the first file, which both games have as their plain water. A kind that no plugin has counts as not named.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the pages name both fields and no order. The page of GetCellWaterForm of the GECK Wiki says that a cell outside gives the water of its worldspace. Rung 2: [water-of-the-files](../observations/water-of-the-files.md)
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A cell with an XCWT that shows the water of its worldspace.

### C8

- claim: The picture of the waves is that of the cell (XNAM), or else that of the kind (NNAM), or else that of the worldspace (XNAM).
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the pages name the three fields and no order. Rung 2: [water-of-the-files](../observations/water-of-the-files.md): 73 cells of both games name one, and 12 of these the one that their kind has too
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A cell whose waves are those of its kind although it names another picture.

### C9

- claim: The path of that picture counts from the folder of the game and not from the folder with the pictures.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWaterNoiseTexture
- method: read; page saved 2026-11-21, which says it of the function that reads NNAM. All 232 paths in the two main files begin with the two folders
- tried: rung 1
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: high
- falsified-by: A path in NNAM without the two folders that the original finds.

### C10

- claim: A worldspace has a kind (NAM3) and a height (NAM4) for its water far away, and the bit 0x10 of its DATA says that it has none. The bit 0x08 in DATA of a cell says so for that cell. What a cell says of its own water counts from afar too.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/WRLD.html
- method: read 2026-12-27; the cell on https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html. What is used without NAM3 or NAM4, the kind and the usual height of the worldspace, is only our reading, and so is the last sentence. In the main worldspaces of both games NAM3 is the kind of the near water too, and NAM4 its height
- tried: rung 1
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Far water in a worldspace with the bit, or a lake with a height of its own that is gone from afar.

### C11

- claim: How much of a body is in water is the part of its height that is below the surface.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the page of GetWaterImmersionPerc gives a number from 0 to 1 for how much of the body is in water, and not how it is worked out
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The function gives 0.5 for somebody who does not stand in water up to half of their height.

**How a kind of water looks**

### C12

- claim: ANAM of a WATR is its opacity as one byte.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/WATR.html
- method: read 2026-12-27. That it is in percent is only our reading: no record of the two games has more than 100
- tried: rung 1
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A record with more than 100.

### C13

- claim: The bit 0x02 of FNAM marks water that mirrors, and 0x01 water that does harm.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/WATR.html
- method: read 2026-12-27
- tried: rung 1
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Water without the bit in which the original mirrors a house.

### C14

- claim: The Fresnel amount is the part of the light that is mirrored for somebody who looks straight down. From there it grows to all of it for somebody who looks along the water, with the fifth power of one minus the cosine.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the page of the water type says that a higher Fresnel amount mirrors more at more angles, and gives no formula (read 2026-12-27 as the summary that a web search gives of the page, because the page itself was refused). Rung 2: [water-of-the-files](../observations/water-of-the-files.md): the lowest Fresnel amount of a record is 0.02, which is what real water has straight down
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Water with a Fresnel amount of 0.02 that mirrors half of the light straight down in the original.

### C15

- claim: What the water mirrors is a mix of one colour, that of the reflection, and of the mirror image. The reflectivity is the part of the image in it, from 0 to 1.
- tag: documented
- source: https://geckwiki.com/index.php/WaterType
- method: read 2026-12-27 as the summary that a web search gives of the page, because the page itself was refused. How bright the one colour is, is not said: this engine gives it the light of the place, as it gives it to the colours of shallow and deep water
- tried: rung 1
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Water of the original with a reflectivity of 0 that mirrors a house.

### C16

- claim: The fog above water begins at its near distance, where the water has the shallow colour, and ends at its far one, where it has the deep colour. Both are in units from the surface down. The amount, from 0 to 1, is how much of the ground it hides there. A near distance below 0 is before the surface, so that water is thick from its edge on.
- tag: documented
- source: https://geckwiki.com/index.php/WaterType
- method: read 2026-12-27 as the summary that a web search gives of the page, because the page itself was refused. What a near distance below 0 does is our own reading. This engine counts the way through the water that the light goes and not the depth alone, which is at most half as much again
- tried: rung 1
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Water in the original whose bottom is as clear at 10 metres as at one, with a far distance of 100 units.

### C17

- claim: The fog under water says the same for a camera that is in it.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the pages name the numbers. Rung 2: [water-of-the-files](../observations/water-of-the-files.md)
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A camera in the water in the original that sees farther than the far distance with an amount of 1.

### C18

- claim: A layer of waves goes to where its direction says, in degrees from north over east, and in each second by its speed times the size of its picture.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the page of the water type says that the speed is that of the coordinates of the picture and gives no unit (read 2026-12-27 as the summary that a web search gives of the page, because the page itself was refused). Rung 2: [water-of-the-files](../observations/water-of-the-files.md): directions are from 0 to 360, and speeds from 0.01 to 0.39, which gives the large waters of both games waves of 0.4 to 0.9 metres in a second. Rung 3: [water-wave-size](../observations/water-wave-size.md) is not run yet
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A piece of wood on the water in a picture series of the original beside which the waves go another way.

### C19

- claim: A record without the strengths of its three layers has 1, 0.5 and 0.25.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the pages say that shorter records exist. Rung 2: [water-of-the-files](../observations/water-of-the-files.md): these are the three numbers that most records with strengths have
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An old record whose waves look other than a new one with 1, 0.5 and 0.25.

### C20

- claim: One picture of a layer is as long and wide as the texture coordinate scale of the normals says, in units, times that of the layer in percent, where 0 stands for all of it. The surface rises between two points of the picture by what these differ, from 0 to 1, times the scale of the normals and the strength of the layer.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the page of the water type says that the first two change how large the picture of a layer is, with a warning that this may be wrong, that the strength belongs to the heights of a layer, and that the scale of the normals says how strong the waves look; no unit is given (read 2026-12-27 as the summary that a web search gives of the page, because the page itself was refused). Rung 2: [water-of-the-files](../observations/water-of-the-files.md): the pictures have 256 points along each side, and read like this the largest waters of both games have a mean slope of 0.05 to 0.17, which is that of water in a light wind. One picture is 1,000 units there, which is 14.3 metres. Rung 3: [water-wave-size](../observations/water-wave-size.md) is not run yet
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A picture of the original in which a wave repeats after another distance.

### C21

- claim: A number that is no number, or beyond a million on either side of zero, was never set, and the usual one stands in for it.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: no page says it. Rung 2: [water-of-the-files](../observations/water-of-the-files.md): such numbers are all about -431600000, which is what bytes of 0xCD are, the filling of fresh memory
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A record with such a number on which the original does something with it.

### C22

- claim: Older records have the look in DATA, which has two bytes for the harm in all others, and some end before the strengths of the layers.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/WATR.html
- method: read 2026-12-27; also in the layout of this repository. Both games have such records
- tried: rung 1
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: high
- falsified-by: A record with DATA of 186 bytes and a DNAM.

### C23

- claim: The pictures of waves have heights and not directions: in none of them do the three colours of most points give a direction of the length 1, and the mean of each colour is not that of a surface that lies flat.
- tag: observed
- source: observation:water-of-the-files
- method: counted in the pictures that the main file of each game names, read as data, 2026-12-27
- tried: rung 1: no page says it. rung 2: observation:water-of-the-files
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A picture of waves whose points are directions.

### C24

- claim: The red of the picture is the height, and the sun power is the exponent of the highlight of the sun: of the cosine of the angle between the sun and where the mirrored look goes.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the pages name the sun power, and nothing says what the three colours of the picture are. Rung 2: [water-of-the-files](../observations/water-of-the-files.md): the three colours differ, and in one picture that only a cell names the red is the same everywhere
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two waters of the original with the same record in which only the green of the picture differs, and that move otherwise; or a sun in still water of the original that is not half as wide with a sun power that is four times as large.

## Fields that are not used

They are read by name and nothing in this engine asks for them: four numbers that no page names, the forces of rain and of what falls in (`rain_…`, `displacement_…`), how the waves get weaker with the distance from the camera (`noise_depth_falloff_…`, whose unit no page gives; this engine lets them end by how many of them lie in a pixel), the distortion, the shininess, the multiplier of the reflection, the radius and the brightness of lights, the material (`MNAM`), the sound (`SNAM`), the effect (`XNAM`) and the harm, which belong to a rule of the game, and the related waters (`GNAM`), which no record of the two games sets.

## Open questions

- How long and how high the waves are (C18, C20): [water-wave-size](../observations/water-wave-size.md).
- Whether the original shows water at NAM4 beyond the last cell of a worldspace (C10). This engine shows none there.
- Which colour of the picture is the height (C24).
