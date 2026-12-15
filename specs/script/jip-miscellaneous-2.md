---
topic: jip-miscellaneous-2
system: script
status: draft
---

# JIP LN NVSE script functions: miscellaneous, part 2: forms, idle animations, textures, worldspace flags, condition penalties and key events

## Scope

The second half of the plugin's miscellaneous category: reading and setting descriptions, respawn flags and the playable mark of forms, lists of forms by type, idle animation paths and loop counts, moon textures and texture slots, worldspace flags, small checks (read notes, shown quest items, effect shaders, internal markers, actor value names), the penalties for worn armour and weapons, and the handlers for keys and controls. Part 1 holds the game state, the player, the reticle and gravity.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetFormDescription | https://geckwiki.com/index.php?title=GetFormDescription | 2026-11-21 |
| GECK Wiki, SetFormDescription | https://geckwiki.com/index.php?title=SetFormDescription | 2026-11-21 |
| GECK Wiki, GetNoteRead | https://geckwiki.com/index.php?title=GetNoteRead | 2026-11-21 |
| GECK Wiki, GetShowQuestItems | https://geckwiki.com/index.php?title=GetShowQuestItems | 2026-11-21 |
| GECK Wiki, GetContainerRespawns | https://geckwiki.com/index.php?title=GetContainerRespawns | 2026-11-21 |
| GECK Wiki, SetContainerRespawns | https://geckwiki.com/index.php?title=SetContainerRespawns | 2026-11-21 |
| GECK Wiki, LNIsPlayable | https://geckwiki.com/index.php?title=LNIsPlayable | 2026-11-21 |
| GECK Wiki, LNSetIsPlayable | https://geckwiki.com/index.php?title=LNSetIsPlayable | 2026-11-21 |
| GECK Wiki, HasEffectShader | https://geckwiki.com/index.php?title=HasEffectShader | 2026-11-21 |
| GECK Wiki, SetInternalMarker | https://geckwiki.com/index.php?title=SetInternalMarker | 2026-11-21 |
| GECK Wiki, StringToActorValue | https://geckwiki.com/index.php?title=StringToActorValue | 2026-11-21 |
| GECK Wiki, GetLoadedType | https://geckwiki.com/index.php?title=GetLoadedType | 2026-11-21 |
| GECK Wiki, GetLoadedTypeArray | https://geckwiki.com/index.php?title=GetLoadedTypeArray | 2026-11-21 |
| GECK Wiki, GetFormCountType | https://geckwiki.com/index.php?title=GetFormCountType | 2026-11-21 |
| GECK Wiki, SortFormsByType | https://geckwiki.com/index.php?title=SortFormsByType | 2026-11-21 |
| GECK Wiki, GetAnimObjectIdle | https://geckwiki.com/index.php?title=GetAnimObjectIdle | 2026-11-21 |
| GECK Wiki, SetAnimObjectIdle | https://geckwiki.com/index.php?title=SetAnimObjectIdle | 2026-11-21 |
| GECK Wiki, GetIdleAnimPath | https://geckwiki.com/index.php?title=GetIdleAnimPath | 2026-11-21 |
| GECK Wiki, SetIdleAnimPath | https://geckwiki.com/index.php?title=SetIdleAnimPath | 2026-11-21 |
| GECK Wiki, GetIdleLoopTimes | https://geckwiki.com/index.php?title=GetIdleLoopTimes | 2026-11-21 |
| GECK Wiki, SetIdleLoopTimes | https://geckwiki.com/index.php?title=SetIdleLoopTimes | 2026-11-21 |
| GECK Wiki, GetMoonTexture | https://geckwiki.com/index.php?title=GetMoonTexture | 2026-11-21 |
| GECK Wiki, SetMoonTexture | https://geckwiki.com/index.php?title=SetMoonTexture | 2026-11-21 |
| GECK Wiki, SwapTextureEx | https://geckwiki.com/index.php?title=SwapTextureEx | 2026-11-21 |
| GECK Wiki, GetWorldspaceFlag | https://geckwiki.com/index.php?title=GetWorldspaceFlag | 2026-11-21 |
| GECK Wiki, SetWorldspaceFlag | https://geckwiki.com/index.php?title=SetWorldspaceFlag | 2026-11-21 |
| GECK Wiki, SetArmorConditionPenalty | https://geckwiki.com/index.php?title=SetArmorConditionPenalty | 2026-11-21 |
| GECK Wiki, SetConditionDamagePenalty | https://geckwiki.com/index.php?title=SetConditionDamagePenalty | 2026-11-21 |
| GECK Wiki, SetDamageToArmorMaxPercent | https://geckwiki.com/index.php?title=SetDamageToArmorMaxPercent | 2026-11-21 |
| GECK Wiki, SetOnKeyDownEventHandler | https://geckwiki.com/index.php?title=SetOnKeyDownEventHandler | 2026-11-21 |
| GECK Wiki, SetOnKeyUpEventHandler | https://geckwiki.com/index.php?title=SetOnKeyUpEventHandler | 2026-11-21 |
| GECK Wiki, SetOnControlDownEventHandler | https://geckwiki.com/index.php?title=SetOnControlDownEventHandler | 2026-11-21 |
| GECK Wiki, SetOnControlUpEventHandler | https://geckwiki.com/index.php?title=SetOnControlUpEventHandler | 2026-11-21 |

