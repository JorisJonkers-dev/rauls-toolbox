---
topic: jip-land-leveled-light-loadscreen-lock
system: script
status: draft
---

# JIP LN NVSE script functions: land textures, leveled lists, lights, loading screens and locks

## Scope

The functions of the JIP LN plugin that the register files first under the families Land Texture, Leveled List, Light, LoadScreen and Lock. 45 names.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetLandTextureTextureSet | https://geckwiki.com/index.php?title=GetLandTextureTextureSet | 2026-11-21 |
| GECK Wiki, SetLandTextureTextureSet | https://geckwiki.com/index.php?title=SetLandTextureTextureSet | 2026-11-21 |
| GECK Wiki, GetLandTextureTraitNumeric | https://geckwiki.com/index.php?title=GetLandTextureTraitNumeric | 2026-11-21 |
| GECK Wiki, SetLandTextureTraitNumeric | https://geckwiki.com/index.php?title=SetLandTextureTraitNumeric | 2026-11-21 |
| GECK Wiki, GetLandTextureNumGrasses | https://geckwiki.com/index.php?title=GetLandTextureNumGrasses | 2026-11-21 |
| GECK Wiki, GetLandTextureNthGrass | https://geckwiki.com/index.php?title=GetLandTextureNthGrass | 2026-11-21 |
| GECK Wiki, LandTextureAddGrass | https://geckwiki.com/index.php?title=LandTextureAddGrass | 2026-11-21 |
| GECK Wiki, LandTextureRemoveGrass | https://geckwiki.com/index.php?title=LandTextureRemoveGrass | 2026-11-21 |
| GECK Wiki, GetNumLevItems | https://geckwiki.com/index.php?title=GetNumLevItems | 2026-11-21 |
| GECK Wiki, GetNthLevItem | https://geckwiki.com/index.php?title=GetNthLevItem | 2026-11-21 |
| GECK Wiki, GetNthLevItemCount | https://geckwiki.com/index.php?title=GetNthLevItemCount | 2026-11-21 |
| GECK Wiki, GetNthLevItemLevel | https://geckwiki.com/index.php?title=GetNthLevItemLevel | 2026-11-21 |
| GECK Wiki, GetLevItemIndexByForm | https://geckwiki.com/index.php?title=GetLevItemIndexByForm | 2026-11-21 |
| GECK Wiki, GetLevItemIndexByLevel | https://geckwiki.com/index.php?title=GetLevItemIndexByLevel | 2026-11-21 |
| GECK Wiki, LeveledListHasFormDeep | https://geckwiki.com/index.php?title=LeveledListHasFormDeep | 2026-11-21 |
| GECK Wiki, GetChanceNone | https://geckwiki.com/index.php?title=GetChanceNone | 2026-11-21 |
| GECK Wiki, SetChanceNone | https://geckwiki.com/index.php?title=SetChanceNone | 2026-11-21 |
| GECK Wiki, GetChanceNoneGlobal | https://geckwiki.com/index.php?title=GetChanceNoneGlobal | 2026-11-21 |
| GECK Wiki, SetChanceNoneGlobal | https://geckwiki.com/index.php?title=SetChanceNoneGlobal | 2026-11-21 |
| GECK Wiki, GetLeveledListFlags | https://geckwiki.com/index.php?title=GetLeveledListFlags | 2026-11-21 |
| GECK Wiki, SetLeveledListFlags | https://geckwiki.com/index.php?title=SetLeveledListFlags | 2026-11-21 |
| GECK Wiki, LeveledListAddForm | https://geckwiki.com/index.php?title=LeveledListAddForm | 2026-11-21 |
| GECK Wiki, SetNthLevItem | https://geckwiki.com/index.php?title=SetNthLevItem | 2026-11-21 |
| GECK Wiki, SetNthLevItemCount | https://geckwiki.com/index.php?title=SetNthLevItemCount | 2026-11-21 |
| GECK Wiki, SetNthLevItemLevel | https://geckwiki.com/index.php?title=SetNthLevItemLevel | 2026-11-21 |
| GECK Wiki, LeveledListRemoveForm | https://geckwiki.com/index.php?title=LeveledListRemoveForm | 2026-11-21 |
| GECK Wiki, RemoveNthLevItem | https://geckwiki.com/index.php?title=RemoveNthLevItem | 2026-11-21 |
| GECK Wiki, LeveledListReplaceForm | https://geckwiki.com/index.php?title=LeveledListReplaceForm | 2026-11-21 |
| GECK Wiki, LeveledListClear | https://geckwiki.com/index.php?title=LeveledListClear | 2026-11-21 |
| GECK Wiki, DumpLevList | https://geckwiki.com/index.php?title=DumpLevList | 2026-11-21 |
| GECK Wiki, GetLightFlag | https://geckwiki.com/index.php?title=GetLightFlag | 2026-11-21 |
| GECK Wiki, SetLightFlag | https://geckwiki.com/index.php?title=SetLightFlag | 2026-11-21 |
| GECK Wiki, GetLightTraitNumeric | https://geckwiki.com/index.php?title=GetLightTraitNumeric | 2026-11-21 |
| GECK Wiki, SetLightTraitNumeric | https://geckwiki.com/index.php?title=SetLightTraitNumeric | 2026-11-21 |
| GECK Wiki, GetRadius | https://geckwiki.com/index.php?title=GetRadius | 2026-11-21 |
| GECK Wiki, SetRadius | https://geckwiki.com/index.php?title=SetRadius | 2026-11-21 |
| GECK Wiki, GetLoadScreenTexture | https://geckwiki.com/index.php?title=GetLoadScreenTexture | 2026-11-21 |
| GECK Wiki, SetLoadScreenTexture | https://geckwiki.com/index.php?title=SetLoadScreenTexture | 2026-11-21 |
| GECK Wiki, GetLoadScreenType | https://geckwiki.com/index.php?title=GetLoadScreenType | 2026-11-21 |
| GECK Wiki, SetLoadScreenType | https://geckwiki.com/index.php?title=SetLoadScreenType | 2026-11-21 |
| GECK Wiki, GetLoadScreenTypeTextRGB | https://geckwiki.com/index.php?title=GetLoadScreenTypeTextRGB | 2026-11-21 |
| GECK Wiki, SetLoadScreenTypeTextRGB | https://geckwiki.com/index.php?title=SetLoadScreenTypeTextRGB | 2026-11-21 |
| GECK Wiki, GetLockedOut | https://geckwiki.com/index.php?title=GetLockedOut | 2026-11-21 |
| GECK Wiki, SetLockedOut | https://geckwiki.com/index.php?title=SetLockedOut | 2026-11-21 |
| GECK Wiki, PlayerHasKey | https://geckwiki.com/index.php?title=PlayerHasKey | 2026-11-21 |

