---
topic: johnnyguitar-markers-shaders-nodes
system: script
status: draft
---

# JohnnyGuitar NVSE script functions: audio markers, cell data, dialogue links, effect shaders, lighting templates, model nodes and navigation meshes

## Scope

The functions of JohnnyGuitar NVSE that the register files first under the families Audio Markers, Cell, Crosshair, Dialogue, Game Effect (without one name that waits for a second read), ID, Inventory, Light, Model, Name and Navmesh, and the eleven names whose pages are marked incomplete. 43 names.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, AudioMarkerGetCurrent | https://geckwiki.com/index.php?title=AudioMarkerGetCurrent | 2026-11-21 |
| GECK Wiki, AudioMarkerGetController | https://geckwiki.com/index.php?title=AudioMarkerGetController | 2026-11-21 |
| GECK Wiki, AudioMarkerSetController | https://geckwiki.com/index.php?title=AudioMarkerSetController | 2026-11-21 |
| GECK Wiki, AudioMarkerGetProperty | https://geckwiki.com/index.php?title=AudioMarkerGetProperty | 2026-11-21 |
| GECK Wiki, AudioMarkerSetProperty | https://geckwiki.com/index.php?title=AudioMarkerSetProperty | 2026-11-21 |
| GECK Wiki, GetAcousticSpace | https://geckwiki.com/index.php?title=GetAcousticSpace | 2026-11-21 |
| GECK Wiki, SetAcousticSpace | https://geckwiki.com/index.php?title=SetAcousticSpace | 2026-11-21 |
| GECK Wiki, SetCellEncounterZone | https://geckwiki.com/index.php?title=SetCellEncounterZone | 2026-11-21 |
| GECK Wiki, UpdateCrosshairPrompt | https://geckwiki.com/index.php?title=UpdateCrosshairPrompt | 2026-11-21 |
| GECK Wiki, GetParentTopic | https://geckwiki.com/index.php?title=GetParentTopic | 2026-11-21 |
| GECK Wiki, DialogResponseAddRelatedTopic | https://geckwiki.com/index.php?title=DialogResponseAddRelatedTopic | 2026-11-21 |
| GECK Wiki, DialogResponseRelatedGetAll | https://geckwiki.com/index.php?title=DialogResponseRelatedGetAll | 2026-11-21 |
| GECK Wiki, GetActorEffectType | https://geckwiki.com/index.php?title=GetActorEffectType | 2026-11-21 |
| GECK Wiki, GetEffectShaderTexturePath | https://geckwiki.com/index.php?title=GetEffectShaderTexturePath | 2026-11-21 |
| GECK Wiki, SetEffectShaderTexturePath | https://geckwiki.com/index.php?title=SetEffectShaderTexturePath | 2026-11-21 |
| GECK Wiki, GetEffectShaderTraitNumeric | https://geckwiki.com/index.php?title=GetEffectShaderTraitNumeric | 2026-11-21 |
| GECK Wiki, SetEffectShaderTraitNumeric | https://geckwiki.com/index.php?title=SetEffectShaderTraitNumeric | 2026-11-21 |
| GECK Wiki, GetEditorID | https://geckwiki.com/index.php?title=GetEditorID | 2026-11-21 |
| GECK Wiki, GetItemEffectString | https://geckwiki.com/index.php?title=GetItemEffectString | 2026-11-21 |
| GECK Wiki, GetLocationName | https://geckwiki.com/index.php?title=GetLocationName | 2026-11-21 |
| GECK Wiki, GetLightingTemplateTraitNumeric | https://geckwiki.com/index.php?title=GetLightingTemplateTraitNumeric | 2026-11-21 |
| GECK Wiki, SetLightingTemplateTraitNumeric | https://geckwiki.com/index.php?title=SetLightingTemplateTraitNumeric | 2026-11-21 |
| GECK Wiki, GetLightingTemplateCell | https://geckwiki.com/index.php?title=GetLightingTemplateCell | 2026-11-21 |
| GECK Wiki, SetLightingTemplateCell | https://geckwiki.com/index.php?title=SetLightingTemplateCell | 2026-11-21 |
| GECK Wiki, GetNiBound | https://geckwiki.com/index.php?title=GetNiBound | 2026-11-21 |
| GECK Wiki, GetSwitchNodeIndex | https://geckwiki.com/index.php?title=GetSwitchNodeIndex | 2026-11-21 |
| GECK Wiki, SetSwitchNodeIndex | https://geckwiki.com/index.php?title=SetSwitchNodeIndex | 2026-11-21 |
| GECK Wiki, GetNiLODLevel | https://geckwiki.com/index.php?title=GetNiLODLevel | 2026-11-21 |
| GECK Wiki, SetNiLODLevel | https://geckwiki.com/index.php?title=SetNiLODLevel | 2026-11-21 |
| GECK Wiki, GetNearestNavMeshTriangle | https://geckwiki.com/index.php?title=GetNearestNavMeshTriangle | 2026-11-21 |
| GECK Wiki, GetPointInNavMesh | https://geckwiki.com/index.php?title=GetPointInNavMesh | 2026-11-21 |
| GECK Wiki, AddNavmeshObstacle | https://geckwiki.com/index.php?title=AddNavmeshObstacle | 2026-11-21 |
| GECK Wiki, FaceGenGetNthProperty | https://geckwiki.com/index.php?title=FaceGenGetNthProperty | 2026-11-21 |
| GECK Wiki, FaceGenSetNthProperty | https://geckwiki.com/index.php?title=FaceGenSetNthProperty | 2026-11-21 |
| GECK Wiki, GetAlphaPropertyValue | https://geckwiki.com/index.php?title=GetAlphaPropertyValue | 2026-11-21 |
| GECK Wiki, SetAlphaPropertyValue | https://geckwiki.com/index.php?title=SetAlphaPropertyValue | 2026-11-21 |
| GECK Wiki, GetStencilPropertyValue | https://geckwiki.com/index.php?title=GetStencilPropertyValue | 2026-11-21 |
| GECK Wiki, SetStencilPropertyValue | https://geckwiki.com/index.php?title=SetStencilPropertyValue | 2026-11-21 |
| GECK Wiki, IsNiSequenceActive | https://geckwiki.com/index.php?title=IsNiSequenceActive | 2026-11-21 |
| GECK Wiki, UpdateScenegraph | https://geckwiki.com/index.php?title=UpdateScenegraph | 2026-11-21 |
| GECK Wiki, RemoveHighlightedRef | https://geckwiki.com/index.php?title=RemoveHighlightedRef | 2026-11-21 |
| GECK Wiki, SetOnGeneralSubtitleEventHandler | https://geckwiki.com/index.php?title=SetOnGeneralSubtitleEventHandler | 2026-11-21 |
| GECK Wiki, SetOnTakeBackItemEventHandler | https://geckwiki.com/index.php?title=SetOnTakeBackItemEventHandler | 2026-11-21 |

