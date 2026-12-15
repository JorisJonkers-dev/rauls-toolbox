---
topic: xnvse-cells-and-references
system: script
status: draft
---

# xNVSE script functions: cells, references in cells, doors, locks and ownership

## Scope

The functions of the script extender that walk the references of loaded cells, test whether a reference lies in a grid of cells, and read cells, worldspaces, doors, keys and owners of a reference. The array forms of the cell scans are in xnvse-arrays-3.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetFirstRef | https://geckwiki.com/index.php?title=GetFirstRef | 2026-11-21 |
| GECK Wiki, GetNextRef | https://geckwiki.com/index.php?title=GetNextRef | 2026-11-21 |
| GECK Wiki, GetFirstRefInCell | https://geckwiki.com/index.php?title=GetFirstRefInCell | 2026-11-21 |
| GECK Wiki, GetNumRefs | https://geckwiki.com/index.php?title=GetNumRefs | 2026-11-21 |
| GECK Wiki, GetNumRefsInCell | https://geckwiki.com/index.php?title=GetNumRefsInCell | 2026-11-21 |
| GECK Wiki, GetGridsToLoad | https://geckwiki.com/index.php?title=GetGridsToLoad | 2026-11-21 |
| GECK Wiki, GetInGrid | https://geckwiki.com/index.php?title=GetInGrid | 2026-11-21 |
| GECK Wiki, GetInGridInCell | https://geckwiki.com/index.php?title=GetInGridInCell | 2026-11-21 |
| GECK Wiki, GetParentCell | https://geckwiki.com/index.php?title=GetParentCell | 2026-11-21 |
| GECK Wiki, GetParentWorldspace | https://geckwiki.com/index.php?title=GetParentWorldspace | 2026-11-21 |
| GECK Wiki, GetParentCellOwner | https://geckwiki.com/index.php?title=GetParentCellOwner | 2026-11-21 |
| GECK Wiki, GetTeleportCell | https://geckwiki.com/index.php?title=GetTeleportCell | 2026-11-21 |
| GECK Wiki, GetLinkedDoor | https://geckwiki.com/index.php?title=GetLinkedDoor | 2026-11-21 |
| GECK Wiki, IsLoadDoor | https://geckwiki.com/index.php?title=IsLoadDoor | 2026-11-21 |
| GECK Wiki, SetDoorTeleport | https://geckwiki.com/index.php?title=SetDoorTeleport | 2026-11-21 |
| GECK Wiki, GetOpenKey | https://geckwiki.com/index.php?title=GetOpenKey | 2026-11-21 |
| GECK Wiki, SetOpenKey | https://geckwiki.com/index.php?title=SetOpenKey | 2026-11-21 |
| GECK Wiki, GetOwner | https://geckwiki.com/index.php?title=GetOwner | 2026-11-21 |
| GECK Wiki, IsOwned | https://geckwiki.com/index.php?title=IsOwned | 2026-11-21 |
| GECK Wiki, HasOwnership | https://geckwiki.com/index.php?title=HasOwnership | 2026-11-21 |
| GECK Wiki, GetCrosshairRef | https://geckwiki.com/index.php?title=GetCrosshairRef | 2026-11-21 |
| GECK Wiki, GetSelfAlt | https://geckwiki.com/index.php?title=GetSelfAlt | 2026-11-21 |
| GECK Wiki, GetLocalRefIndex | https://geckwiki.com/index.php?title=GetLocalRefIndex | 2026-11-21 |
| GECK Wiki, GetHeadingAngleX | https://geckwiki.com/index.php?title=GetHeadingAngleX | 2026-11-21 |
| GECK Wiki, HasEffectShader | https://geckwiki.com/index.php?title=HasEffectShader | 2026-11-21 |

## Claims

**Walking references**

### C1

- claim: `GetFirstRef` takes three optional arguments, FormTypeID (integer), CellDepth (integer) and IncludeTakenRefs (flag), and returns the first reference in the player's current cell that matches, or 0 when there is none. It comes from the Fallout 3 script extender. Without a type every reference matches. Besides the ordinary form type codes, 200 stands for all actors and 201 for all inventory items.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFirstRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call with 200 in a cell that holds a creature and no characters returns 0.

### C2

- claim: The cell depth widens the scan in exteriors to the cells around the player's: depth 1 covers the 3 by 3 block of cells and depth 2 the 5 by 5 block. The page words both as the current cell plus 8 and plus 25 neighbours; 25 is the size of the whole block, so one of the two numbers on the page is off by one.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFirstRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With depth 2 a reference three cells away is returned.

