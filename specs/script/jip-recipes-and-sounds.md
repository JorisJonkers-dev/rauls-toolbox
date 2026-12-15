---
topic: jip-recipes-and-sounds
system: script
status: draft
---

# JIP LN NVSE script functions: recipes and sounds

## Scope

The functions of the JIP LN plugin that the register files first under the two recipe families and the sound family. 41 names. The recipe menu's own functions are in jip-ui-2.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetRecipeInputForms | https://geckwiki.com/index.php?title=GetRecipeInputForms | 2026-11-21 |
| GECK Wiki, GetRecipeInputCount | https://geckwiki.com/index.php?title=GetRecipeInputCount | 2026-11-21 |
| GECK Wiki, SetRecipeInputCount | https://geckwiki.com/index.php?title=SetRecipeInputCount | 2026-11-21 |
| GECK Wiki, AddRecipeInputForm | https://geckwiki.com/index.php?title=AddRecipeInputForm | 2026-11-21 |
| GECK Wiki, RemoveRecipeInputForm | https://geckwiki.com/index.php?title=RemoveRecipeInputForm | 2026-11-21 |
| GECK Wiki, ReplaceRecipeInputForm | https://geckwiki.com/index.php?title=ReplaceRecipeInputForm | 2026-11-21 |
| GECK Wiki, GetRecipeOutputForms | https://geckwiki.com/index.php?title=GetRecipeOutputForms | 2026-11-21 |
| GECK Wiki, GetRecipeOutputCount | https://geckwiki.com/index.php?title=GetRecipeOutputCount | 2026-11-21 |
| GECK Wiki, SetRecipeOutputCount | https://geckwiki.com/index.php?title=SetRecipeOutputCount | 2026-11-21 |
| GECK Wiki, AddRecipeOutputForm | https://geckwiki.com/index.php?title=AddRecipeOutputForm | 2026-11-21 |
| GECK Wiki, RemoveRecipeOutputForm | https://geckwiki.com/index.php?title=RemoveRecipeOutputForm | 2026-11-21 |
| GECK Wiki, ReplaceRecipeOutputForm | https://geckwiki.com/index.php?title=ReplaceRecipeOutputForm | 2026-11-21 |
| GECK Wiki, GetRecipeRequiredSkill | https://geckwiki.com/index.php?title=GetRecipeRequiredSkill | 2026-11-21 |
| GECK Wiki, SetRecipeRequiredSkill | https://geckwiki.com/index.php?title=SetRecipeRequiredSkill | 2026-11-21 |
| GECK Wiki, GetRecipeRequiredSkillLevel | https://geckwiki.com/index.php?title=GetRecipeRequiredSkillLevel | 2026-11-21 |
| GECK Wiki, SetRecipeRequiredSkillLevel | https://geckwiki.com/index.php?title=SetRecipeRequiredSkillLevel | 2026-11-21 |
| GECK Wiki, GetRecipeCategory | https://geckwiki.com/index.php?title=GetRecipeCategory | 2026-11-21 |
| GECK Wiki, SetRecipeCategory | https://geckwiki.com/index.php?title=SetRecipeCategory | 2026-11-21 |
| GECK Wiki, GetRecipeSubcategory | https://geckwiki.com/index.php?title=GetRecipeSubcategory | 2026-11-21 |
| GECK Wiki, SetRecipeSubcategory | https://geckwiki.com/index.php?title=SetRecipeSubcategory | 2026-11-21 |
| GECK Wiki, GetFormRecipes | https://geckwiki.com/index.php?title=GetFormRecipes | 2026-11-21 |
| GECK Wiki, GetFormRecipeOutputs | https://geckwiki.com/index.php?title=GetFormRecipeOutputs | 2026-11-21 |
| GECK Wiki, AddRecipeCondition | https://geckwiki.com/index.php?title=AddRecipeCondition | 2026-11-21 |
| GECK Wiki, GetSoundFlag | https://geckwiki.com/index.php?title=GetSoundFlag | 2026-11-21 |
| GECK Wiki, SetSoundFlag | https://geckwiki.com/index.php?title=SetSoundFlag | 2026-11-21 |
| GECK Wiki, GetSoundTraitNumeric | https://geckwiki.com/index.php?title=GetSoundTraitNumeric | 2026-11-21 |
| GECK Wiki, SetSoundTraitNumeric | https://geckwiki.com/index.php?title=SetSoundTraitNumeric | 2026-11-21 |
| GECK Wiki, GetSoundSourceFile | https://geckwiki.com/index.php?title=GetSoundSourceFile | 2026-11-21 |
| GECK Wiki, SetSoundSourceFile | https://geckwiki.com/index.php?title=SetSoundSourceFile | 2026-11-21 |
| GECK Wiki, GetPickupSound | https://geckwiki.com/index.php?title=GetPickupSound | 2026-11-21 |
| GECK Wiki, SetPickupSound | https://geckwiki.com/index.php?title=SetPickupSound | 2026-11-21 |
| GECK Wiki, GetPutdownSound | https://geckwiki.com/index.php?title=GetPutdownSound | 2026-11-21 |
| GECK Wiki, SetPutdownSound | https://geckwiki.com/index.php?title=SetPutdownSound | 2026-11-21 |
| GECK Wiki, IsSoundPlaying | https://geckwiki.com/index.php?title=IsSoundPlaying | 2026-11-21 |
| GECK Wiki, GetSoundPlayers | https://geckwiki.com/index.php?title=GetSoundPlayers | 2026-11-21 |
| GECK Wiki, StopSound | https://geckwiki.com/index.php?title=StopSound | 2026-11-21 |
| GECK Wiki, PlaySound3DNode | https://geckwiki.com/index.php?title=PlaySound3DNode | 2026-11-21 |
| GECK Wiki, IsMusicPlaying | https://geckwiki.com/index.php?title=IsMusicPlaying | 2026-11-21 |
| GECK Wiki, SetMusicState | https://geckwiki.com/index.php?title=SetMusicState | 2026-11-21 |
| GECK Wiki, GetGameVolume | https://geckwiki.com/index.php?title=GetGameVolume | 2026-11-21 |
| GECK Wiki, SetGameVolume | https://geckwiki.com/index.php?title=SetGameVolume | 2026-11-21 |

