---
topic: jip-references-3
system: script
status: draft
---

# JIP LN NVSE script functions on references, part 3: changing model blocks, physics, flags, names, hit handlers

## Scope

The names from `RefHasMapMarker` to `TogglePurgeOnUnload`, in register order, of the family the register calls Misc Reference. 32 names.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, RefHasMapMarker | https://geckwiki.com/index.php?title=RefHasMapMarker | 2026-11-21 |
| GECK Wiki, RemoveRefMapMarker | https://geckwiki.com/index.php?title=RemoveRefMapMarker | 2026-11-21 |
| GECK Wiki, SetNifBlockTranslation | https://geckwiki.com/index.php?title=SetNifBlockTranslation | 2026-11-21 |
| GECK Wiki, SetNifBlockScale | https://geckwiki.com/index.php?title=SetNifBlockScale | 2026-11-21 |
| GECK Wiki, SetNifBlockFlag | https://geckwiki.com/index.php?title=SetNifBlockFlag | 2026-11-21 |
| GECK Wiki, SetNifBlockRotation | https://geckwiki.com/index.php?title=SetNifBlockRotation | 2026-11-21 |
| GECK Wiki, RemoveNifBlock | https://geckwiki.com/index.php?title=RemoveNifBlock | 2026-11-21 |
| GECK Wiki, RenameNifBlock | https://geckwiki.com/index.php?title=RenameNifBlock | 2026-11-21 |
| GECK Wiki, SetMaterialPropertyValue | https://geckwiki.com/index.php?title=SetMaterialPropertyValue | 2026-11-21 |
| GECK Wiki, SetAnimSequenceFrequency | https://geckwiki.com/index.php?title=SetAnimSequenceFrequency | 2026-11-21 |
| GECK Wiki, SetRefrModelPath | https://geckwiki.com/index.php?title=SetRefrModelPath | 2026-11-21 |
| GECK Wiki, SetCollisionObjProperty | https://geckwiki.com/index.php?title=SetCollisionObjProperty | 2026-11-21 |
| GECK Wiki, SetCollisionObjLayerType | https://geckwiki.com/index.php?title=SetCollisionObjLayerType | 2026-11-21 |
| GECK Wiki, ToggleObjectCollision | https://geckwiki.com/index.php?title=ToggleObjectCollision | 2026-11-21 |
| GECK Wiki, SetLinearVelocity | https://geckwiki.com/index.php?title=SetLinearVelocity | 2026-11-21 |
| GECK Wiki, SetAngularVelocity | https://geckwiki.com/index.php?title=SetAngularVelocity | 2026-11-21 |
| GECK Wiki, SetAngularVelocityEx | https://geckwiki.com/index.php?title=SetAngularVelocityEx | 2026-11-21 |
| GECK Wiki, SetPrimitiveBound | https://geckwiki.com/index.php?title=SetPrimitiveBound | 2026-11-21 |
| GECK Wiki, SetPosEx | https://geckwiki.com/index.php?title=SetPosEx | 2026-11-21 |
| GECK Wiki, SetAngleEx | https://geckwiki.com/index.php?title=SetAngleEx | 2026-11-21 |
| GECK Wiki, RotateAroundPoint | https://geckwiki.com/index.php?title=RotateAroundPoint | 2026-11-21 |
| GECK Wiki, SynchronizePosition | https://geckwiki.com/index.php?title=SynchronizePosition | 2026-11-21 |
| GECK Wiki, SetReferenceFlag | https://geckwiki.com/index.php?title=SetReferenceFlag | 2026-11-21 |
| GECK Wiki, SetPersistent | https://geckwiki.com/index.php?title=SetPersistent | 2026-11-21 |
| GECK Wiki, TogglePurgeOnUnload | https://geckwiki.com/index.php?title=TogglePurgeOnUnload | 2026-11-21 |
| GECK Wiki, SetBaseForm | https://geckwiki.com/index.php?title=SetBaseForm | 2026-11-21 |
| GECK Wiki, SetLinkedReference | https://geckwiki.com/index.php?title=SetLinkedReference | 2026-11-21 |
| GECK Wiki, SetRefName | https://geckwiki.com/index.php?title=SetRefName | 2026-11-21 |
| GECK Wiki, SetInteractionDisabled | https://geckwiki.com/index.php?title=SetInteractionDisabled | 2026-11-21 |
| GECK Wiki, SetInteractionDisabledType | https://geckwiki.com/index.php?title=SetInteractionDisabledType | 2026-11-21 |
| GECK Wiki, SetOnHitEventHandler | https://geckwiki.com/index.php?title=SetOnHitEventHandler | 2026-11-21 |
| GECK Wiki, SetOnCriticalHitEventHandler | https://geckwiki.com/index.php?title=SetOnCriticalHitEventHandler | 2026-11-21 |

## Claims

**Reference map markers**

### C1