## Claims

**Land textures**

### C1

- claim: `GetLandTextureTextureSet` takes landTexture and returns its texture set; `SetLandTextureTextureSet` takes landTexture and newTextureSet. `GetLandTextureTraitNumeric` takes landTexture and traitID (0 to 3) and returns an integer; `SetLandTextureTraitNumeric` takes the same and newValue (integer). The traits are 0 material type, 1 friction, 2 restitution, 3 texture specular exponent.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLandTextureTextureSet
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetLandTextureTextureSet (saved 2026-11-21), https://geckwiki.com/index.php?title=GetLandTextureTraitNumeric (saved 2026-11-21), https://geckwiki.com/index.php?title=SetLandTextureTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After setting trait 1 to 20, reading trait 1 returns another number.

### C2

- claim: A land texture has a list of grass types that may grow on it. `GetLandTextureNumGrasses` takes landTexture and returns the length of the list; `GetLandTextureNthGrass` takes landTexture and grassIndex and returns the grass at that index, the example starting at 0. `LandTextureAddGrass` and `LandTextureRemoveGrass` take landTexture and grass and return 1 on success, else 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLandTextureNumGrasses
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetLandTextureNthGrass (saved 2026-11-21), https://geckwiki.com/index.php?title=LandTextureAddGrass (saved 2026-11-21), https://geckwiki.com/index.php?title=LandTextureRemoveGrass (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `LandTextureAddGrass` returns 1, `GetLandTextureNumGrasses` is unchanged.

**Leveled lists: reading**

### C3

