---
topic: jip-globals-grass-imagespace-impact
system: script
status: draft
---

# JIP LN NVSE script functions: global variables, grass, image spaces, impact data and keywords

## Scope

The functions of the JIP LN plugin that the register files first under the families Global Variable, Grass, Imagespace, Impact Data and Keyword. 24 names.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetGlobalVariable | https://geckwiki.com/index.php?title=GetGlobalVariable | 2026-11-21 |
| GECK Wiki, SetGlobalVariable | https://geckwiki.com/index.php?title=SetGlobalVariable | 2026-11-21 |
| GECK Wiki, SetGlobalValue | https://geckwiki.com/index.php?title=SetGlobalValue | 2026-11-21 |
| GECK Wiki, SetGlobalRef | https://geckwiki.com/index.php?title=SetGlobalRef | 2026-11-21 |
| GECK Wiki, GetGlobalRef | https://geckwiki.com/index.php?title=GetGlobalRef | 2026-11-21 |
| GECK Wiki, GetGrassModel | https://geckwiki.com/index.php?title=GetGrassModel | 2026-11-21 |
| GECK Wiki, SetGrassModel | https://geckwiki.com/index.php?title=SetGrassModel | 2026-11-21 |
| GECK Wiki, GetGrassTraitNumeric | https://geckwiki.com/index.php?title=GetGrassTraitNumeric | 2026-11-21 |
| GECK Wiki, SetGrassTraitNumeric | https://geckwiki.com/index.php?title=SetGrassTraitNumeric | 2026-11-21 |
| GECK Wiki, GetActiveIMODs | https://geckwiki.com/index.php?title=GetActiveIMODs | 2026-11-21 |
| GECK Wiki, GetImageSpaceTrait | https://geckwiki.com/index.php?title=GetImageSpaceTrait | 2026-11-21 |
| GECK Wiki, SetImageSpaceTrait | https://geckwiki.com/index.php?title=SetImageSpaceTrait | 2026-11-21 |
| GECK Wiki, GetImageSpaceModTrait | https://geckwiki.com/index.php?title=GetImageSpaceModTrait | 2026-11-21 |
| GECK Wiki, SetImageSpaceModTrait | https://geckwiki.com/index.php?title=SetImageSpaceModTrait | 2026-11-21 |
| GECK Wiki, GetImpactDataModel | https://geckwiki.com/index.php?title=GetImpactDataModel | 2026-11-21 |
| GECK Wiki, SetImpactDataModel | https://geckwiki.com/index.php?title=SetImpactDataModel | 2026-11-21 |
| GECK Wiki, GetImpactDataTrait | https://geckwiki.com/index.php?title=GetImpactDataTrait | 2026-11-21 |
| GECK Wiki, SetImpactDataTraitNumeric | https://geckwiki.com/index.php?title=SetImpactDataTraitNumeric | 2026-11-21 |
| GECK Wiki, SetImpactDataTraitForm | https://geckwiki.com/index.php?title=SetImpactDataTraitForm | 2026-11-21 |
| GECK Wiki, GetImpactDataSetForm | https://geckwiki.com/index.php?title=GetImpactDataSetForm | 2026-11-21 |
| GECK Wiki, SetImpactDataSetForm | https://geckwiki.com/index.php?title=SetImpactDataSetForm | 2026-11-21 |
| GECK Wiki, AssignKeyword | https://geckwiki.com/index.php?title=AssignKeyword | 2026-11-21 |
| GECK Wiki, HasKeyword | https://geckwiki.com/index.php?title=HasKeyword | 2026-11-21 |
| GECK Wiki, GetKeywordForms | https://geckwiki.com/index.php?title=GetKeywordForms | 2026-11-21 |

## Claims

**Global variables**

### C1

- claim: `GetGlobalVariable` takes global, a form, and returns its value as a float; `SetGlobalVariable` takes global and newValue (float). Both exist for globals of other mods that a script cannot name directly: the script first builds a form from a plugin name and a form id and then passes it. `SetGlobalValue`, short `SGV`, takes global, typed as a string in its syntax line, and value (float), sets a numeric global and returns the value it had before.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetGlobalVariable
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetGlobalVariable (saved 2026-11-21), https://geckwiki.com/index.php?title=SetGlobalValue (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `SetGlobalValue` on a global that held 20 returns the new value instead of 20.