- claim: `RefHasMapMarker` is called on a reference and returns 1 when it has a map marker added with `AddRefMapMarker`; `RemoveRefMapMarker` removes that marker.
- tag: documented
- source: https://geckwiki.com/index.php?title=RefHasMapMarker
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=RemoveRefMapMarker (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `RemoveRefMapMarker`, `RefHasMapMarker` returns 1.

**Changing blocks of the loaded model**

### C2

- claim: The block setters are called on a reference, name a block by blockName (string) and end with pcModel (optional: 1 third person, 2 first person). `SetNifBlockTranslation`, short `SetNifTrans`, takes blockName, posX, posY, posZ (floats) and pcModel. `SetNifBlockScale`, short `SetNifScale`, takes blockName, scale (float) and pcModel. `SetNifBlockFlag`, short `SetNifFlag`, takes blockName, flagID (0 to 31), doSet (0 or 1) and pcModel, with the flag ids of `GetNifBlockFlag`. The changes are undone when the reference's cell is loaded again or its model is rebuilt with `Update3D`. The translation page describes a sixth argument, a mode, that only the later fork of the plugin has.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetNifBlockTranslation
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetNifBlockScale (saved 2026-11-21), https://geckwiki.com/index.php?title=SetNifBlockFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A scale set with `SetNifBlockScale` is still in force after the reference's cell was unloaded and loaded again.

### C3

- claim: `SetNifBlockRotation`, short `SetNifRot`, takes blockName, rotX, rotY, rotZ (floats, degrees), method (0 to 5, optional) and pcModel. The methods are 0, the default, set the extrinsic rotation relative to the parent node; 1 turn the intrinsic rotation by the given amounts; 2 set the intrinsic rotation relative to the parent node; 3 reserved; 4 turn the extrinsic rotation by the given amounts; 5 set the rotation so that the block faces the point whose world coordinates are given in place of angles. The numbering differs from that of `GetNifBlockRotation` and of `SetAngleEx`.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetNifBlockRotation
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With method 1 and angles 0, 30, 90 the block ends at exactly those angles whatever it had before.

### C4

- claim: `RemoveNifBlock` takes blockName and pcModel and removes the block together with all its children, at once and without a model update; it returns 1 on success. `RenameNifBlock` takes blockName, newName and pcModel and returns 1 on success. Both are undone when the cell is loaded again or `Update3D` is called. `RemoveNifBlock` is not for blocks that `AttachModel` or `InsertNode` added, except on references created at run time.
- tag: documented
- source: https://geckwiki.com/index.php?title=RemoveNifBlock
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=RenameNifBlock (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `RemoveNifBlock` on a node, a child block of that node is still listed by `GetChildBlocks`.

### C5

- claim: `SetMaterialPropertyValue`, short `SetMatrPropVal`, takes nifBlockName, valueID (0 to 8) and newValue (float), with the value ids of its getter; it does not work on inventory references, where it changes the base form's model instead. `SetAnimSequenceFrequency`, short `SetAnimSeqFreq`, takes sequenceName (string) and frequency (float) and sets the play speed of that sequence of the loaded model; an asterisk as the name sets all sequences. For an actor's animations the name is the path of the animation file starting with the meshes folder. On an idle animation it works only while the idle is playing and has to be called again each time the idle plays; a sped-up animation that does not loop holds its last frame until its original stop time. `SetRefrModelPath` takes nifPath (string, optional, relative to the meshes folder) and gives the calling reference alone a different model; without the path the base form's model returns. The change shows after `Update3D`, and on a reference of a static base form the new model behaves as a static whatever the file holds.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetMaterialPropertyValue
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetAnimSequenceFrequency (saved 2026-11-21), https://geckwiki.com/index.php?title=SetRefrModelPath (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `SetRefrModelPath` on one reference changes the model of another reference of the same base form.

**Physics**

### C6

- claim: `SetCollisionObjProperty` is called on a reference and takes nodeName (string), propertyID (0 to 7) and newValue (float), with the ids of its getter: 0 friction, 1 restitution, 2 linear damping, 3 angular damping, 4 to 6 inertia about X, Y and Z, 7 body mass. `SetCollisionObjLayerType` takes nodeName and layerType (1 to 42). In both an asterisk as the node name applies the value to every child node that has collision. `ToggleObjectCollision`, short `TOC`, takes toggleState (0 or 1) and switches the reference's collision off or on; the page notes it can strip shader effects from a static.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetCollisionObjProperty
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetCollisionObjLayerType (saved 2026-11-21), https://geckwiki.com/index.php?title=ToggleObjectCollision (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `SetCollisionObjProperty` with an asterisk changes only the root node's collision on a model with several collision nodes.

### C7

- claim: `SetLinearVelocity` takes nodeName, velX, velY, velZ (floats) and setLocal (0 or 1, optional) and sets the linear velocity of the collision object on that node along the world axes, or along the object's own axes when setLocal is not zero; the unit is a tenth of a metre per second. `SetAngularVelocity`, short `SetAngVel`, takes nodeName, axis (X, Y or Z) and velocity (float, revolutions per second). `SetAngularVelocityEx` takes nodeName, velocityX, velocityY, velocityZ and setGlobal (0 or 1, optional), sets all three about the object's own axes, or the world's when setGlobal is not zero, and returns 1, or 0 when the node is missing or has no movable collision object.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetLinearVelocity
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetAngularVelocity (saved 2026-11-21), https://geckwiki.com/index.php?title=SetAngularVelocityEx (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `SetAngularVelocityEx` returns 1 for a node without a collision object.

### C8

- claim: `SetPrimitiveBound` is called on a reference that has a primitive and takes axis (X, Y or Z) and newValue (float); it sets that bound of the primitive and returns a float.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetPrimitiveBound
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetPrimitiveBound Z 500`, `GetPrimitiveBound Z` on the same reference returns another number.

**Position and rotation**

### C9

- claim: `SetPosEx` takes posX, posY, posZ (floats) and translate (0 or 1, optional) and sets all three coordinates of the calling reference in one call, without the form type limits of the base game's `SetPos`; with translate not zero the numbers are a move from the current position along the reference's own axes. `SetAngleEx` takes angleX, angleY, angleZ (degrees) and method (0 to 4, optional): 0, the default, set the extrinsic rotation, 1 set the intrinsic rotation, 2 turn the intrinsic rotation by the amounts, 3 turn the extrinsic rotation by the amounts, 4 face the point whose coordinates are given in place of angles. `RotateAroundPoint` takes pointX, pointY, pointZ and angleX, angleY, angleZ and turns the reference about that world point, changing both its position and its angles. `SynchronizePosition`, short `SyncPos`, has a page with one sentence, that it moves the calling reference to a node, and a syntax of targetRef, a rotation switch (1 or 0), a height offset from the bone (float) and nodeName (string), each with a default of nothing or zero.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetPosEx
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetAngleEx (saved 2026-11-21), https://geckwiki.com/index.php?title=RotateAroundPoint (saved 2026-11-21), https://geckwiki.com/index.php?title=SynchronizePosition (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `SetPosEx 128 0 0 1` puts the reference at world X 128 instead of 128 units along its own X axis from where it was.

**State of a reference**

### C10

- claim: `SetReferenceFlag`, short `SetRefFlag`, takes flag and value and sets or clears a flag of the calling reference, with the bit values listed for `GetReferenceFlag`; the examples mark a reference inaccessible with 256 and clear destroyed with 8388608. `SetPersistent` takes persistent (0 or 1) and sets or clears the persistent mark. `TogglePurgeOnUnload` takes toggle (1 or 0, optional); a reference so marked is not written to the save and is deleted when its model is unloaded. It works only on non-persistent references created at run time, and without the argument it only reports the mark.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetReferenceFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetPersistent (saved 2026-11-21), https://geckwiki.com/index.php?title=TogglePurgeOnUnload (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A reference marked with `TogglePurgeOnUnload 1` is still there after its cell was unloaded and loaded again.

### C11

- claim: `SetBaseForm` takes newBase and gives the calling reference another base form, rebuilding its model when loaded; from plugin version 56.70 it works on container references and the new base may be of another type. `SetLinkedReference`, short `SetLinkedRef`, takes targetRef (optional) and makes it the caller's linked reference; without it the original link returns. `SetRefName` takes newName (string, optional) and gives the calling reference alone a name, where the other naming functions rename the base form; without the argument the default name returns. The name lasts for the session only and is read with `LNGetName`.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetBaseForm
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetLinkedReference (saved 2026-11-21), https://geckwiki.com/index.php?title=SetRefName (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetRefName` on one reference, another reference of the same base form shows the new name.

### C12

- claim: `SetInteractionDisabled` takes disable (0 or 1) and baseForm (optional), or is called on a reference; `SetInteractionDisabledType` takes disable and typeCode. While interaction is off the player cannot activate the object and no prompt shows when the crosshair is on it; activation from a script still works. A base form covers all its references and a type code all objects of that form type. The page of the first says the setting lasts through the game session.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetInteractionDisabled
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetInteractionDisabledType (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With interaction off for a reference, a scripted `Activate` on it by the player does nothing.

**Hit handlers**

### C13

- claim: `SetOnHitEventHandler` takes handlerScript, setORremove (1 or 0) and target (optional), an actor or a form list of actors that limits the events; the handler runs with the struck actor as its calling reference, before the damage of the hit is applied, and for a shotgun once per pellet. `SetOnCriticalHitEventHandler` takes handlerScript, setORremove and three optional filters, target, source and weapon; its handler gets two arguments, the source reference and the weapon, with the struck actor as calling reference. A filter cannot be passed as 0, so the editor's marker form `XMarker` is passed for a filter to be skipped. For a hit from an explosion either handler may run up to three times; the pages tell them apart by what `GetHitProjectile` returns: nothing on the first run, the projectile or else the explosion on the second, the explosion on the third when the second gave the projectile.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnHitEventHandler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetOnCriticalHitEventHandler (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler set with `SetOnHitEventHandler` and a target list runs when an actor outside the list is hit.

## Compatibility notes

This project's remarks, not claims of the pages. The three numberings for rotation methods (block getter, block setter, `SetAngleEx`) are different on purpose in the documented interface and must not be merged. Session-only state (names, interaction switches, inserted nodes) lives outside the save.

## Open questions

- What exactly do the arguments of `SynchronizePosition` do? The page has no description of them beyond their names.
- Which collision layer does each number from 1 to 42 select?