## Claims

**Forms**

### C1

- claim: `GetFormDescription` takes baseForm and returns the description string of that form. The page names note, perk, message, terminal, weapon mod, challenge and loading screen forms as examples of forms that have one. `SetFormDescription` takes baseForm, a formatted string and up to 20 format values, replaces the description and returns 1 on success. The string goes through the extender's string formatting.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFormDescription
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetFormDescription (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A description set with a format value shows the placeholder instead of the value.

### C2

- claim: `GetNoteRead` takes note and returns 1 when the note has been read in the Pip-Boy; it works in conditions. A JohnnyGuitar release, 5.24, fixes a crash in it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNoteRead
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns 1 for a note never opened.

### C3

- claim: `GetShowQuestItems` takes nothing and returns whether quest items are shown in inventories, as set by the plain command for that. It came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetShowQuestItems
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It disagrees with the state set by the plain command.

### C4

- claim: `GetContainerRespawns` is called on a reference, takes baseForm, and returns 1 when the container has the respawn flag. `SetContainerRespawns` takes respawns (0 or 1) and baseForm and sets the flag for every instance of that base form in the world; it returns the flag.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetContainerRespawns
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetContainerRespawns (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After setting the flag on one container's base form, another placed container of the same form still has the old flag.

### C5

- claim: `LNIsPlayable` is called on a reference or takes playableForm, and returns whether the form is playable. It extends the plain check to races, eyes, hair and perks. `LNSetIsPlayable` takes playable (0 or 1) and a base form and sets the mark, also for weapons, ammo, races, eyes, hair and perks. A reference given as caller supplies its base form. The kinds that can be playable are hair, eyes, race, armour, weapon, ammo and perk. Both came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=LNIsPlayable
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=LNSetIsPlayable (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The setter on a perk has no effect on the getter.

### C6

- claim: The two pages on the playable mark give its effect, which differs by kind of form and by place. In an inventory other than the player's, no unmarked item is listed, whatever its kind. In the player's Pip-Boy, unmarked armour and clothing are not listed, which leaves scripts and console commands as the only means to equip them on the player; unmarked weapons and ammunition are listed and the player equips and unequips them freely. In the world, a dropped piece of unmarked armour is shown like any other; an unmarked weapon or ammunition item cannot be picked up, and of the two only the ammunition shows an activation prompt.
- tag: documented
- source: https://geckwiki.com/index.php?title=LNIsPlayable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An unplayable armour is shown in the player's Pip-Boy.

### C7

- claim: `HasEffectShader` is called on a reference and takes effectShader. It returns the number of copies of that shader currently running on the reference, or 0. A shader that was told to stop still counts until its closing sequence has run, so a call made at once after `StopMagicShaderVisuals` can give a number above 0. The page adds that the extender itself has had a function of this name since version 5.0.2, which returns just 1 or 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=HasEffectShader
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Right after stopping the shader the function returns 0 although its ending sequence still plays.

### C8

- claim: `SetInternalMarker` takes object (a form) and toggle (1 or 0), optional, and marks the object as an internal marker, so its model is not drawn. It returns whether the object is an internal marker; without toggle it only reports.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetInternalMarker
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A marked object is still drawn.

### C9

- claim: `StringToActorValue` takes avString and returns the actor value code of that name, or -1 when no actor value has the name.
- tag: documented
- source: https://geckwiki.com/index.php?title=StringToActorValue
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An unknown name returns 0.

**Lists of forms by type**

### C10

- claim: `GetLoadedType`, short form `GLT`, takes outlist (a form list), typeID, index and noClear, the last two optional. It first empties the list, then adds every form of that type found in the loaded plugins. When index names a load-order place, only the plugin at that place contributes; the default, -1, stands for all. When noClear is 1 the list keeps its current contents. For the cell type only interior cells come back. It came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLoadedType
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With noClear 1 the earlier content of the list is gone.

### C11

- claim: `GetLoadedTypeArray`, short form `GLTA`, takes typeID and index and behaves like `GetLoadedType`, except that it hands back an array of the forms instead of filling a form list. Only interior cells are returned for the cell type here too.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLoadedTypeArray
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The returned array contains an exterior cell for the cell type.

### C12

- claim: `GetFormCountType` takes an array of forms and a type and returns how many forms of that type it holds. `SortFormsByType` takes an array of forms and an array of type codes and returns the forms sorted by the type order given. Since the plugin's version 40, which merged the older Lutana plugin's version 19, a script compiled with the compiler override passes each array through its id, held in an integer variable; the older syntax of the standalone plugin passed the array itself.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFormCountType
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SortFormsByType (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A script with the compiler override that passes the array variable itself works on a version after 40.

**Idle animations, textures and worldspaces**

### C13

- claim: `GetAnimObjectIdle`, short form `GetANIOIdle`, takes animObject and returns its idle animation; `SetAnimObjectIdle`, short form `SetANIOIdle`, takes animObject and idleAnim and sets it. Both came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAnimObjectIdle
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetAnimObjectIdle (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the setter the getter returns the old idle.

### C14

- claim: `GetIdleAnimPath` takes idleAnim and returns the path of its animation file as a string; `SetIdleAnimPath` takes idleAnim and filePath. Both came from the older Lutana plugin. `GetIdleLoopTimes` takes idleAnim and getMax and returns the maximum loop count when getMax is non-zero and the minimum otherwise; `SetIdleLoopTimes` takes idleAnim, minTimes and maxTimes.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetIdleAnimPath
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetIdleAnimPath (saved 2026-11-21), https://geckwiki.com/index.php?title=GetIdleLoopTimes (saved 2026-11-21), https://geckwiki.com/index.php?title=SetIdleLoopTimes (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With getMax 1 the function returns the minimum loop count.

### C15

- claim: `GetMoonTexture` takes moonType and returns a string: the file path, counted from the data folder, of the texture used for one moon phase. The number picks the phase: 0 full, 1 three-quarters waning, 2 half waning, 3 one-quarter waning, 4 no moon, 5 one-quarter waxing, 6 half waxing, 7 three-quarters waxing. `SetMoonTexture` takes moonType and newPath.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMoonTexture
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetMoonTexture (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Type 4 returns a texture of a lit moon.

### C16

- claim: `SwapTextureEx` takes objectRef, nifBlockName, texturePath and texSlotIndex, a number from 0 to 5. It does what the plain texture-swap command does to the named block of the object, with one addition: the slot index lets it replace the texture on any of the block's six layers, where the plain command reaches only the main colour map.
- tag: documented
- source: https://geckwiki.com/index.php?title=SwapTextureEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Slot 1 changes the main colour texture.

### C17

- claim: `GetWorldspaceFlag` takes worldspace and flagID, an integer from 0 to 7, and returns 1 when that flag is set. `SetWorldspaceFlag` takes worldspace, flagID and newValue (0 or 1). The page lists the ids: 0 small world, 1 cannot fast travel, 4 no water in the far view, 5 no noise in the far view, 6 no fall damage for NPCs, 7 needs a water adjustment. The ids 2 and 3 are not listed.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWorldspaceFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWorldspaceFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Flag 1 set on a worldspace leaves fast travel to it allowed.

**Condition penalties**

### C18

- claim: `SetArmorConditionPenalty` takes multiplier (float), optional, and replaces the built-in multiplier, 1.0 by default, for how worn armour loses its threshold and resistance. Condition at or above one half costs nothing. Below it the factor on the armour's values is 1 minus the multiplier times the gap between one half and the condition fraction; the page's expression also clamps something that its text leaves unclear. It returns the multiplier, and without the argument only reports it.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetArmorConditionPenalty
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An armour at 60 percent condition loses resistance with the multiplier raised.

### C19

- claim: `SetConditionDamagePenalty` takes multiplier (float) and replaces the built-in multiplier, 0.67 by default, for how a worn weapon loses damage. At or above 75 percent condition there is no penalty; below it the factor is 1 minus the multiplier times the gap between 0.75 and the condition fraction.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetConditionDamagePenalty
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon at 80 percent condition does less damage after the multiplier is raised.

### C20

- claim: `SetDamageToArmorMaxPercent` takes maxPercent (float from 0 to 1), optional, and sets the most condition damage one hit can do to a worn armour piece as a fraction of its base health; version 57.10. It is stored in the save. With no argument it returns the current value. The page says it works together with one game setting for the percentage of damage that goes to armour.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetDamageToArmorMaxPercent
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A single hit takes more condition than the maximum from an armour piece.

**Key and control handlers**

### C21

- claim: `SetOnKeyDownEventHandler` and `SetOnKeyUpEventHandler` take handlerScript, setORremove (1 sets, 0 removes) and keyID. The user-defined function is called with the key id as its one argument when that key is pressed, respectively released. The down event still runs when the key has been disabled with `DisableKey`.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnKeyDownEventHandler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetOnKeyUpEventHandler (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler is not called for a disabled key.

### C22

- claim: `SetOnControlDownEventHandler` and `SetOnControlUpEventHandler` take handlerScript, setORremove and controlID, and call the function with the control id as its one argument when that control is pressed, respectively released.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnControlDownEventHandler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetOnControlUpEventHandler (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler is called with the key code instead of the control number.

**Compatibility notes**

### C23

- claim: The index parameter of `GetLoadedType` and `GetLoadedTypeArray` names one plugin by its mod index, and -1, the default, stands for all plugins. The pages give no upper bound for it. Design note of this project, not a statement of the pages: plugin places can be wider here (ADR 0049), so the parameter takes the wide place and -1 keeps its meaning.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLoadedType
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A page states an upper bound for the index, or gives -1 another meaning.

### C24

- claim: The key handlers take key identifiers as plain numbers; the page's example uses 14 for the Backspace key. The page does not say which numbering scheme these are. Design note of this project, not a statement of the page: the input spec of the extender records the key numbering of the extender's own functions, and a rebuild keeps the numbers a script writes and maps its own key codes onto them.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnKeyDownEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A handler receives a code different from the number the keyboard spec lists.

## Open questions

- Whether the optional index of the loaded-type functions counts the load-order place in the same way as `GetModIndex`, and what a place without that kind of form returns.
- The ids of the form types the loaded-type functions take; the pages point at a list elsewhere.
- Whether a handler set by one of the four event setters is stored in the save.
- What `SetInternalMarker` does for objects already placed in a loaded cell.
- The opcodes of these functions. The reference pages state none.
