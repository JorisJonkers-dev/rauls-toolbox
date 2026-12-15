---
topic: jip-references-1
system: script
status: draft
---

# JIP LN NVSE script functions on references, part 1: attached models and interface parts, physical contact, velocities, linked and child references

## Scope

The first 31 names, in register order from `AddPrimitive` to `GetLinkedChildren`, of the family the register calls Misc Reference: things attached to a reference's loaded model, primitives, contact tests, rotation and velocity reads, positions from the editor, and lists of related references.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, AttachModel | https://geckwiki.com/index.php?title=AttachModel | 2026-11-21 |
| GECK Wiki, AttachLine | https://geckwiki.com/index.php?title=AttachLine | 2026-11-21 |
| GECK Wiki, AttachExtraCamera | https://geckwiki.com/index.php?title=AttachExtraCamera | 2026-11-21 |
| GECK Wiki, AttachUIXML | https://geckwiki.com/index.php?title=AttachUIXML | 2026-11-21 |
| GECK Wiki, AttachUIComponent | https://geckwiki.com/index.php?title=AttachUIComponent | 2026-11-21 |
| GECK Wiki, AddPrimitive | https://geckwiki.com/index.php?title=AddPrimitive | 2026-11-21 |
| GECK Wiki, AddRefMapMarker | https://geckwiki.com/index.php?title=AddRefMapMarker | 2026-11-21 |
| GECK Wiki, GetChildBlocks | https://geckwiki.com/index.php?title=GetChildBlocks | 2026-11-21 |
| GECK Wiki, GetBlockTextureSet | https://geckwiki.com/index.php?title=GetBlockTextureSet | 2026-11-21 |
| GECK Wiki, GetAnimSequenceFrequency | https://geckwiki.com/index.php?title=GetAnimSequenceFrequency | 2026-11-21 |
| GECK Wiki, GetCollisionObjProperty | https://geckwiki.com/index.php?title=GetCollisionObjProperty | 2026-11-21 |
| GECK Wiki, GetCollisionObjLayerType | https://geckwiki.com/index.php?title=GetCollisionObjLayerType | 2026-11-21 |
| GECK Wiki, GetAngularVelocity | https://geckwiki.com/index.php?title=GetAngularVelocity | 2026-11-21 |
| GECK Wiki, GetAngularVelocityAlt | https://geckwiki.com/index.php?title=GetAngularVelocityAlt | 2026-11-21 |
| GECK Wiki, GetLinearVelocityAlt | https://geckwiki.com/index.php?title=GetLinearVelocityAlt | 2026-11-21 |
| GECK Wiki, GetHasContact | https://geckwiki.com/index.php?title=GetHasContact | 2026-11-21 |
| GECK Wiki, GetHasContactBase | https://geckwiki.com/index.php?title=GetHasContactBase | 2026-11-21 |
| GECK Wiki, GetHasContactType | https://geckwiki.com/index.php?title=GetHasContactType | 2026-11-21 |
| GECK Wiki, GetContactRefs | https://geckwiki.com/index.php?title=GetContactRefs | 2026-11-21 |
| GECK Wiki, GetHasPhantom | https://geckwiki.com/index.php?title=GetHasPhantom | 2026-11-21 |
| GECK Wiki, GetAngleEx | https://geckwiki.com/index.php?title=GetAngleEx | 2026-11-21 |
| GECK Wiki, GetEditorPosition | https://geckwiki.com/index.php?title=GetEditorPosition | 2026-11-21 |
| GECK Wiki, GetEnableChildren | https://geckwiki.com/index.php?title=GetEnableChildren | 2026-11-21 |
| GECK Wiki, GetLinkedChildren | https://geckwiki.com/index.php?title=GetLinkedChildren | 2026-11-21 |
| GECK Wiki, GetFormRefs | https://geckwiki.com/index.php?title=GetFormRefs | 2026-11-21 |
| GECK Wiki, GetCrosshairRefEx | https://geckwiki.com/index.php?title=GetCrosshairRefEx | 2026-11-21 |
| GECK Wiki, GetEnemyHealthTarget | https://geckwiki.com/index.php?title=GetEnemyHealthTarget | 2026-11-21 |
| GECK Wiki, GetInteractionDisabled | https://geckwiki.com/index.php?title=GetInteractionDisabled | 2026-11-21 |
| GECK Wiki, GetInteractionDisabledType | https://geckwiki.com/index.php?title=GetInteractionDisabledType | 2026-11-21 |
| GECK Wiki, GetIsImmobile | https://geckwiki.com/index.php?title=GetIsImmobile | 2026-11-21 |
| GECK Wiki, GetIsItem | https://geckwiki.com/index.php?title=GetIsItem | 2026-11-21 |

