---
topic: jip-references-2
system: script
status: draft
---

# JIP LN NVSE script functions on references, part 2: model blocks read, sizes, flags, inserted nodes, animation tests and moving

## Scope

The names from `GetMaterialPropertyValue` to `PushObject`, in register order, of the family the register calls Misc Reference. 32 names. Many pages carry extra sections about a later fork of the plugin that accepts partial node paths; only the fact that such a fork exists is recorded.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetNifBlockTranslation | https://geckwiki.com/index.php?title=GetNifBlockTranslation | 2026-11-21 |
| GECK Wiki, GetNifBlockTranslationAlt | https://geckwiki.com/index.php?title=GetNifBlockTranslationAlt | 2026-11-21 |
| GECK Wiki, GetNifBlockScale | https://geckwiki.com/index.php?title=GetNifBlockScale | 2026-11-21 |
| GECK Wiki, GetNifBlockRotation | https://geckwiki.com/index.php?title=GetNifBlockRotation | 2026-11-21 |
| GECK Wiki, GetNifBlockRotationAlt | https://geckwiki.com/index.php?title=GetNifBlockRotationAlt | 2026-11-21 |
| GECK Wiki, GetNifBlockFlag | https://geckwiki.com/index.php?title=GetNifBlockFlag | 2026-11-21 |
| GECK Wiki, GetNifBlockParentNodes | https://geckwiki.com/index.php?title=GetNifBlockParentNodes | 2026-11-21 |
| GECK Wiki, GetMaterialPropertyValue | https://geckwiki.com/index.php?title=GetMaterialPropertyValue | 2026-11-21 |
| GECK Wiki, ModelHasBlock | https://geckwiki.com/index.php?title=ModelHasBlock | 2026-11-21 |
| GECK Wiki, InsertNode | https://geckwiki.com/index.php?title=InsertNode | 2026-11-21 |
| GECK Wiki, GetObjectDimensions | https://geckwiki.com/index.php?title=GetObjectDimensions | 2026-11-21 |
| GECK Wiki, GetPrimitiveBound | https://geckwiki.com/index.php?title=GetPrimitiveBound | 2026-11-21 |
| GECK Wiki, HasPrimitive | https://geckwiki.com/index.php?title=HasPrimitive | 2026-11-21 |
| GECK Wiki, GetRigidBodyMass | https://geckwiki.com/index.php?title=GetRigidBodyMass | 2026-11-21 |
| GECK Wiki, GetRefType | https://geckwiki.com/index.php?title=GetRefType | 2026-11-21 |
| GECK Wiki, GetReferenceFlag | https://geckwiki.com/index.php?title=GetReferenceFlag | 2026-11-21 |
| GECK Wiki, IsGrabbable | https://geckwiki.com/index.php?title=IsGrabbable | 2026-11-21 |
| GECK Wiki, IsMobile | https://geckwiki.com/index.php?title=IsMobile | 2026-11-21 |
| GECK Wiki, IsParentActivateOnly | https://geckwiki.com/index.php?title=IsParentActivateOnly | 2026-11-21 |
| GECK Wiki, GetTeleportDoor | https://geckwiki.com/index.php?title=GetTeleportDoor | 2026-11-21 |
| GECK Wiki, GetPosEx | https://geckwiki.com/index.php?title=GetPosEx | 2026-11-21 |
| GECK Wiki, GetObjectVelocity | https://geckwiki.com/index.php?title=GetObjectVelocity | 2026-11-21 |
| GECK Wiki, GetPlayerPerks | https://geckwiki.com/index.php?title=GetPlayerPerks | 2026-11-21 |
| GECK Wiki, GetPlayerRegions | https://geckwiki.com/index.php?title=GetPlayerRegions | 2026-11-21 |
| GECK Wiki, IsAnimPlayingEx | https://geckwiki.com/index.php?title=IsAnimPlayingEx | 2026-11-21 |
| GECK Wiki, MoveToEditorPosition | https://geckwiki.com/index.php?title=MoveToEditorPosition | 2026-11-21 |
| GECK Wiki, MoveToNode | https://geckwiki.com/index.php?title=MoveToNode | 2026-11-21 |
| GECK Wiki, MoveToReticle | https://geckwiki.com/index.php?title=MoveToReticle | 2026-11-21 |
| GECK Wiki, MoveToContainer | https://geckwiki.com/index.php?title=MoveToContainer | 2026-11-21 |
| GECK Wiki, MoveToFadeDelay | https://geckwiki.com/index.php?title=MoveToFadeDelay | 2026-11-21 |
| GECK Wiki, PushObject | https://geckwiki.com/index.php?title=PushObject | 2026-11-21 |
| GECK Wiki, ProjectExtraCamera | https://geckwiki.com/index.php?title=ProjectExtraCamera | 2026-11-21 |