- claim: The leveled list functions work on lists of items, creatures and characters alike, and most have a short second name. `GetNumLevItems`, also `LListGetCount`, takes levelledList and returns the number of entries. `GetNthLevItem` (`LListGetNthForm`), `GetNthLevItemCount` (`LListGetNthCount`) and `GetNthLevItemLevel` (`LListGetNthLevel`) take levelledList and index and return the entry's form, its count and its level.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumLevItems
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetNthLevItem (saved 2026-11-21), https://geckwiki.com/index.php?title=GetNthLevItemCount (saved 2026-11-21), https://geckwiki.com/index.php?title=GetNthLevItemLevel (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetNthLevItemLevel` returns the count of the entry instead of its level.

### C4

- claim: `GetLevItemIndexByForm`, also `LListGetFormIndex`, takes levelledList and formToFind and returns the index of the first entry that holds the form, or -1 when none does. `GetLevItemIndexByLevel`, also `LListGetLevelIndex`, takes levelledList and level and returns the index of the first entry for that level; its page does not say what it returns when no entry has the level. `LeveledListHasFormDeep`, also `LListHasFormDeep`, takes leveledList and baseForm and returns 1 when the form is in the list or in any list nested inside it at any depth, else 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLevItemIndexByForm
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetLevItemIndexByLevel (saved 2026-11-21), https://geckwiki.com/index.php?title=LeveledListHasFormDeep (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `LeveledListHasFormDeep` returns 0 for a form that sits only in a list nested two levels down.

### C5

- claim: `GetChanceNone` takes levelledList and returns as an integer the chance that the list gives nothing; `SetChanceNone` takes levelledList and chanceNone. `GetChanceNoneGlobal` takes levelledList and returns the global variable that governs that chance; most lists have none, so the result may be no form. `SetChanceNoneGlobal` takes levelledList and global (optional); without the global it removes the one in use.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetChanceNone
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetChanceNone (saved 2026-11-21), https://geckwiki.com/index.php?title=GetChanceNoneGlobal (saved 2026-11-21), https://geckwiki.com/index.php?title=SetChanceNoneGlobal (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetChanceNoneGlobal` with only the list, `GetChanceNoneGlobal` still returns a valid form.

### C6