### C3

- claim: By default the scan leaves out the inactive remains of items that an actor picked up; IncludeTakenRefs set to 1 includes them. Dead and disabled references are returned, so a script that wants living, enabled actors tests for that itself.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFirstRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A disabled reference is never returned by a scan of its cell.

### C4

- claim: `GetNextRef` takes nothing and returns the next reference of the scan that the last `GetFirstRef` or `GetFirstRefInCell` began, with the same filter, or 0 when none is left. A scan must be finished in the frame it began: the first call stands before a loop, the next call inside it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNextRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A second scan started inside the loop leaves the outer scan intact.

### C5

- claim: `GetFirstRefInCell` takes Cell (cell form) and then the three optional arguments of `GetFirstRef`. It starts the same scan in the named cell instead of the player's. When that cell is not loaded, only its persistent references are found.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFirstRefInCell
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a cell that is not loaded the scan returns a non-persistent reference.

### C6

- claim: `GetNumRefs` takes formType, cellDepth and includeTakenRefs, all optional, and returns the number of references the matching scan would visit in the loaded cells around the player. A depth of -1 means the game's setting for the number of cells kept loaded. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumRefs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The number differs from the count of a `GetFirstRef` loop with the same arguments.

### C7

- claim: `GetNumRefsInCell` takes cell (cell form) and then the same three optional arguments, and counts in the named cell.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumRefsInCell
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The number differs from the count of a `GetFirstRefInCell` loop with the same arguments.

### C8

