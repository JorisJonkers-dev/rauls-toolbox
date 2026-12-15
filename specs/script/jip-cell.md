---
topic: jip-cell
system: script
status: draft
---

# JIP LN NVSE script functions: cells

## Scope

The functions of the JIP LN plugin filed under the cell family, in the order of the register: buffered cells, climate, imagespace, lighting, water, flags, owner, moving and placing, and the cell events. 25 names.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetBufferedCells | https://geckwiki.com/index.php?title=GetBufferedCells | 2026-11-21 |
| GECK Wiki, GetCellBuffered | https://geckwiki.com/index.php?title=GetCellBuffered | 2026-11-21 |
| GECK Wiki, GetCellClimate | https://geckwiki.com/index.php?title=GetCellClimate | 2026-11-21 |
| GECK Wiki, SetCellClimate | https://geckwiki.com/index.php?title=SetCellClimate | 2026-11-21 |
| GECK Wiki, GetCellImageSpace | https://geckwiki.com/index.php?title=GetCellImageSpace | 2026-11-21 |
| GECK Wiki, GetCellLightingTemplate | https://geckwiki.com/index.php?title=GetCellLightingTemplate | 2026-11-21 |
| GECK Wiki, SetCellLightingTemplate | https://geckwiki.com/index.php?title=SetCellLightingTemplate | 2026-11-21 |
| GECK Wiki, GetCellCoords | https://geckwiki.com/index.php?title=GetCellCoords | 2026-11-21 |
| GECK Wiki, GetCellFlag | https://geckwiki.com/index.php?title=GetCellFlag | 2026-11-21 |
| GECK Wiki, SetCellFlag | https://geckwiki.com/index.php?title=SetCellFlag | 2026-11-21 |
| GECK Wiki, GetCellNoiseTexture | https://geckwiki.com/index.php?title=GetCellNoiseTexture | 2026-11-21 |
| GECK Wiki, SetCellNoiseTexture | https://geckwiki.com/index.php?title=SetCellNoiseTexture | 2026-11-21 |
| GECK Wiki, GetCellNorthRotation | https://geckwiki.com/index.php?title=GetCellNorthRotation | 2026-11-21 |
| GECK Wiki, GetCellWaterForm | https://geckwiki.com/index.php?title=GetCellWaterForm | 2026-11-21 |
| GECK Wiki, SetCellWaterForm | https://geckwiki.com/index.php?title=SetCellWaterForm | 2026-11-21 |
| GECK Wiki, GetCellWaterHeight | https://geckwiki.com/index.php?title=GetCellWaterHeight | 2026-11-21 |
| GECK Wiki, SetCellWaterHeight | https://geckwiki.com/index.php?title=SetCellWaterHeight | 2026-11-21 |
| GECK Wiki, GetOwnerOfCell | https://geckwiki.com/index.php?title=GetOwnerOfCell | 2026-11-21 |
| GECK Wiki, GetExteriorCell | https://geckwiki.com/index.php?title=GetExteriorCell | 2026-11-21 |
| GECK Wiki, GetPCMovedCell | https://geckwiki.com/index.php?title=GetPCMovedCell | 2026-11-21 |
| GECK Wiki, GetZone | https://geckwiki.com/index.php?title=GetZone | 2026-11-21 |
| GECK Wiki, MoveToCell | https://geckwiki.com/index.php?title=MoveToCell | 2026-11-21 |
| GECK Wiki, PlaceAtCell | https://geckwiki.com/index.php?title=PlaceAtCell | 2026-11-21 |
| GECK Wiki, OnCellEnter | https://geckwiki.com/index.php?title=OnCellEnter | 2026-11-21 |
| GECK Wiki, OnCellExit | https://geckwiki.com/index.php?title=OnCellExit | 2026-11-21 |

## Claims

**Buffered cells**

### C1