## Claims

**Things attached to a loaded model**

### C1

- claim: `AttachModel` takes refOrForm, addOrRemove (0 to 3) and targetAndFile, a format string with up to 20 values, and returns 1 on success, else 0. It hangs a copy of a whole model file under an existing node. Given a reference it affects that reference only; given a base form, every reference of the form. The mode is 0 remove and 1 attach, both taking effect when the object's model is next loaded or updated, and 2 remove and 3 attach at once. The string is the node's name, case-sensitive, a vertical bar, and the file path, not case-sensitive and relative to the meshes folder. A suffix of at most 15 characters, written between asterisks just before the path, is appended to the name of every block of the attached copy so that several copies do not share block names. The change lasts for the game session or until removed. On references created at run time only mode 3 works, and removing at once from temporary references needs `RemoveNifBlock`. The page credits a fix for a colour fault after this call to JohnnyGuitar NVSE 5.18, and describes a later fork of the plugin, from its version 57.45, that also accepts a partial node path with backslashes to pick one of several nodes of the same name.
- tag: documented
- source: https://geckwiki.com/index.php?title=AttachModel
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with mode 1 changes the model on screen before the object's model is reloaded.

### C2

- claim: `AttachLine` is called on a reference and takes targetNode (string), lineName (string), length (float) and red, green, blue and alpha (each 0 to 255); it returns 1 on success, else 0. It adds a line as a child of the node, named lineName so that the block functions can move, scale or remove it later. The length is in game units and equals the block's scale, so it is changed with `SetNifBlockScale`; `RemoveNifBlock` removes the line.
- tag: documented
- source: https://geckwiki.com/index.php?title=AttachLine
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a successful call, `ModelHasBlock` with the line's name reports no such block.

### C3

- claim: `AttachExtraCamera` is called on a reference and takes cameraName (string), addOrRemove (1 or 0) and parentNode (string, case-sensitive; the removing example leaves it out). It returns 1 when the camera was attached, else 0. The camera is an extra view point fixed to that node; what it sees can be shown on a model block or on an image tile with `ProjectExtraCamera`. It is moved and turned with the block translation and rotation setters under its own name. The call fails when the reference's model is not loaded, and the camera goes away when that model is unloaded or reloaded and when a game is loaded. The page calls the function experimental and open to change, and credits a fix for a water drawing fault to JohnnyGuitar NVSE 5.24.
- tag: documented
- source: https://geckwiki.com/index.php?title=AttachExtraCamera
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After loading a save, a camera attached before the load still projects.

### C4