- claim: With type 0 or no type the player may be counted when inside the scanned cells. With type 42, the code of characters, the player is left out, although the player's base form has that type.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumRefs
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetNumRefsInCell (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A count with type 42 in the player's cell includes the player.

### C9

- claim: Leaving out taken references is faulty in the original: with IncludeTakenRefs not set, more is left out than items that were picked up. Known cases are references whose scale was changed by script and references that were disabled at least once.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumRefs
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetNumRefsInCell (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the flag unset, a reference that was disabled and enabled again is counted.
- engine: unknown: needs observation

### C10

- claim: The two counting pages describe a further argument, maxDistance, that drops references farther than that distance from the calling reference (0 or absent: no limit; works only for references loaded near the player). Their syntax lines do not show this argument or a calling reference, so its place in the argument list is not documented.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumRefs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A call with a fourth argument compiles and limits the count by distance.

**Grids**

### C11

- claim: `GetGridsToLoad` takes nothing and returns, as an integer, the value in effect of the game's setting for how many cells across stay loaded around the player.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetGridsToLoad
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The value differs from the uGridsToLoad setting in use.

### C12

- claim: `GetInGrid` takes Target (reference) and the optional CellDepth (integer, default 0) and IncludeTakenRefs (flag) and returns 1 when the target lies within the block of cells of that depth around the player's cell. Depth -1 means the loaded-cells setting. It also works when the player is in an interior.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetInGrid
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With depth 0 a target in a neighbouring exterior cell gives 1.

### C13

- claim: A note on the page of `GetInGrid` describes where "the reference" sits in the grid: for depth 1 in the middle cell of an edge of the 3 by 3 block rather than in its centre, for depth 2 one cell in from the edge. Taken literally the checked block is not centred on the player's cell. The note is unclear about which reference it means.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetInGrid
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An observation with a target two cells north and two cells south of the player at depth 1 shows the block's real position.

### C14

- claim: `GetInGridInCell` takes Center (cell form), Target (reference) and the optional CellDepth and IncludeTakenRefs, and makes the same test around the named cell. An exterior cell form is only valid while it lies within the loaded grid; calling with one that is not loaded makes the original crash.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetInGridInCell
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call with a loaded exterior cell and a target in it returns 0.
- engine: do not reproduce: the fixed behaviour is the target

**Cells, worldspaces and doors**

### C15

- claim: `GetParentCell`, short form `gpc`, is called on a reference and returns the cell it is in. `GetParentWorldspace`, short form `gpw`, returns the worldspace it is in. Both take nothing and come from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetParentCell
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetParentWorldspace (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetParentCell` on the player in an interior returns another cell than the one the player stands in.

### C16

- claim: `GetParentCellOwner`, short form `GetCellOwner`, is called on a reference and returns the owner of the cell the reference is in, as a base form. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetParentCellOwner
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In a cell owned by a faction the call returns 0.

### C17

- claim: `GetTeleportCell` is called on a door reference and returns the cell the door leads to. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetTeleportCell
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call on a door that leads into an interior returns the door's own cell.

### C18

- claim: `GetLinkedDoor` is called on a door reference and returns the door reference it is paired with for travel in both directions. It comes from the Fallout 3 script extender. The page names a later function of another plugin as its safer successor.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLinkedDoor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The linked door of the linked door is not the first door.

### C19

- claim: `IsLoadDoor` is called on a reference and returns 1 when it is a door that leads to another cell.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsLoadDoor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call on an ordinary inner door returns 1.

### C20

- claim: `SetDoorTeleport` is called on a load door and takes TargetDoor (reference) and four optional floats, X, Y, Z and Rotation. It sets where the door leads: the target reference, the position and the facing on arrival. Values left out are taken from the target reference's own position and rotation. The change is not stored and lasts for the session; a script repeats it after each start of the game.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetDoorTeleport
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The new destination is still in effect after the game was ended and started again.

**Keys and owners**

### C21

- claim: `GetOpenKey`, short form `GetKey`, is called on a lockable reference and returns the key form that opens it. `SetOpenKey`, short form `SetKey`, takes keyItem (base form) and sets it. Both come from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetOpenKey
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetOpenKey (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetOpenKey`, `GetOpenKey` returns another form.

### C22

- claim: `GetOwner` is called on a reference and returns its owner as a base form, which is a character or a faction. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetOwner
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call on an owned bed returns 0.

### C23

- claim: `IsOwned` is called on a reference and takes Owner (an actor); `HasOwnership` is called on an actor and takes Item (a reference). Both answer the same question from either side: 1 when the actor owns the reference directly, or belongs to the owning faction with at least the required rank. `IsOwned` can be a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsOwned
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=HasOwnership (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For an actor one rank below the required rank of the owning faction the call returns 1.

**Other**

### C24

- claim: `GetCrosshairRef` takes nothing and returns the reference under the crosshair, which is the one the activate control would act on. Objects that cannot be activated, such as furniture and trees, are returned too while within activation distance. Beyond that distance, or with nothing there, the result is 0. Objects without collision are never returned. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCrosshairRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An object without collision right in front of the player is returned.

### C25

- claim: When the thing under the crosshair is the water surface of the cell, the original returns a temporary reference that is not valid.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCrosshairRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Aiming at water returns 0 in the original.
- engine: do not reproduce: the fixed behaviour is the target

### C26

- claim: The game setting iActivatePickLength sets the distance from which the player can activate, and so the reach of `GetCrosshairRef`.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCrosshairRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Raising the setting does not extend the distance at which a reference is returned.

### C27

- claim: `GetSelfAlt`, short form `ThisAlt`, takes nothing and returns the reference the script runs on, or an empty form when there is none. Unlike the game's own function for this it also returns an item reference that is not persistent, and it is faster.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetSelfAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In a script on a dropped, non-persistent item the call returns 0.

### C28

- claim: `GetLocalRefIndex` takes an optional form, Target, and may be called on a reference. It returns as an integer the part of the form's id that is local to its plugin: the id without the load-order place.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLocalRefIndex
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a form with id place 5 and local id 2A the call returns a number other than 42.

### C29

- claim: Compatibility note: the page describes the result as the id without its two leading digits. Here the place is wider than one byte (ADR 0049) and the local id stays the low 24 bits, so the result is the same number as in the original for the same form.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLocalRefIndex
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function returns bits above the 24th.

### C30

- claim: `GetHeadingAngleX` is called on a reference and takes target (reference). It returns a float from -180 to 180: the vertical angle, in degrees, from the calling reference to the target. It may be called on references that are not actors, which the game's own heading function does not allow.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHeadingAngleX
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The result leaves the range -180 to 180.

### C31

- claim: `HasEffectShader` is called on a reference and takes an effect shader form. The reference files this page under another plugin, whose version returns how many instances of the shader play on the reference. The extender has its own function of this name since version 5.0.2, which returns only 1 or 0. Which of the two a script gets when both are installed is not stated.
- tag: documented
- source: https://geckwiki.com/index.php?title=HasEffectShader
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With only the extender installed the call returns 2 for a reference with two instances.

## Open questions

- In which order a scan returns references.
- Whether scans cover interior cells' neighbours in any way, and what depth means in an interior.
- Whether a reference kept from a scan stays valid in later frames when it is not persistent.
- Which reference `GetCrosshairRef` returns inside menus and in the free camera.
- The opcodes of these functions. The reference pages state none.