## Claims

**Audio markers**

### C1

- claim: `AudioMarkerGetCurrent`, short `AMKGetCur`, returns the audio marker that is active now. The other four are called on an audio marker reference. `AudioMarkerGetController`, short `AMKGetCtrl`, returns the marker's media location controller and `AudioMarkerSetController`, short `AMKSetCtrl`, takes one. `AudioMarkerGetProperty`, short `AMKGetProp`, takes an integer that selects a property and returns a float: 0 radius, 1 the trigger percentage of layer 2, 2 the trigger percentage of layer 3; `AudioMarkerSetProperty`, short `AMKSetProp`, takes the same integer and the new value (float). The three getters may be used as conditions; the two setters are for scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=AudioMarkerGetCurrent
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=AudioMarkerGetController (saved 2026-11-21), https://geckwiki.com/index.php?title=AudioMarkerSetController (saved 2026-11-21), https://geckwiki.com/index.php?title=AudioMarkerGetProperty (saved 2026-11-21), https://geckwiki.com/index.php?title=AudioMarkerSetProperty (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `AudioMarkerSetProperty 0 2000` on a marker, `AudioMarkerGetProperty 0` on it returns another number.

**Cells**

### C2

- claim: `GetAcousticSpace` takes cell and returns the acoustic space tied to it. `SetAcousticSpace` takes cell and acousticSpace (optional) and clears the cell's acoustic space when the second argument is left out. `SetCellEncounterZone`, short `SetCellZone`, takes cell and zone (optional), returns 1 on success, else 0, and removes the cell's encounter zone when zone is left out.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAcousticSpace
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetAcousticSpace (saved 2026-11-21), https://geckwiki.com/index.php?title=SetCellEncounterZone (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetAcousticSpace` with only the cell, `GetAcousticSpace` still returns a form.