## Claims

**Recipe ingredients and products**

### C1

- claim: A recipe has a list of input entries, each a base form with a count. `GetRecipeInputForms` takes recipe and returns an array of the input forms. `GetRecipeInputCount` takes recipe and input and returns how many of that form the recipe needs; `SetRecipeInputCount` takes recipe, input and count. `AddRecipeInputForm` takes recipe, ingredient and count and adds an entry; `RemoveRecipeInputForm` takes recipe and input and removes the entry; `ReplaceRecipeInputForm` takes recipe, old and new and swaps the form of an entry. The changing functions have no return value in their syntax lines.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRecipeInputForms
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetRecipeInputCount (saved 2026-11-21), https://geckwiki.com/index.php?title=SetRecipeInputCount (saved 2026-11-21), https://geckwiki.com/index.php?title=AddRecipeInputForm (saved 2026-11-21), https://geckwiki.com/index.php?title=RemoveRecipeInputForm (saved 2026-11-21), https://geckwiki.com/index.php?title=ReplaceRecipeInputForm (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `AddRecipeInputForm`, the array from `GetRecipeInputForms` has the same length as before.

### C2

- claim: The output entries mirror the input entries. `GetRecipeOutputForms` takes recipe and returns an array of the forms produced; `GetRecipeOutputCount` takes recipe and output and returns the amount produced; `SetRecipeOutputCount` takes recipe, output and count. `AddRecipeOutputForm` takes recipe, output and count; `RemoveRecipeOutputForm` takes recipe and output; `ReplaceRecipeOutputForm` takes recipe, old and new.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRecipeOutputForms
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetRecipeOutputCount (saved 2026-11-21), https://geckwiki.com/index.php?title=SetRecipeOutputCount (saved 2026-11-21), https://geckwiki.com/index.php?title=AddRecipeOutputForm (saved 2026-11-21), https://geckwiki.com/index.php?title=RemoveRecipeOutputForm (saved 2026-11-21), https://geckwiki.com/index.php?title=ReplaceRecipeOutputForm (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetRecipeOutputCount` with 2 for a product, `GetRecipeOutputCount` for it returns another number.

**Recipe requirements and place**

### C3

- claim: `GetRecipeRequiredSkill` takes recipe and returns the actor value code of the skill it requires, 44 for Survival in the page's example; `SetRecipeRequiredSkill` takes recipe and actorValueCode. `GetRecipeRequiredSkillLevel` takes recipe and returns the skill level needed; `SetRecipeRequiredSkillLevel` takes recipe and skillLevel.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRecipeRequiredSkill
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetRecipeRequiredSkill (saved 2026-11-21), https://geckwiki.com/index.php?title=GetRecipeRequiredSkillLevel (saved 2026-11-21), https://geckwiki.com/index.php?title=SetRecipeRequiredSkillLevel (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetRecipeRequiredSkill` with 40, `GetRecipeRequiredSkill` returns another code.

### C4

- claim: `GetRecipeCategory` takes recipe and returns its category form, which decides at which kind of station the recipe is offered; `SetRecipeCategory` takes recipe and category. `GetRecipeSubcategory` takes recipe and returns its subcategory form, which decides the sub-menu; `SetRecipeSubcategory` takes recipe and category.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRecipeCategory
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetRecipeCategory (saved 2026-11-21), https://geckwiki.com/index.php?title=GetRecipeSubcategory (saved 2026-11-21), https://geckwiki.com/index.php?title=SetRecipeSubcategory (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetRecipeCategory`, `GetRecipeCategory` returns the earlier category.

### C5