## Claims

**Blocks of the loaded model**

### C1

- claim: The block readers are called on a reference, name a block of its loaded model by blockName (string), and end with pcModel (optional: 1 third person, 2 first person), which picks one of the player's two separate models. `GetNifBlockTranslation`, short `GetNifTrans`, takes blockName, getWorld (0 or 1, optional) and pcModel and returns an array of three numbers, the block's X, Y and Z translation, or its world position when getWorld is not zero; without the block the array is empty. `GetNifBlockTranslationAlt`, short `GetNifTransAlt`, takes blockName, three script variables resX, resY and resZ, then getWorld and pcModel, writes the same three numbers and returns 1, or returns 0 and leaves the variables alone when the block is missing. `GetNifBlockScale`, short `GetNifScale`, takes blockName and pcModel and returns the block's scale as a float.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNifBlockTranslation
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetNifBlockTranslationAlt (saved 2026-11-21), https://geckwiki.com/index.php?title=GetNifBlockScale (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetNifBlockTranslation` with getWorld 1 returns the same numbers as without it for a block of a reference far from the world origin.

### C2

- claim: `GetNifBlockRotation`, short `GetNifRot`, takes blockName, whichRotation (0 to 3, optional) and pcModel and returns an array of three angles in degrees; `GetNifBlockRotationAlt`, short `GetNifRotAlt`, takes blockName, resX, resY, resZ, whichRotation and pcModel and writes them into the variables. The kinds are 0, the default, extrinsic relative to the parent node, 1 extrinsic relative to the world, 2 intrinsic relative to the parent node, 3 intrinsic relative to the world. A missing block gives an empty array from the first and a result of 0 with unchanged variables from the second.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNifBlockRotation
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetNifBlockRotationAlt (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetNifBlockRotationAlt` for a missing block changes the three variables.

### C3

- claim: `GetNifBlockFlag`, short `GetNifFlag`, takes blockName, flagID (0 to 31) and pcModel and returns 1 or 0. The page's table names the ids: 0 hidden, 1 selective update, 2 to 4 selective update of transforms, controller and rigid, 5 display object, 6 disable sorting, 7 selective update transforms override, 9 save external geometry data, 10 no decals, 11 always draw, 12 mesh level of detail, 13 fixed bound, 14 top fade node, 15 ignore fade, 16 to 19 no animation synchronisation for X, Y, Z and scale, 20 no dismember, 21 no dismember validity, 22 render use, 23 materials applied, 24 high detail, 25 force update, 26 pre-processed node; 8 and 27 are unknown and 28 to 31 reserved. `GetNifBlockParentNodes` takes blockName and pcModel and returns an array of names, the block's direct parent first and the root last. `GetMaterialPropertyValue`, short `GetMatrPropVal`, takes nifBlockName and valueID (0 to 8) and returns a float from the block's material: 0 to 2 specular red, green, blue, 3 to 5 emissive red, green, blue, 6 glossiness, 7 alpha, 8 emissive multiplier.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNifBlockFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetNifBlockParentNodes (saved 2026-11-21), https://geckwiki.com/index.php?title=GetMaterialPropertyValue (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The first element from `GetNifBlockParentNodes` is the model's root node for a block three levels deep.

### C4

- claim: `ModelHasBlock` takes object, a base form or a reference, and blockName, a format string with up to 20 values, and returns 1 when the object's model has a block of that name, compared with case, nodes added by `InsertNode` included. `InsertNode` takes refOrForm, addOrRemove (0 to 3) and targetAndName, a format string with up to 20 values, and returns 1 on success, else 0. The modes are those of `AttachModel`: 0 remove and 1 insert at the next load of the model, 2 remove and 3 insert at once. The string is the name of an existing node, a vertical bar and the new node's name; the new node becomes the last child of the existing one, or its parent when the new name starts with a caret. Names are case-sensitive. A reference affects that reference only and a base form every reference of it; the change lasts for the session; references created at run time need mode 3.
- tag: documented
- source: https://geckwiki.com/index.php?title=ModelHasBlock
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=InsertNode (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `InsertNode` with a caret name, `GetNifBlockParentNodes` for the target node does not start with the new name.

**Size, kind and flags of a reference**

### C5

- claim: `GetObjectDimensions`, short `GetObjDim`, is called on a reference or takes baseForm after axis (X, Y or Z), and returns the object's length, width or height in game units, the same as the bounding box the editor shows. `HasPrimitive` returns 1 when the calling reference has a geometric primitive, as box-shaped activators and collision planes do, and `GetPrimitiveBound` takes axis and returns that bound of the primitive as a float. `GetRigidBodyMass` returns a number from 0 to 100 for how hard the calling object is to move by hits, explosions and bumps, 100 meaning it does not move; on an actor it always returns 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetObjectDimensions
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetPrimitiveBound (saved 2026-11-21), https://geckwiki.com/index.php?title=HasPrimitive (saved 2026-11-21), https://geckwiki.com/index.php?title=GetRigidBodyMass (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetRigidBodyMass` on an actor returns a number above 0.

### C6

- claim: `GetRefType` returns the form type code of the calling reference itself, where the extender's `GetType` gives the type of its base form. `GetReferenceFlag`, short `GetRefFlag`, takes flag, a bit value, and tells whether the reference has it; it can be a condition. The values listed are 1 from a master file, 32 deleted, 34 taken, 64 hidden from the local map, 128 turn off fire, 256 inaccessible, 512 motion blur, 1024 persistent, 2048 initially disabled, 16384 temporary, 32768 visible when distant, 65536 high priority level of detail, 524288 dead, 8388608 destroyed, 16777216 destructible, 33554432 no acquiring by AI, 268435456 reflected by automatic water, 536870912 refracted by automatic water, 2147483648 multibound. `IsGrabbable` returns 1 when the player can grab the reference. `IsMobile` returns 1 when the reference can move or be moved by physics, and always 1 for an actor. `IsParentActivateOnly` tells whether the reference can be activated only through its activate parent; its syntax line also shows an argument named activator that the text does not explain.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRefType
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetReferenceFlag (saved 2026-11-21), https://geckwiki.com/index.php?title=IsGrabbable (saved 2026-11-21), https://geckwiki.com/index.php?title=IsMobile (saved 2026-11-21), https://geckwiki.com/index.php?title=IsParentActivateOnly (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetReferenceFlag 1024` returns false for a persistent reference.

### C7

- claim: `GetTeleportDoor` is called on a door that leads to another cell and returns the door on the other side. `GetPosEx` takes three script variables resPosX, resPosY and resPosZ and writes the reference's position into them. `GetObjectVelocity` takes axis (X, Y or Z, optional) and returns the reference's velocity along that axis, or its total speed without the axis; the sign gives the direction, a negative Z value meaning downwards, and the unit is a tenth of a metre per second, which the page equates with 7 game units per second.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetTeleportDoor
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetPosEx (saved 2026-11-21), https://geckwiki.com/index.php?title=GetObjectVelocity (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetObjectVelocity Z` is positive for an object in free fall.

**The player**

### C8

- claim: `GetPlayerPerks` takes nothing and returns an array of the perks the player has that are not hidden. `GetPlayerRegions` takes nothing and returns an array of the regions the player is inside at the moment.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPlayerPerks
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetPlayerRegions (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetPlayerPerks` returns a perk whose hidden flag is set.

**Animation test**

### C9

- claim: `IsAnimPlayingEx` is called on a reference and takes category, subType (optional) and variationFlags (optional), all integers; it returns 1 when the reference is playing any animation group that fits. The categories are 1 miscellaneous, 2 movement, 3 attack, 4 reload, 5 weapon jam. Sub-type 0 means any. Miscellaneous has 1 idle, 2 equip, unequip or holster, 3 block, 4 hand grip. Movement has 1 forward, 2 backward, 3 left, 4 right, 5 jump. Attack has 1 attack left, 2 attack right, 3 to 9 the attacks numbered 3 to 9, 10 attack loop, 11 and 12 the two spin attacks, 13 to 20 the eight throw attacks, 21 and 22 the two mine placements, 23 power attack. Reload and weapon jam have no sub-types. The variation flags exist for movement, 1 fast, 2 dodge, 4 turn, and for attack, 1 up, 2 down, 4 iron sights.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsAnimPlayingEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `IsAnimPlayingEx 2` returns 0 for an actor that is walking forward.

**Moving a reference**

### C10

- claim: `MoveToEditorPosition` is called on a reference and takes resetRotation (0 or 1, optional); it moves the reference back to the cell and coordinates where the editor placed it and returns 1 on success. `MoveToNode` takes target, nodeName (string) and offsetX, offsetY and offsetZ (floats, optional), and moves the caller to the world position of that node of the target's loaded model, shifted by the offsets; it returns 1 on success. `MoveToReticle` takes maxRange (float, optional, default 10000, and the page advises against more) and offsetX, offsetY and offsetZ (optional), and moves the caller to the point the crosshair points at, no farther from the player than the range; it returns 1 on success.
- tag: documented
- source: https://geckwiki.com/index.php?title=MoveToEditorPosition
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=MoveToNode (saved 2026-11-21), https://geckwiki.com/index.php?title=MoveToReticle (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `MoveToReticle 4000` puts the reference 9000 units from the player when the crosshair points at something that far away.

### C11

- claim: `MoveToContainer` is called on an item lying in the world and takes container and clearOwner (0 or 1); it moves the item into the inventory of that container or actor. `MoveToFadeDelay` takes MarkerID and time (float) and does what the base game's `MoveToFade` does after waiting that many seconds. `PushObject` is for movable objects that are not actors and takes posXmod, posYmod, posZmod, force (floats) and originRef (optional). The push is along the line from an origin to the object: the origin is the calling reference's own position shifted by the three modifiers, or the position of originRef when given. A positive force pushes away from the origin, a negative one pulls towards it.
- tag: documented
- source: https://geckwiki.com/index.php?title=MoveToContainer
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=MoveToFadeDelay (saved 2026-11-21), https://geckwiki.com/index.php?title=PushObject (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `PushObject 0 0 0 100 player` moves a loose object towards the player.

**Extra camera**

### C12

- claim: `ProjectExtraCamera` takes cameraName (string), targetGeometry (string), FoV (float), pixelSize (integer, optional, default 256) and grayscale (0 or 1, optional); it returns 1 when a picture was drawn and shown, else 0. It draws what a camera attached with `AttachExtraCamera` sees onto a target: either a triangle mesh block of the calling reference's model, named with case and carrying one of the two shader property kinds the page names, or an image tile of the interface, given as its full path with an asterisk in front, for which no calling reference is needed. A smaller field of view zooms in; the page advises values from 1 to 10 and a size of at most 1024. On a mesh the picture follows the mesh's texture coordinates. The camera has to be inside the loaded cell grid or in the player's interior cell. The page marks the function experimental and credits a fix for a water drawing fault to JohnnyGuitar NVSE 5.24.
- tag: documented
- source: https://geckwiki.com/index.php?title=ProjectExtraCamera
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with a camera that sits in a cell outside the loaded grid returns 1.

## Compatibility notes

This project's remarks, not claims of the pages. Flag 34 in the reference flag list is not a single bit; it is recorded as the page gives it. The flag ids of model blocks are properties of the model format, which a rebuild maps onto its own scene graph where a meaning exists.

## Open questions

- What does value 34, "taken", test, given that it is two bits?
- What is the activator argument of `IsParentActivateOnly`?
- Does `MoveToFadeDelay` wait in game time or real time?
