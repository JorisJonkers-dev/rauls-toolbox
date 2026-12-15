---
topic: showoff-misc
system: script
status: draft
---

# ShowOff xNVSE script functions: items and ammunition, lists, easing and matrices, ownership, factions, the level-up menu, weapons flags and disabling

## Scope

The remaining families of the ShowOff plugin in register order, as far as the saved pages go: item values and ammunition names, removing items, removing forms from lists, easing curves, matrix and quaternion helpers, resetting interiors, temporary ownership and faction attitudes, the perk and skill menus and the points they hand out, fast travel checks, quest messages, consume sounds, the pause menu, the type and flags of weapons, and disabling and enabling references.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetCalculatedItemValue | https://geckwiki.com/index.php?title=GetCalculatedItemValue | 2026-11-21 |
| GECK Wiki, GetItemCanHaveHealth | https://geckwiki.com/index.php?title=GetItemCanHaveHealth | 2026-11-21 |
| GECK Wiki, GetAmmoName | https://geckwiki.com/index.php?title=GetAmmoName | 2026-11-21 |
| GECK Wiki, SetAmmoName | https://geckwiki.com/index.php?title=SetAmmoName | 2026-11-21 |
| GECK Wiki, RemoveAllItemsShowOff | https://geckwiki.com/index.php?title=RemoveAllItemsShowOff | 2026-11-21 |
| GECK Wiki, RemoveFormFromFormList | https://geckwiki.com/index.php?title=RemoveFormFromFormList | 2026-11-21 |
| GECK Wiki, RemoveFormFromLeveledList | https://geckwiki.com/index.php?title=RemoveFormFromLeveledList | 2026-11-21 |
| GECK Wiki, ApplyEasing | https://geckwiki.com/index.php?title=ApplyEasing | 2026-11-21 |
| GECK Wiki, Matrix IsMatrix | https://geckwiki.com/index.php?title=Matrix_IsMatrix | 2026-11-21 |
| GECK Wiki, Matrix Transpose | https://geckwiki.com/index.php?title=Matrix_Transpose | 2026-11-21 |
| GECK Wiki, Matrix Dump | https://geckwiki.com/index.php?title=Matrix_Dump | 2026-11-21 |
| GECK Wiki, Matrix ApplyOperationWithMatrix | https://geckwiki.com/index.php?title=Matrix_ApplyOperationWithMatrix | 2026-11-21 |
| GECK Wiki, Matrix ApplyOperationWithScalar | https://geckwiki.com/index.php?title=Matrix_ApplyOperationWithScalar | 2026-11-21 |
| GECK Wiki, Matrix3x3 GetQuaternion | https://geckwiki.com/index.php?title=Matrix3x3_GetQuaternion | 2026-11-21 |
| GECK Wiki, Quaternion GetMatrix | https://geckwiki.com/index.php?title=Quaternion_GetMatrix | 2026-11-21 |
| GECK Wiki, ResetInteriorAlt | https://geckwiki.com/index.php?title=ResetInteriorAlt | 2026-11-21 |
| GECK Wiki, SetOwnershipTemp | https://geckwiki.com/index.php?title=SetOwnershipTemp | 2026-11-21 |
| GECK Wiki, SetAllyTemp | https://geckwiki.com/index.php?title=SetAllyTemp | 2026-11-21 |
| GECK Wiki, SetEnemyTemp | https://geckwiki.com/index.php?title=SetEnemyTemp | 2026-11-21 |
| GECK Wiki, ShowPerkMenu | https://geckwiki.com/index.php?title=ShowPerkMenu | 2026-11-21 |
| GECK Wiki, ShowSkillMenu | https://geckwiki.com/index.php?title=ShowSkillMenu | 2026-11-21 |
| GECK Wiki, GetCalculatedPerkPoints | https://geckwiki.com/index.php?title=GetCalculatedPerkPoints | 2026-11-21 |
| GECK Wiki, GetCalculatedSkillPoints | https://geckwiki.com/index.php?title=GetCalculatedSkillPoints | 2026-11-21 |
| GECK Wiki, GetLevelUpMenuPoints | https://geckwiki.com/index.php?title=GetLevelUpMenuPoints | 2026-11-21 |
| GECK Wiki, GetLevelUpMenuCurrentPage | https://geckwiki.com/index.php?title=GetLevelUpMenuCurrentPage | 2026-11-21 |
| GECK Wiki, SetLevelUpMenuCurrentPage | https://geckwiki.com/index.php?title=SetLevelUpMenuCurrentPage | 2026-11-21 |
| GECK Wiki, SetLevelUpMenuCanExitEarly | https://geckwiki.com/index.php?title=SetLevelUpMenuCanExitEarly | 2026-11-21 |
| GECK Wiki, GetPCCanFastTravel | https://geckwiki.com/index.php?title=GetPCCanFastTravel | 2026-11-21 |
| GECK Wiki, GetPCHasScriptedFastTravelOverride | https://geckwiki.com/index.php?title=GetPCHasScriptedFastTravelOverride | 2026-11-21 |
| GECK Wiki, ToggleQuestMessages | https://geckwiki.com/index.php?title=ToggleQuestMessages | 2026-11-21 |
| GECK Wiki, ClearCinematicTextQueue | https://geckwiki.com/index.php?title=ClearCinematicTextQueue | 2026-11-21 |
| GECK Wiki, GetIngestibleConsumeSound | https://geckwiki.com/index.php?title=GetIngestibleConsumeSound | 2026-11-21 |
| GECK Wiki, SetIngestibleConsumeSound | https://geckwiki.com/index.php?title=SetIngestibleConsumeSound | 2026-11-21 |
| GECK Wiki, ShowPauseMenu | https://geckwiki.com/index.php?title=ShowPauseMenu | 2026-11-21 |
| GECK Wiki, GetEquippedWeaponType | https://geckwiki.com/index.php?title=GetEquippedWeaponType | 2026-11-21 |
| GECK Wiki, WeaponHasFlag | https://geckwiki.com/index.php?title=WeaponHasFlag | 2026-11-21 |
| GECK Wiki, SetWeaponFlag | https://geckwiki.com/index.php?title=SetWeaponFlag | 2026-11-21 |
| GECK Wiki, DisableAlt | https://geckwiki.com/index.php?title=DisableAlt | 2026-11-21 |
| GECK Wiki, EnableAlt | https://geckwiki.com/index.php?title=EnableAlt | 2026-11-21 |