- claim: `GetFormRecipes` takes ingredientItem and recipeCategoryToFilterBy (optional) and returns an array of the recipes that use the item as an input. `GetFormRecipeOutputs` takes item and the same optional category and returns an array of the items those recipes produce. With the category only recipes of that category count.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFormRecipes
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetFormRecipeOutputs (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With a category given, `GetFormRecipes` returns a recipe of another category.

### C6

- claim: The page of `AddRecipeCondition` has no description, only a mark that it is still to be written. It gives the syntax: recipe (any form), func (integer), param (any form), comp (integer), value (float), and says the function is for scripts only, not for conditions. What func and comp number is not stated.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddRecipeCondition
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The saved page explains the func argument.

**Sound forms**

### C7

- claim: `GetSoundFlag` takes sound and flagID (0 to 13) and returns 1 or 0; `SetSoundFlag` takes the same and newValue (0 or 1). The ids are 0 random frequency shift, 1 play at random, 2 environment ignored, 3 random location, 4 loop, 5 menu sound, 6 two-dimensional, 7 360 degrees low-frequency effects, 8 dialogue sound, 9 envelope fast, 10 envelope slow, 11 two-dimensional radius, 12 mute when submerged, 13 start at random position.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetSoundFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetSoundFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetSoundFlag` with id 6 and value 1, `GetSoundFlag` with id 6 returns 0.

### C8

- claim: `GetSoundTraitNumeric` takes sound and traitID (0 to 12) and returns a float; `SetSoundTraitNumeric` takes the same and newValue (float). The traits are 0 minimum attenuation distance, 1 maximum attenuation distance, 2 frequency adjustment, 3 static attenuation, 4 ends at and 5 starts at, both in minutes, 6 to 10 the five points of the attenuation curve, 11 reverb attenuation control, 12 priority. A changed trait reaches only sounds that start playing after the call; sounds already playing keep the old value.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetSoundTraitNumeric
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetSoundTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A looping sound that is already playing changes its attenuation at the moment trait 3 is set.

### C9

- claim: `GetSoundSourceFile` takes sound and returns as a string the path of the file or folder the sound plays from; `SetSoundSourceFile` takes sound and filePath (string). When the sound belongs to a persistent reference that a script uses, the reference has to be disabled and enabled again before a change shows.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetSoundSourceFile
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetSoundSourceFile (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A path set with `SetSoundSourceFile` is not what `GetSoundSourceFile` returns.

### C10

- claim: `GetPickupSound` and `GetPutdownSound` take object and return the sound form played when the object is picked up or put down; `SetPickupSound` and `SetPutdownSound` take object and sound.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPickupSound
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetPickupSound (saved 2026-11-21), https://geckwiki.com/index.php?title=GetPutdownSound (saved 2026-11-21), https://geckwiki.com/index.php?title=SetPutdownSound (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetPickupSound`, `GetPickupSound` on the object returns the earlier sound.

**Playing sounds**

### C11

- claim: `IsSoundPlaying` takes sound and objectRef (optional) and returns 1 when the sound is being played by that reference, or by any object when no reference is given, else 0. `GetSoundPlayers` takes sound and returns an array of all references playing it now. `StopSound` takes sound and stops at once every instance of it that is playing. `PlaySound3DNode` is called on a reference and takes gameSound and nodeName (string); the sound plays from the world position of that node of the reference's loaded model. `IsSoundPlaying` and `StopSound` came from an older plugin for Fallout 3.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsSoundPlaying
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetSoundPlayers (saved 2026-11-21), https://geckwiki.com/index.php?title=StopSound (saved 2026-11-21), https://geckwiki.com/index.php?title=PlaySound3DNode (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Right after `StopSound` on a looping sound, `IsSoundPlaying` for it returns 1.

**Music and volume**

### C12

- claim: `IsMusicPlaying` takes musicType (optional), a music type form or a media location controller form, and returns 0 not playing, 1 paused, 2 playing: for that music when given, otherwise for whatever background music is current. `SetMusicState` takes musicState: 0 stop, 1 pause, 2 resume. Stop ends music started with `PlayMusic`; for other music it starts the current piece again from the beginning.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsMusicPlaying
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetMusicState (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetMusicState 1` while music plays, `IsMusicPlaying` returns 2.

### C13

- claim: `GetGameVolume` takes volumeType (0 to 5) and returns that volume's level, 0 to 100, as a float. `SetGameVolume` takes volumeType and volumeLevel (0 to 100, optional); without the level the volume goes back to the value in the game's INI file. The types are 0 master, 1 footsteps, 2 voice, 3 effects, 4 music, 5 radio. Both came from an older plugin for Fallout 3.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetGameVolume
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetGameVolume (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetGameVolume 4 50`, `GetGameVolume 4` returns a number other than 50.

## Compatibility notes

This project's remarks, not claims of the pages. Skill codes are the actor value codes of the original game. The pages do not say whether recipe edits are kept in the save.

## Open questions

- What are the func and comp numbers of `AddRecipeCondition`, and where is the condition stored?
- Does `SetGameVolume` write the level to the INI file or only change it for the session?