- claim: `GetBufferedCells` takes getInteriors (0 or 1) and returns an array of the cells now held in memory: the interior cells when getInteriors is non-zero and the exterior cells otherwise. `GetCellBuffered` is called on a reference, takes cell (optional) and returns 1 when that cell with its contents is in memory; without cell it asks about the cell the caller stands in.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBufferedCells
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetCellBuffered (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The player's current cell is missing from the array that `GetBufferedCells` returns for its kind.

**Cell properties**

### C2

- claim: `GetCellClimate` takes cell and returns its climate; `SetCellClimate` takes cell and climate. `GetCellImageSpace` takes cell and returns its imagespace. `GetCellLightingTemplate` takes cell and returns its lighting template; `SetCellLightingTemplate` takes cell and lightingTemplate.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCellClimate
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetCellClimate (saved 2026-11-21), https://geckwiki.com/index.php?title=GetCellImageSpace (saved 2026-11-21), https://geckwiki.com/index.php?title=GetCellLightingTemplate (saved 2026-11-21), https://geckwiki.com/index.php?title=SetCellLightingTemplate (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetCellClimate`, `GetCellClimate` for the same cell returns the earlier climate.

### C3

- claim: `GetCellCoords` takes cell, an exterior cell, and returns a string map with the keys "x" and "y" holding the grid coordinates of that cell. It came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCellCoords
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The map holds other keys than x and y, or the values do not match the cell's grid position.

### C4

- claim: `GetCellFlag` takes cell and flagID (0 to 16) and returns 1 or 0; `SetCellFlag` takes cell, flagID and doSet (0 or 1). The flags are 0 interior cell, 1 has water, 2 inverted fast travel behaviour, 3 no water in the far view, 5 public place, 6 changed by hand, 7 behaves like an exterior, 8 ambient colour, 9 directional colour, 10 fog colour, 11 fog near, 12 fog far, 13 directional rotation, 14 directional fade, 15 clip distance and 16 fog power. The pages give the names only and say nothing of what a set flag does. They list no flag 4.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCellFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetCellFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Flag 0 of an exterior cell returns 1.

### C5

- claim: `GetCellNoiseTexture` takes cell and returns the path of its water noise texture as a string; `SetCellNoiseTexture` takes cell and texturePath, counted from the game's main folder, not from the textures folder. The page warns that giving a cell without water a noise texture makes the game crash.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCellNoiseTexture
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetCellNoiseTexture (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A path relative to the textures folder is accepted by `SetCellNoiseTexture` and the texture shows.

### C6

- claim: `GetCellNorthRotation` (version 56.85) takes interiorCell and returns, as a float, the rotation of the cell's north marker, or 0 when the cell has none.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCellNorthRotation
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An interior cell with no north marker returns a value other than 0.

**Water and owner**

### C7

- claim: `GetCellWaterForm` takes cell (optional) and gives the cell's water type, using the player's cell when none is passed; for an exterior cell it returns the water of its worldspace. `GetCellWaterHeight` takes cell (optional, the player's cell otherwise) and returns its water height as a float. `SetCellWaterHeight` takes height and cell (optional, the player's cell otherwise); the page marks it as needing testing. `SetCellWaterForm` takes cell and waterForm. `GetCellWaterForm`, `GetCellWaterHeight` and `SetCellWaterHeight` came from the older Lutana plugin; `SetCellWaterForm` did not.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCellWaterForm
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetCellWaterForm (saved 2026-11-21), https://geckwiki.com/index.php?title=GetCellWaterHeight (saved 2026-11-21), https://geckwiki.com/index.php?title=SetCellWaterHeight (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetCellWaterForm` on an exterior cell returns a water form other than that of its worldspace.

### C8

- claim: `GetOwnerOfCell` takes cell and returns the NPC or faction that owns it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetOwnerOfCell
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A cell owned by a faction returns an NPC.

**Finding cells**

### C9

- claim: `GetExteriorCell` takes worldspace, coordX and coordY (integers) and returns the cell at that grid position of the worldspace. `GetPCMovedCell` returns 1 when the player has entered another cell since the same script last called it, which includes stepping between neighbouring exterior cells. `GetZone`, called on a reference, gives the encounter zone of the cell that contains it; a cell need not have one, so the result should be checked with `IsFormValid`. `GetZone` came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetExteriorCell
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetPCMovedCell (saved 2026-11-21), https://geckwiki.com/index.php?title=GetZone (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetPCMovedCell` returns 0 right after the player stepped from one exterior cell into the next.

**Moving and placing**

### C10

- claim: `MoveToCell` is called on a reference and takes cellOrWorldspace, posX, posY and posZ and moves the caller to that place, returning 1 on success; unlike the plain move command it needs no marker reference. `PlaceAtCell` takes baseObject, count, cellOrWorld, posX, posY and posZ and creates the object at that place, returning the placed object; the plain command needs a calling reference as the place.
- tag: documented
- source: https://geckwiki.com/index.php?title=MoveToCell
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=PlaceAtCell (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `PlaceAtCell` with a cell and a position leaves the object elsewhere.

**Cell events**

### C11

- claim: `OnCellEnter` and `OnCellExit` are events on the player changing cells; the handler, a user-defined function, receives one argument, the cell entered or the cell left. The pages show them two ways: the syntax line writes the name as a function that takes the handler, while every example registers the handler through the extender's `SetEventHandler` with the name as the event's name, optionally with a first-argument filter that is a cell or a form list of cells. Both came from the older Lutana plugin. Crossing from one exterior cell to the next raises `OnCellEnter`, yet an exterior cell used as the filter never matches, the page notes.
- tag: documented
- source: https://geckwiki.com/index.php?title=OnCellEnter
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=OnCellExit (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The handler is not called when the player walks across an exterior cell border, or a call written as the syntax line shows compiles and registers the handler.

## Compatibility notes

Cells are passed as references or forms; ADR 0049 widens them and nothing on these pages depends on their width. The grid coordinates are plain integers.

## Open questions

- What does the cell flag id 4 stand for? The page lists ids 0 to 3 and 5 to 16.