## Claims

**Items and ammunition**

### C1

- claim: `GetCalculatedItemValue` (version 1.45) is called on an item reference and takes accountForBarterChanges (boolean, optional, false by default). It returns the item's worth as changed by its condition and its weapon mods, or -1 on error. When the flag is true and the caller is an inventory reference, the barter menu's buy and sell multipliers are applied as well, so the figure should match the one the player sees. It works in conditions, with a caution from the page: a condition can run too early, ahead of the perk entry point that calculates the buy price, and the result is then not dependable.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCalculatedItemValue
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the flag true on an inventory reference in the barter menu the result differs from the price shown.

### C2

- claim: `GetItemCanHaveHealth` (version 1.35) takes baseItem, optional, and returns 1 when the base form can carry health data, which in practice means weapons and armour. Without the argument it uses the calling reference's base form. It works in conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetItemCanHaveHealth
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns 1 for a misc item.

### C3

- claim: `GetAmmoName` takes nameTypeToGet (0 full name, 1 short name, 2 abbreviation) and a base form, and returns that name of the ammunition. `SetAmmoName` takes newName, nameTypeToChange and the form and sets it. Both were added in version 1.60. A reference may stand for its base form, which is then the one changed.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAmmoName
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetAmmoName (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Setting the name through a reference changes only that placed reference and not the ammo form.

### C4

- claim: `RemoveAllItemsShowOff` (version 1.15) is called on a container or actor and takes flags, typeCode, targetContainer and exceptionFormlist. It removes every item, with custom exceptions, and returns 0 on an error such as a missing source container and 1 otherwise. With typeCode left out or -1 there is no type restriction, with 0 it does nothing, otherwise only that form type. With a target container the items are moved there and equipment keeps its health; otherwise they are destroyed. Forms on the exception list are not removed. Flags, off by default: 1 keep the ownership, 2 suppress the item added message, 4 allow removing quest items from the player, 8 allow removing unplayable armour from the source. The first two apply only when there is a target. With flag 1 clear the moved items lose their owner. With flag 1 set they keep it, and the page notes that taking items owned by someone else into the player's inventory this way may count as stealing. The page warns that the exception list is ignored in some cases and some flags do not work, and advises against the function for now. The item type codes it lists are 24 armour, 25 book, 31 misc, 40 weapon, 41 ammo, 46 key, 47 ingestible, 49 note, 103 weapon mod, 108 casino chip, 115 caravan card and 116 faction currency.
- tag: documented
- source: https://geckwiki.com/index.php?title=RemoveAllItemsShowOff
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: With a target container and flag 1 clear, a moved item still has its former owner; or type code 0 removes items.

**Lists**

### C5

- claim: `RemoveFormFromFormList` (version 1.35) takes formList and a form or reference and removes the form, returning the index where it was or -1 when absent. The change is stored in the save, but the page marks the function experimental and lists a fault: unlike the add function, the change lasts for the session whatever save is loaded, even one from before the removal.
- tag: documented
- source: https://geckwiki.com/index.php?title=RemoveFormFromFormList
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Loading an older save restores the removed form.

### C6

- claim: `RemoveFormFromLeveledList` (version 1.35) takes levelledList and formToRemove and removes every entry of that form, returning how many were removed. Unlike the plain removal function the change is stored in the save. The page marks it experimental.
- tag: documented
- source: https://geckwiki.com/index.php?title=RemoveFormFromLeveledList
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The return value is the index of the last entry removed.

**Easing and matrices**

### C7

- claim: `ApplyEasing`, short form `Ease` (version 1.40), takes input (float from 0 to 1), easingFuncName and easingMode (0 ease in, 1 ease out, 2 ease in and out) and returns the eased value, or -1 when the call fails, for instance for an unknown name. The name is case-insensitive and need only match the start of the name. The page lists sine, cubic, quintic, circular, elastic, quadratic, quartic, exponential, back and bounce by their short starts: `Sin`, `Cub`, `Quint`, `Circ`, `Elastic`, `Quad`, `Quart`, `Expo`, `Back`, `Bounce`. The curves are those of a public set of easing formulas that the page links.
- tag: documented
- source: https://geckwiki.com/index.php?title=ApplyEasing
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An unknown name returns 0 and not -1.

### C8

- claim: `Matrix_IsMatrix`, short form `Mat_IsMat` (version 1.40), takes an array and returns 1 if it can serve as a matrix and 0 otherwise. Two shapes qualify: a two-dimensional one, where every element is a sub-array of numbers and all sub-arrays have the same length, and a one-dimensional one, where every element is a number. An empty array, or one that does not fit these shapes, is no matrix.
- tag: documented
- source: https://geckwiki.com/index.php?title=Matrix_IsMatrix
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A ragged two-dimensional array is accepted.

### C9

- claim: `Matrix_Transpose`, short form `Mat_T`, takes a matrix array and returns its transpose as a new array. `Matrix_Dump`, short form `Mat_Dump`, takes a matrix array and writes it to the console laid out as a matrix, one row per line.
- tag: documented
- source: https://geckwiki.com/index.php?title=Matrix_Transpose
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Matrix_Dump (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The transpose of a 2 by 3 matrix is 2 by 3.

### C10

- claim: `Matrix_ApplyOperationWithMatrix`, short form `Mat_ApplyOpWithMat`, takes matrixA, an operator string and matrixB and returns the result. The operators: `+` and `-` element-wise, `*` matrix multiplication, `/` element-wise division, `%` element-wise multiplication (the page's name for it is the Schur product). `Matrix_ApplyOperationWithScalar`, short form `Mat_ApplyOpWithScal`, takes a matrix, an operator and a scalar float and applies the operator to each element; the operators are `+`, `-`, `*` and `/`.
- tag: documented
- source: https://geckwiki.com/index.php?title=Matrix_ApplyOperationWithMatrix
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Matrix_ApplyOperationWithScalar (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `*` multiplies element by element.

### C11

- claim: `Matrix3x3_GetQuaternion`, short form `Mat_GetQuat`, takes a 3 by 3 rotation matrix and returns the quaternion as an array laid out w, x, y, z. `Quaternion_GetMatrix`, short form `Quat_GetMat`, takes a quaternion of that layout and returns the 3 by 3 rotation matrix. Both were added in version 1.40, like the other matrix functions.
- tag: documented
- source: https://geckwiki.com/index.php?title=Matrix3x3_GetQuaternion
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Quaternion_GetMatrix (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The quaternion comes back in the order x, y, z, w.

**Cells, ownership, factions**

### C12

- claim: `ResetInteriorAlt`, also `IWantThisRoomCleanRightNow` (version 1.45), takes cellID and flags the cell as expired. The cleaning itself is not done at once; it happens when the cell next loads. In contrast to the plain reset command, dead actors flagged to respawn are brought back as well. Setting `bResetInteriorResetsActors` to 1 in the plugin's INI file gives the plain command that same effect.
- tag: documented
- source: https://geckwiki.com/index.php?title=ResetInteriorAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The cell is clean at once after the call without being loaded.

### C13

- claim: `SetOwnershipTemp` (version 1.40) is called on a reference or takes a cell, and sets its owner to an NPC or faction base form, the player by default. It lasts for the session and is not stored in the save, unlike the plain ownership commands. If a plain command was used earlier its change is stored, so the temporary one is not applied when such a save loads. It returns 1 on success.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOwnershipTemp
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The owner is still the temporary one after the game is restarted.

### C14

- claim: `SetAllyTemp`, also `SetAllyShowOff` (version 1.30), takes faction1, faction2, F1toF2Flag and F2toF1Flag and makes the factions allies without storing it in the save; each flag is 0 for ally, the default, or 1 for friend. `SetEnemyTemp`, also `SetEnemyShowOff`, takes the same and makes them enemies; the flag is 0 for enemy, the default, or 1 for neutral.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetAllyTemp
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetEnemyTemp (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A temporary ally relation is still in place after reloading.

**The level-up menu and points**

### C15

- claim: `ShowPerkMenu` (version 1.20) shows the level-up menu on its perk page, with the way back to the skills page hidden, and does not raise the player's level. How many perks may be chosen defaults to what the current level would grant: at level 1, with two levels per perk, the answer is none. The perks-per-level setting of lStewieAl's Tweaks moves that default. A `numPerksOverride` greater than -1 replaces the count, and `menuTitleOverride` replaces the title, which otherwise comes from a game setting. The return value is 1 if the menu appeared and 0 if not, and the function works only in scripts. The page gives 1027 as the id of the level-up menu.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowPerkMenu
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The player gains a level when the menu opens.

### C16

- claim: `ShowSkillMenu`, also `ShowSkillsMenu` (version 1.20), takes numSkills (integer, default -1), showMenuDespiteNoPoints (integer, default 1) and menuTitleOverride (string). It shows the level-up menu on the skills page and marks that page as the final one, so the perk page is not visited. Passing numSkills changes how many skill points can be spent once the menu is up. When showMenuDespiteNoPoints is 1 the menu appears even if the player has no points to spend. It returns 1 on success and works only in scripts.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowSkillMenu
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The menu offers the perk page after the skills.

### C17

- claim: `GetCalculatedPerkPoints`, also `GetCalculatedPerkPointsEarnedPerLevel` (version 1.20), takes levelOverride (integer, optional). Outside the level-up menu it returns the perk points the next level-up would give; inside the menu it returns the most that can be spent in the current level-up. A non-zero levelOverride stands in for the player's level in the calculation, and it is applied before the extra level that is added when the menu is not open. The levels-per-perk game setting is taken into account. Support for lStewieAl's Tweaks perk-points setting was removed, so the page says the result is now only ever 1 or 0. The cut in points that applies when few perks are left to choose is not reflected, so it can overstate. It works in conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCalculatedPerkPoints
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The result is 3 for a player who gets one perk per level.

### C18

- claim: `GetCalculatedSkillPoints`, also `GetCalculatedSkillPointsEarnedPerLevel` (version 1.17), takes levelOverride and returns the skill points of the next level-up, or the maximum allottable in the menu. It counts the entry point that adjusts gained skill points and the Tweaks setting that modifies skill points earned. It does not count the reduction near the end, when nearly every skill is at its cap. It works in conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCalculatedSkillPoints
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A perk that adds skill points leaves the result unchanged.

### C19

- claim: `GetLevelUpMenuPoints` (version 1.17) takes checkPerks and checkAssigned (both boolean, default 0) and returns a count for the level-up menu that is currently open: skill points, or perks when checkPerks is set, and with checkAssigned the number the player has already assigned rather than the most that may be assigned. It returns -1 when the perk menu is not open, and the same holds when it is called from the handler of the menu-close event.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLevelUpMenuPoints
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Inside the close event of the menu the function returns the maximum.

### C20

- claim: `GetLevelUpMenuCurrentPage`, also `GetLevelUpMenuPage` (version 1.20), returns -1 when the menu is closed, 0 on the skills page and 1 on the perks page, and works only in scripts. `SetLevelUpMenuCurrentPage`, also `SetLevelUpMenuPage`, takes page (0 skills, 1 perks, 2 close the menu) and returns 1 when the page changed and 0 when the menu was closed or the page is the current one. If no perks are available, going to the perk page closes the menu; likewise when the Tweaks preview setting is off and the player gets no perks this level.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLevelUpMenuCurrentPage
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetLevelUpMenuCurrentPage (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Setting the page to the current page returns 1.

### C21

- claim: `SetLevelUpMenuCanExitEarly` (version 1.25) takes canExitEarly (1 or 0), lets the player leave the menu before spending all points of the page and returns 1 when the menu was open. The page says setting it back to 0 does not work.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetLevelUpMenuCanExitEarly
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with 0 makes the menu require all points again.

**Fast travel, messages, sounds, pause menu**

### C22

- claim: `GetPCCanFastTravel` (version 1.15) returns 1 when the player can fast travel from here, by the same check the game makes when a travel marker is clicked in the Pip-Boy. `GetPCHasScriptedFastTravelOverride` (1.15) returns 1 when a scripted override, as granted by the enable fast travel command, is held. Both work in conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPCCanFastTravel
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetPCHasScriptedFastTravelOverride (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The first returns 1 where the Pip-Boy refuses travel.

### C23

- claim: `ToggleQuestMessages` (version 1.17) takes bOn (integer, default -1) and switches all quest messages on or off, returning 1 when the change was made. Left at -1 it reports whether this function switched them off. `ClearCinematicTextQueue`, also `ClearQuestMessageQueue` (version 1.35), empties the quest message queue.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToggleQuestMessages
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ClearCinematicTextQueue (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Messages still show after the toggle with 0.

### C24

- claim: `GetIngestibleConsumeSound` and `SetIngestibleConsumeSound` (version 1.30) read and set the consume sound of an ingestible form, a reference standing for its base form. The setter takes newSound and returns 1 on success. Both work only in scripts.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetIngestibleConsumeSound
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetIngestibleConsumeSound (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The setter changes the reference only.

### C25

- claim: `ShowPauseMenu` (version 1.35) takes pauseMode, 0 default, and opens the pause menu; the modes are 0 normal, 1 load, 2 save, 3 settings, 4 help. In the main menu it can open those submenus.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowPauseMenu
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Mode 3 opens the load menu.

**Weapons and references**

### C26

- claim: `GetEquippedWeaponType` is called on an actor and returns the type of the weapon it has equipped, the value shown on the art and sound tab of the weapon in the editor, or 0 when nothing is equipped: 0 hand-to-hand melee, 1 one-hand melee, 2 two-hand melee, 3 one-hand pistol, 4 one-hand energy pistol, 5 two-hand rifle, 6 two-hand automatic, 7 two-hand energy rifle, 8 two-hand handle, 9 two-hand launcher, 10 one-hand grenade, 11 one-hand mine, 12 one-hand lunchbox mine, 13 one-hand thrown (spears, New Vegas only). The page points to `GetWeaponAnimType` for the animation type, which the editor's label for this field suggests but which is a separate value.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEquippedWeaponType
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An unarmed actor returns 1.

### C27

- claim: `WeaponHasFlag`, also `GetWeaponHasFlag` (version 1.15), takes flagIndex and a weapon base form, optional, and returns 1 when that flag is set; `SetWeaponFlag`, also `SetWeaponHasFlag` (version 1.40), takes flagIndex, bFlagOn and the weapon and sets or clears it, returning 1 on success. The flags are 0 ignores normal weapon resistance, 1 automatic, 2 has scope, 3 cannot be dropped, 4 hides backpack, 5 embedded weapon, 6 no first-person iron sights animations, 7 nonplayable, 8 player only, 9 NPCs use ammo, 10 no jam after reload, 11 overrides action points, 12 minor crime, 13 range fixed, 14 not used in normal combat, 15 overrides the damage to weapon multiplier, 16 no third-person iron sights animations, 17 short burst, 18 rumble alternate, 19 long burst, 20 scope has night vision, 21 scope from a mod.
- tag: documented
- source: https://geckwiki.com/index.php?title=WeaponHasFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWeaponFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Flag 3 reads as set for a weapon that can be dropped.

### C28

- claim: `DisableAlt`, also `SnigOff` (version 1.17), takes FadeOut (default 0) and disables the reference it is called on. Its one difference from the plain disable is that it also works on a reference that has an enable parent; the page warns this is not well tested. A disabled reference is not drawn, a disabled actor stops running its AI, and scripts on it keep running. The fade does not reach children of an enable parent, which vanish at once. Disabling does not remove the reference from the game, so it cannot be used to keep a save small. `EnableAlt`, also `SnigOn`, takes FadeIn (default 1) and enables the reference, likewise also with an enable parent.
- tag: documented
- source: https://geckwiki.com/index.php?title=DisableAlt
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=EnableAlt (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A reference with an enable parent is refused by `DisableAlt`.

**Compatibility notes**

### C29

- claim: The level-up menu has the id 1027 on the page of `ShowPerkMenu`, and the item type codes are those listed for `RemoveAllItemsShowOff`. Notes of this project, not statements of the pages: the mask of equip slots is the one in the actor file of this extender, and nothing here depends on the width of form ids.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowPerkMenu
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A page gives a menu number other than 1027 for the level-up menu.

## Open questions

- The easing function names: the page gives only the start of each name, case-insensitive, and the visual examples it points to are not saved.
- What `RemoveAllItemsShowOff` does with the exception list and some flags: the page says it is broken in those parts.
- Which name of an easing family matches when two names share a start.
- Whether `SetOwnershipTemp` and the temporary faction functions are cleared when a save is loaded or only when the game is restarted.
- The opcodes of these functions. The reference pages state none.