### C2

- claim: `SetGlobalRef` stores a form in a global variable, which otherwise holds only numbers. It takes global and anyForm; called on a reference with only the global, it stores that reference. `GetGlobalRef` takes global and returns the stored value as a form; the page says a form has to have been stored there with `SetGlobalRef` before.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetGlobalRef
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetGlobalRef (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetGlobalRef` with a form, `GetGlobalRef` on that global returns a different form.

**Grass**

### C3

- claim: `GetGrassModel` takes grass and returns the path of its model as a string; `SetGrassModel` takes grass and modelPath (string), with no return value in its syntax line.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetGrassModel
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetGrassModel (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A path set with `SetGrassModel` is not what `GetGrassModel` returns.

### C4

- claim: `GetGrassTraitNumeric` takes grass and traitID (0 to 9) and returns a float; `SetGrassTraitNumeric` takes the same and newValue (float). The traits are 0 density, 1 minimum slope, 2 maximum slope, 3 the amount of units from water, 4 the kind of units-from-water test, 5 position range, 6 height range, 7 colour range, 8 wave period, 9 a flags mask. Trait 4 takes 0 above at least, 1 above at most, 2 below at least, 3 below at most, 4 either at least, 5 either at most, 6 either at most above, 7 either at most below. The mask bits of trait 9 are 1 vertex lighting, 2 uniform scaling, 4 fit to slope.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetGrassTraitNumeric
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetGrassTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After setting trait 5 to 20, reading trait 5 returns another number.

**Image spaces**

### C5

- claim: `GetActiveIMODs` takes nothing and returns an array of all image space modifiers that are active at the moment.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActiveIMODs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With one modifier applied by script and still running, the array does not hold it.

### C6

- claim: `GetImageSpaceTrait` takes imageSpace and traitID (0 to 32) and returns a float; `SetImageSpaceTrait` takes the same and newValue (float) and has no return value in its syntax line. Both came from an older plugin for Fallout 3. Traits 0 to 14 are the HDR values: 0 eye adapt speed, 1 blur radius, 2 blur passes, 3 emissive multiplier, 4 target luminance, 5 upper luminance clamp, 6 bright scale, 7 bright clamp, 8 luminance ramp without texture, 9 luminance ramp minimum, 10 luminance ramp maximum, 11 sunlight dimmer, 12 grass dimmer, 13 tree dimmer, 14 skin dimmer. Traits 15 to 17 are bloom: blur radius, alpha multiplier interior, alpha multiplier exterior. Traits 18 to 20 are the get-hit values: blur radius, blur damping contrast, damping contrast. Traits 21 to 24 are night eye: tint red, green, blue, and brightness. Traits 25 to 32 are cinematic: 25 saturation, 26 contrast average luminance, 27 contrast, 28 brightness, 29 to 31 tint red, green, blue, 32 tint value.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetImageSpaceTrait
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetImageSpaceTrait (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Trait 15 of an image space returns a number other than the bloom blur radius the editor shows.

### C7

- claim: `GetImageSpaceModTrait` takes imageSpaceMod and traitID (0 to 67) and returns a float; `SetImageSpaceModTrait` takes the same and newValue (float) and has no return value in its syntax line. Both came from an older plugin for Fallout 3. Trait 0 is the duration, 1 and 2 the centre X and Y of the radial blur. Traits 3 to 44 come in pairs, the odd id the multiply value and the next even id the add value, in this order: HDR eye adapt speed (3, 4), blur radius, skin dimmer, emissive multiplier, target luminance, upper luminance clamp, bright scale, bright clamp, luminance ramp without texture, luminance ramp minimum, luminance ramp maximum, sunlight dimmer, grass dimmer, tree dimmer (29, 30); bloom blur radius (31, 32), alpha multiplier interior, alpha multiplier exterior (35, 36); cinematic saturation (37, 38), contrast, contrast average luminance, brightness (43, 44). Then 45 blur radius, 46 double vision strength, 47 to 50 cinematic tint red, green, blue, alpha, 51 to 54 cinematic fade red, green, blue, alpha, 55 to 59 radial blur strength, ramp up, up start, ramp down, down start, 60 to 62 depth of field strength, distance, range, 63 full-screen motion blur strength, 64 animable (0 or 1), 65 radial blur uses target (0 or 1), 66 depth of field uses target (0 or 1), 67 depth of field mode.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetImageSpaceModTrait
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetImageSpaceModTrait (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Trait 45 of a modifier returns a number other than its blur radius.

**Impact data**

### C8

- claim: `GetImpactDataModel` takes impactData and returns its model path as a string. `SetImpactDataModel` takes impactData and modelPath (string); the path is relative to the meshes folder of the data folder.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetImpactDataModel
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetImpactDataModel (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A path set with `SetImpactDataModel` is not what `GetImpactDataModel` returns.

### C9

- claim: Reading and writing impact data use different numberings. `GetImpactDataTrait` takes impactData and traitID (0 to 17) and returns a float or a form: 0 duration, 1 orientation (0 surface normal, 1 projectile vector, 2 projectile reflection), 2 angle threshold, 3 placement radius, 4 sound level (0 loud, 1 normal, 2 silent), 5 texture set, 6 sound 1, 7 sound 2, 8 and 9 minimum and maximum width, 10 and 11 minimum and maximum height, 12 depth, 13 shininess, 14 scale, 15 passes, 16 a flags mask, 17 colour as one number of red, green and blue with three decimal digits each. `SetImpactDataTraitNumeric` takes impactData, traitID (0 to 14) and newValue (float): ids 0 to 4 as for reading, then 5 and 6 width, 7 and 8 height, 9 depth, 10 shininess, 11 scale, 12 passes, 13 the flags mask, 14 the colour. `SetImpactDataTraitForm` takes impactData, traitID (0 to 2) and newValue (form): 0 texture set, 1 sound 1, 2 sound 2. The mask bits are 1 no decal data, 2 has parallax, 4 alpha blending, 8 alpha testing.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetImpactDataTrait
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetImpactDataTraitNumeric (saved 2026-11-21), https://geckwiki.com/index.php?title=SetImpactDataTraitForm (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetImpactDataTraitNumeric` with id 10 and value 3, `GetImpactDataTrait` with id 13 returns a number other than 3.

### C10

- claim: `GetImpactDataSetForm` takes impactDataSet and materialType (0 to 11) and returns the impact data in that slot. `SetImpactDataSetForm` takes the same and impactData (optional); without it the slot is emptied. The material types are 0 stone, 1 dirt, 2 grass, 3 glass, 4 metal, 5 wood, 6 organic, 7 cloth, 8 water, 9 hollow metal, 10 organic bug, 11 organic glow.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetImpactDataSetForm
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetImpactDataSetForm (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetImpactDataSetForm` with set and slot only, `GetImpactDataSetForm` for that slot still returns a form.

**Keywords**

### C11

- claim: A keyword is a string that scripts attach to forms at run time. `AssignKeyword` takes form, which may be one form or a form list, and keyword (string). `HasKeyword` takes form and keyword and tells whether the form has the keyword; a reference whose base form has the keyword also counts. `GetKeywordForms` takes keyword and returns an array of the forms that have it. The syntax lines give no return types. The page of `HasKeyword` adds that testing one keyword is faster than searching a form list of the same members.
- tag: documented
- source: https://geckwiki.com/index.php?title=AssignKeyword
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=HasKeyword (saved 2026-11-21), https://geckwiki.com/index.php?title=GetKeywordForms (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `HasKeyword` on a reference returns false although the keyword was assigned to its base form.

## Compatibility notes

This project's remarks, not claims of the pages. The pages do not say whether keywords and stored global references are kept in the save or have to be assigned again each session; a rebuild has to settle that by observation before mods that rely on either are supported.

## Open questions

- Are keywords kept in the save?
- Is the global argument of `SetGlobalValue` a string, as its syntax line types it, or the global's editor id written bare, as its example shows?
- What are the units of the colour number of impact data: the page writes it as nine decimal digits.