**Crosshair prompt**

### C3

- claim: `UpdateCrosshairPrompt` takes nothing. It makes the game work out again and redraw the prompt under the crosshair, such as the prompt to interact or to pick up.
- tag: documented
- source: https://geckwiki.com/index.php?title=UpdateCrosshairPrompt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a script changed the name of the object under the crosshair and called it, the prompt still shows the old name while the crosshair has not moved.

**Dialogue**

### C4

- claim: `GetParentTopic` takes an info form and returns the topic it belongs to; it is for scripts only. `DialogResponseAddRelatedTopic` takes topicInfoResponse (an info), topic, type and position (integers) and adds the topic to the info's related topics of that type; `DialogResponseRelatedGetAll` takes an info and a response type and returns an array. The types are 0 link from, 1 choices, 2 follow-ups. The second page's own example passes only the info.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetParentTopic
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=DialogResponseAddRelatedTopic (saved 2026-11-21), https://geckwiki.com/index.php?title=DialogResponseRelatedGetAll (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `DialogResponseAddRelatedTopic` with type 1, the array from `DialogResponseRelatedGetAll` for type 1 does not hold the topic.

**Effects**

### C5

- claim: `GetActorEffectType` takes actorEffect and returns its type: 0 actor effect, 1 disease, 2 power, 3 lesser power, 4 ability, 5 poison, 10 addiction, and -1 for a form that is not valid for the call. The page marks 2 and 3 as unused by the game.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorEffectType
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns 0 for an actor effect the editor shows as an ability.

### C6