- claim: `AttachUIXML` is called on a reference and takes targetNode (string, case-sensitive) and filePath (string, relative to the game's installation folder); `AttachUIComponent` takes targetNode and component, a format string with up to 20 values that holds the component's XML. Each builds interface components and fixes them to that node of the loaded model, returning 1 on success, else 0. The XML has to be one rect component with everything else as its children. The components become part of the main HUD menu, can be handled with the interface functions, and are removed with `UnloadUIComponent`. `AttachUIComponent` is marked experimental.
- tag: documented
- source: https://geckwiki.com/index.php?title=AttachUIXML
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=AttachUIComponent (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file whose top level holds two sibling rect components attaches both.

### C5

- claim: `AddPrimitive` is called on a reference and takes shapeType (1 to 3) and boundX, boundY and boundZ (floats); it returns 1 on success, else 0, and is for scripts only. The shapes are 1 box, 2 sphere, 3 plane. It works on two kinds of reference: an activator, where the primitive acts as a trigger volume, and a collision marker, where it acts as collision; the plane is for collision only.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddPrimitive
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `AddPrimitive` with shape 1 on a static object returns 1.

### C6

- claim: `AddRefMapMarker` is called on a reference of any kind except an item that can be picked up, and puts a marker on the map that shows where the reference is, as followers have. The marker does not survive loading a save and has to be added again.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddRefMapMarker
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After loading a save made while the marker was shown, the marker is still on the map.

**Model blocks, read**

### C7

- claim: `GetChildBlocks` is called on a reference and takes parentNode (string, optional) and pcModel (optional: 1 third person, 2 first person); it returns an array of the names of all blocks under that node of the loaded model, or under the root when the node is left out or empty. The second argument picks one of the player's two separate models. `GetBlockTextureSet` takes blockName and returns an array of six texture paths, one per slot of a texture set, or an empty result when the block is missing or has no texture set. `GetAnimSequenceFrequency`, short `GetAnimSeqFreq`, takes sequenceName and returns the frequency of that animation sequence of the loaded model as a float.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetChildBlocks
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetBlockTextureSet (saved 2026-11-21), https://geckwiki.com/index.php?title=GetAnimSequenceFrequency (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetBlockTextureSet` on a textured block returns an array of four elements.

**Collision objects**

### C8

- claim: `GetCollisionObjProperty` is called on a reference and takes nodeName (string) and propertyID (0 to 7); it returns a float read from the collision object on that node, if there is one. The ids are 0 friction, 1 restitution, 2 linear damping, 3 angular damping, 4 to 6 inertia about X, Y and Z, 7 body mass. The page explains them: restitution below 1.0 loses energy in a collision and above 1.0 gains it; a damping of 0.1 takes away a tenth of the velocity each second; mass is in kilograms and a mass of zero means a body that cannot be moved. `GetCollisionObjLayerType` takes nodeName and returns the layer type of that collision object as an integer; its page lists no values.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCollisionObjProperty
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetCollisionObjLayerType (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Property 7 of a fixed static object's collision returns a number above zero.

### C9

- claim: `GetAngularVelocity`, short `GetAngVel`, is called on a reference and takes nodeName (string) and axis (X, Y or Z); it returns how fast the collision object on that node turns about that axis, in revolutions per second. `GetAngularVelocityAlt` takes nodeName, three script variables resX, resY and resZ, and getGlobal (0 or 1, optional); it writes the three axis values, relative to the object's own axes unless getGlobal is not zero. `GetLinearVelocityAlt` takes nodeName, resX, resY, resZ and getLocal (0 or 1, optional); it writes the linear velocity along the world axes, or the object's own axes when getLocal is not zero, in units of a tenth of a metre per second, which the page equates with 7 game units per second. Both variants return 1 on success; when the node is missing or has no movable collision object they return 0 and leave the variables alone.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAngularVelocity
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetAngularVelocityAlt (saved 2026-11-21), https://geckwiki.com/index.php?title=GetLinearVelocityAlt (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetAngularVelocityAlt` on a node without a collision object sets the three variables to 0.

**Contact**

### C10

- claim: These are called on a reference and ask what its collision touches. `GetHasContact` takes objectRefOrList, one reference or a form list of them, and returns 1 when the caller touches it or any of the list. `GetHasContactBase` takes baseFormOrList and tests for any touched reference of that base form or of a form in the list. `GetHasContactType` takes typeID and tests for any touched reference whose base form has that form type code. The three can be conditions. `GetContactRefs` returns an array of all object and actor references being touched. `GetHasPhantom` returns 1 when the reference's model has collision of the phantom shape kind, and always 1 for an actor.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHasContact
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetHasContactBase (saved 2026-11-21), https://geckwiki.com/index.php?title=GetHasContactType (saved 2026-11-21), https://geckwiki.com/index.php?title=GetContactRefs (saved 2026-11-21), https://geckwiki.com/index.php?title=GetHasPhantom (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetHasContact` returns 1 for a reference that the array from `GetContactRefs`, read in the same frame, does not hold.

**Position and rotation**

### C11

- claim: `GetAngleEx` is called on a reference and takes three script variables resAngleX, resAngleY and resAngleZ and getLocal (0 or 1, optional); it writes the reference's rotation in degrees, the extrinsic, world-axis rotation by default and the intrinsic, own-axis rotation when getLocal is not zero. `GetEditorPosition` takes six script variables, outPosX, outPosY, outPosZ, outRotX, outRotY and outRotZ, writes the position and rotation at which the reference was placed in the editor, and returns the cell it was placed in; for a reference that was not placed in the editor it returns 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAngleEx
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetEditorPosition (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetEditorPosition` on a reference created by a script returns a cell.

**Related references**

### C12

- claim: `GetEnableChildren` is called on a reference and returns an array of the references that have it as their enable parent. `GetLinkedChildren` returns an array of the references linked to it. `GetFormRefs` takes BaseForm and IncludeExteriors (integer, default 0) and returns an array of the loaded references of that base form, loaded meaning found in a loaded cell or world space; by default interiors and persistent cells are searched, and with 1 loaded exterior cells too.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEnableChildren
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetLinkedChildren (saved 2026-11-21), https://geckwiki.com/index.php?title=GetFormRefs (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetFormRefs` without the second argument returns a reference that sits in a loaded exterior cell and is not persistent.

**Crosshair and HUD**

### C13

- claim: `GetCrosshairRefEx` takes nothing and returns the reference under the crosshair at any distance, where the extender's `GetCrosshairRef` is limited to activation range. When the thing under the crosshair is the water of a cell the result is not a valid reference. The page warns that use of the function was found to cause a lasting frame stutter and advises `ObjectUnderReticle` instead. `GetEnemyHealthTarget` takes nothing and returns the actor whose health bar the HUD is showing, or nothing when no enemy health bar is visible.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCrosshairRefEx
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetEnemyHealthTarget (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetCrosshairRefEx` returns nothing for an object that is under the crosshair and beyond activation range.

**Interaction and kind**

### C14

- claim: `GetInteractionDisabled` is called on a reference or takes baseForm, and returns 1 when `SetInteractionDisabled` has switched interaction with it off. `GetInteractionDisabledType` takes typeCode and returns 1 when `SetInteractionDisabledType` has switched interaction off for that form type. `GetIsImmobile` is called on an actor or takes object, a base form, and returns 1 when the actor cannot move. `GetIsItem` is called on a reference or takes baseForm, and returns 1 when the form is of a type that an inventory can hold.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetInteractionDisabled
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetInteractionDisabledType (saved 2026-11-21), https://geckwiki.com/index.php?title=GetIsImmobile (saved 2026-11-21), https://geckwiki.com/index.php?title=GetIsItem (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetIsItem` returns 1 for a static object.

## Compatibility notes

This project's remarks, not claims of the pages. Node and block names are names inside the player's model files and reach the rebuild through its own scene graph. The physics units stated here (kilograms, tenths of a metre per second, revolutions per second) are what scripts expect to read whatever physics engine a rebuild uses. The fork that adds partial node paths is a different plugin with its own name and is outside this rebuild file.

## Open questions

- Which layer type numbers does `GetCollisionObjLayerType` return?
- Are primitives added with `AddPrimitive` kept in the save?