- claim: `GetLeveledListFlags`, also `LListGetFlags`, takes levelledList and returns its flags as a mask; `SetLeveledListFlags`, also `LListSetFlags`, takes levelledList and flags. The bits are 1 calculate from all levels up to the player's level, 2 calculate for each item in the count, 4 use all.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLeveledListFlags
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetLeveledListFlags (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetLeveledListFlags` with 5, `GetLeveledListFlags` returns another number.

**Leveled lists: changing**

### C7

- claim: `LeveledListAddForm`, also `LListAddForm`, takes levelledList, formToAdd, level, count and health and adds an entry. Health is a fraction from 0.0 to 1.0; when the form added is itself a leveled list the page advises 0.0, as the game's own data has it, and warns that another value can lower how often the nested list yields. `SetNthLevItem` (`LListSetNthForm`) takes levelledList, nthItem and newForm; `SetNthLevItemCount` (`LListSetNthCount`) takes levelledList, index and count; `SetNthLevItemLevel` (`LListSetNthLevel`) takes levelledList, index and level. None of the four has a return value in its syntax line.
- tag: documented
- source: https://geckwiki.com/index.php?title=LeveledListAddForm
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetNthLevItem (saved 2026-11-21), https://geckwiki.com/index.php?title=SetNthLevItemCount (saved 2026-11-21), https://geckwiki.com/index.php?title=SetNthLevItemLevel (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `LeveledListAddForm`, `GetNumLevItems` on the list is the same as before.

### C8

- claim: `LeveledListRemoveForm`, also `LListRemoveForm`, takes levelledList and formToRemove, removes every entry with that form and returns how many it removed. `RemoveNthLevItem`, also `LListRemoveNthForm`, takes levelledList and index and removes that one entry. `LeveledListReplaceForm`, also `LListReplaceForm`, takes levelledList, old and new and replaces the form in every entry that holds the old one. `LeveledListClear`, also `LListClear`, takes levelledList and removes all entries.
- tag: documented
- source: https://geckwiki.com/index.php?title=LeveledListRemoveForm
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=RemoveNthLevItem (saved 2026-11-21), https://geckwiki.com/index.php?title=LeveledListReplaceForm (saved 2026-11-21), https://geckwiki.com/index.php?title=LeveledListClear (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `LeveledListRemoveForm` on a list with two entries of the form returns 1.

### C9

- claim: `DumpLevList`, also `LListDump`, takes levelledList and prints all entries of the list to the console.
- tag: documented
- source: https://geckwiki.com/index.php?title=DumpLevList
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Calling it on a list with entries prints nothing to the console.

**Lights**

### C10

- claim: `GetLightFlag` takes light and flagID (0 to 31) and returns 1 or 0; `SetLightFlag` takes the same and newValue (0 or 1). Both came from an older plugin for Fallout 3. The ids listed are 0 dynamic, 1 can be carried, 2 negative, 3 flicker, 5 off by default, 6 flicker slow, 7 pulse, 8 pulse slow, 11 colour shift, 12 colour shift slow; the other ids of the range are not listed.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLightFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetLightFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetLightFlag` with id 6 and value 1, `GetLightFlag` with id 6 returns 0.

### C11

- claim: `GetLightTraitNumeric` takes light and traitID (0 to 6) and returns a float; `SetLightTraitNumeric` takes the same and newValue (float). The traits are 0 radius, 1 red, 2 green, 3 blue, 4 falloff exponent, 5 field of view, 6 fade.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLightTraitNumeric
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetLightTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After setting trait 0 to 500, reading trait 0 returns another number.

### C12

- claim: `GetRadius` is called on a reference of any type or takes light, a light base form, and returns the radius as a float; it also works on radiation marker references. `SetRadius` takes radius (float) and light in the same either-or way. On a reference it changes the radius stored with that reference and creates that stored value when the reference has none; whether it is kept in the save depends on the type of the reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRadius
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetRadius (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetRadius` on a reference right after `SetRadius 300` on it returns another number.

**Loading screens**

### C13

- claim: `GetLoadScreenTexture` takes screen, a loading screen form, and returns its texture path as a string; `SetLoadScreenTexture` takes screen and path (string). `GetLoadScreenType` takes loadScreen and returns its loading screen type form; `SetLoadScreenType` takes loadscreen and loadScreenType. The setters have no return value in their syntax lines.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLoadScreenTexture
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetLoadScreenTexture (saved 2026-11-21), https://geckwiki.com/index.php?title=GetLoadScreenType (saved 2026-11-21), https://geckwiki.com/index.php?title=SetLoadScreenType (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A path set with `SetLoadScreenTexture` is not what `GetLoadScreenTexture` returns.

### C14

- claim: `GetLoadScreenTypeTextRGB` takes loadScreenType and returns an array with the string keys r, g and b holding the colour of the type's text; the page's example shows values on a 0 to 255 scale. `SetLoadScreenTypeTextRGB` takes loadScreenType, red, green and blue, all floats.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLoadScreenTypeTextRGB
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetLoadScreenTypeTextRGB (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The array returned has numeric keys 0, 1 and 2.

**Locks**

### C15

- claim: `GetLockedOut` is called on a lockable reference or takes lockableObject, and returns an integer: 0 not broken, 1 broken by a failed picking or hacking attempt, 2 broken a second time through the Infiltrator or Computer Whiz perk, 3 for a door marked inaccessible. `SetLockedOut` takes lockedOutState and lockableObject in the same either-or way; its page lists the states 0 to 2 and says doors, containers and terminals can be locked out.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLockedOut
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetLockedOut (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetLockedOut` on a terminal the player was just locked out of by failing returns 0.

### C16

- claim: `PlayerHasKey` is called on a lockable form and returns whether the player has the key of that locked door or container, or the password note of that terminal. It can also be used as a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=PlayerHasKey
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns false for a door whose key is in the player's inventory.

## Compatibility notes

This project's remarks, not claims of the pages. Most leveled list functions carry the category of an older plugin as well; the short names have to compile to the same functions as the long ones.

## Open questions

- What does `GetLevItemIndexByLevel` return when no entry has the level?
- Does `SetLockedOut` accept state 3?
- Are leveled list edits kept in the save? The pages do not say.