- claim: `GetEffectShaderTexturePath` takes effectShader and textureID and returns a path as a string; `SetEffectShaderTexturePath` takes the same and path (string). The ids are 0 fill texture, 1 particle shader texture, 2 holes texture.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEffectShaderTexturePath
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetEffectShaderTexturePath (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A path set for id 0 is returned for id 2.

### C7

- claim: `GetEffectShaderTraitNumeric` takes effectShader and traitID and returns a float; `SetEffectShaderTraitNumeric` takes the same and value (float) and returns 1 on success. Most changes do not show while the shader is playing on something. The traits run from 0 to 76. 0 is a flags value. The membrane shader has 1 source blend mode, 2 blend operation, 3 depth test function and 23 destination blend mode. The fill or texture effect has 4 colour, 5 alpha fade-in time, 6 full alpha time, 7 alpha fade-out time, 8 persistent alpha ratio, 9 alpha pulse amplitude, 10 alpha pulse frequency, 11 and 12 texture animation speed in the two texture directions, 21 full alpha ratio. The edge effect has 13 fall-off, 14 colour, 15 alpha fade-in time, 16 full alpha time, 17 alpha fade-out time, 18 persistent alpha ratio, 19 alpha pulse amplitude, 20 alpha pulse frequency, 22 full alpha ratio. The particle shader has 24 source blend mode, 25 blend operation, 26 depth test function, 27 destination blend mode, 28 birth ramp-up time, 29 full birth time, 30 birth ramp-down time, 31 full birth ratio, 32 persistent birth ratio, 33 lifetime and 34 its variation, 35 initial speed along the normal and 56 its variation, 36 acceleration along the normal, 37 to 39 the three initial velocity components, 40 to 42 the three acceleration components, 43 and 44 scale keys 1 and 2, 45 and 46 their times, 57 initial rotation in degrees and 58 its variation, 59 rotation speed in degrees per second and 60 its variation. The colour keys are 47 to 49 colours 1 to 3, 50 to 52 their alphas, 53 to 55 their times. Then 61 the addon models form, 62 and 63 holes start and end time, 64 and 65 holes start and end value, 66 edge width, 67 edge colour, 68 explosion wind speed, 69 and 70 the texture counts in the two directions, 71 and 72 addon models fade-in and fade-out time, 73 and 74 addon models scale start and end, 75 and 76 addon models scale-in and scale-out time. The flags listed are 0 no membrane shader, 3 no particle shader, 4 edge effect inverse, 5 affect skin only. Blend modes are 1 zero, 2 one, 3 source colour, 4 inverse source colour, 5 source alpha, 6 inverted source alpha, 7 destination alpha, 8 inverted destination alpha, 9 destination colour, 10 inverse destination colour, 11 source alpha saturated. Blend operations are 1 add, 2 subtract, 3 reverse subtract, 4 minimum, 5 maximum. Depth test functions are 3 equal to, 4 normal, 5 greater than, 7 greater than or equal to, 8 always show.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEffectShaderTraitNumeric
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetEffectShaderTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetEffectShaderTraitNumeric` with id 13 and value 1.5 returns 1, `GetEffectShaderTraitNumeric` with id 13 returns another number.

**Identifiers and strings**

### C8

- claim: `GetEditorID` takes a form and returns its editor id as a string; for a reference it returns that reference's own editor id, an empty string when it has none. `GetItemEffectString` takes item, a base form, or is called on an item reference, and returns the effect text as the item card of a menu would show it, with the player's skills and the conditions of the effects taken into account. `GetLocationName` is called on a reference and returns the name of where it is, which may come from an interior cell, a world space or a region's map data; for the player it equals the location name the Pip-Boy shows. From version 5.18 an empty name is returned as an empty string.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEditorID
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetItemEffectString (saved 2026-11-21), https://geckwiki.com/index.php?title=GetLocationName (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetEditorID` on a reference without an editor id of its own returns the base form's editor id.

**Lighting templates**

### C9

- claim: `GetLightingTemplateTraitNumeric` takes lightTemplate and traitID (1 to 16) and returns a float; `SetLightingTemplateTraitNumeric` takes the same and newValue (float). The traits are 1 to 3 ambient colour red, green, blue, 4 to 6 directional colour red, green, blue, 7 to 9 fog colour red, green, blue, 10 fog near, 11 fog far, 12 directional rotation in the horizontal plane, 13 directional rotation vertical, 14 directional fade, 15 fog clip distance, 16 fog power. `GetLightingTemplateCell` takes lightTemplate and returns the cell whose values the template copies; `SetLightingTemplateCell` takes lightTemplate and cell.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLightingTemplateTraitNumeric
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetLightingTemplateTraitNumeric (saved 2026-11-21), https://geckwiki.com/index.php?title=GetLightingTemplateCell (saved 2026-11-21), https://geckwiki.com/index.php?title=SetLightingTemplateCell (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Trait 10 of a template returns its fog far value when near and far differ.

**Model nodes**

### C10

- claim: `GetNiBound` is called on a reference and takes a block name (string, optional) and a first person switch (integer, default 0); it returns an array with the centre X, Y, Z in world coordinates and the radius of the sphere that bounds the block, or the reference's root node when no block is named. `SetSwitchNodeIndex` takes a block name, an index and the first person switch and sets which child of a switch node is active; `GetSwitchNodeIndex` reads the active index, and its page prints the setter's name and argument list in its syntax line. `GetNiLODLevel` takes nothing and returns the global override of the level of detail for level-of-detail nodes; `SetNiLODLevel` takes an integer. All five are for scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNiBound
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetSwitchNodeIndex (saved 2026-11-21), https://geckwiki.com/index.php?title=SetSwitchNodeIndex (saved 2026-11-21), https://geckwiki.com/index.php?title=GetNiLODLevel (saved 2026-11-21), https://geckwiki.com/index.php?title=SetNiLODLevel (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetNiBound` without a block name returns an array of three elements.

**Navigation meshes**

### C11

- claim: `GetNearestNavMeshTriangle` takes posX, posY, posZ (floats), skipDisabled (0 or 1) and zLimit (float), for a point inside the loaded cell grid, and returns an array of four floats: the X, Y and Z of the centre of the nearest navigation mesh triangle and the distance to it. skipDisabled leaves disabled triangles out and zLimit bounds the search in height. `GetPointInNavMesh` has the same arguments and array for a point inside the loaded navigation mesh, giving the triangle the point is in. `AddNavmeshObstacle` is called on a reference, takes nothing and adds the reference to the list of navigation mesh obstacles; it is for scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNearestNavMeshTriangle
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetPointInNavMesh (saved 2026-11-21), https://geckwiki.com/index.php?title=AddNavmeshObstacle (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The array from `GetNearestNavMeshTriangle` has three elements.

**Pages marked incomplete**

### C12

- claim: Six pages are unfinished templates with a syntax line and no description. `FaceGenGetNthProperty`, short `FaceGGetNth`, takes target (an actor base), a property type (integer) and a property (integer); `FaceGenSetNthProperty`, short `FaceGSetNth`, takes the same and value (float). `GetAlphaPropertyValue` and `GetStencilPropertyValue` are called on a reference and take a property name (string), an item (integer) and a first person switch (integer); `SetAlphaPropertyValue` and `SetStencilPropertyValue` take a value (integer) before that switch. All are marked for scripts only. The return type slots of the template are not filled in, so the result types are not stated.
- tag: documented
- source: https://geckwiki.com/index.php?title=FaceGenGetNthProperty
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=FaceGenSetNthProperty (saved 2026-11-21), https://geckwiki.com/index.php?title=GetAlphaPropertyValue (saved 2026-11-21), https://geckwiki.com/index.php?title=SetAlphaPropertyValue (saved 2026-11-21), https://geckwiki.com/index.php?title=GetStencilPropertyValue (saved 2026-11-21), https://geckwiki.com/index.php?title=SetStencilPropertyValue (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The saved page of `FaceGenGetNthProperty` says what the property type numbers mean.

### C13

- claim: Five more pages are unfinished templates. `IsNiSequenceActive` is called on a reference and takes a sequence name (string), a block name (string) and a first person switch (integer). `UpdateScenegraph` is called on a reference and takes a type (integer), a time (float), an update-controllers switch (integer), a block name (string) and a first person switch. `RemoveHighlightedRef` is called on a reference and takes nothing. `SetOnGeneralSubtitleEventHandler` takes setOrRemove (integer), a script, flags (integer) and one unnamed integer; its page has one sentence, that the event fires when a general subtitle is displayed. `SetOnTakeBackItemEventHandler` takes setOrRemove, a script, flags and two forms. Which arguments are optional, the defaults and the results are left as template placeholders.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsNiSequenceActive
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=UpdateScenegraph (saved 2026-11-21), https://geckwiki.com/index.php?title=RemoveHighlightedRef (saved 2026-11-21), https://geckwiki.com/index.php?title=SetOnGeneralSubtitleEventHandler (saved 2026-11-21), https://geckwiki.com/index.php?title=SetOnTakeBackItemEventHandler (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The saved page of `UpdateScenegraph` says what its type argument selects.

## Compatibility notes

This project's remarks, not claims of the pages. The blend mode, blend operation and depth test numbers are those of the effect shader record, so a rebuild reads them from the record and maps them to its renderer.

## Open questions

- Are the 0, 3, 4, 5 of the effect shader flags bit numbers or values? The page lists them without saying.
- What does `DialogResponseRelatedGetAll` return when the response type is left out?
- What are the arguments of `GetSwitchNodeIndex`? Its page shows the setter's.
