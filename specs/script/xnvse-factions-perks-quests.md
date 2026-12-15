---
topic: xnvse-factions-perks-quests
system: script
status: draft
---

# xNVSE script functions: factions, perks, quests, game settings, player controls and mod-local data

## Scope

The remaining small families of the script extender: factions of a base actor and required ranks, perk ranks, quest objectives, game settings, the per-mod disabling of player controls, data kept per mod, name comparison, the generic list functions, the label and jump statements, and a few single functions.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetBaseNumFactions | https://geckwiki.com/index.php?title=GetBaseNumFactions | 2026-11-21 |
| GECK Wiki, GetBaseNthFaction | https://geckwiki.com/index.php?title=GetBaseNthFaction | 2026-11-21 |
| GECK Wiki, GetBaseNthRank | https://geckwiki.com/index.php?title=GetBaseNthRank | 2026-11-21 |
| GECK Wiki, GetNumRanks | https://geckwiki.com/index.php?title=GetNumRanks | 2026-11-21 |
| GECK Wiki, GetOwningFactionRequiredRank | https://geckwiki.com/index.php?title=GetOwningFactionRequiredRank | 2026-11-21 |
| GECK Wiki, SetOwningFactionRequiredRank | https://geckwiki.com/index.php?title=SetOwningFactionRequiredRank | 2026-11-21 |
| GECK Wiki, GetParentCellOwningFactionRequiredRank | https://geckwiki.com/index.php?title=GetParentCellOwningFactionRequiredRank | 2026-11-21 |
| GECK Wiki, GetPerkRank | https://geckwiki.com/index.php?title=GetPerkRank | 2026-11-21 |
| GECK Wiki, GetAltPerkRank | https://geckwiki.com/index.php?title=GetAltPerkRank | 2026-11-21 |
| GECK Wiki, GetQuestObjectiveCount | https://geckwiki.com/index.php?title=GetQuestObjectiveCount | 2026-11-21 |
| GECK Wiki, GetNthQuestObjective | https://geckwiki.com/index.php?title=GetNthQuestObjective | 2026-11-21 |
| GECK Wiki, GetCurrentObjective | https://geckwiki.com/index.php?title=GetCurrentObjective | 2026-11-21 |
| GECK Wiki, SetCurrentQuest | https://geckwiki.com/index.php?title=SetCurrentQuest | 2026-11-21 |
| GECK Wiki, GetNumericGameSetting | https://geckwiki.com/index.php?title=GetNumericGameSetting | 2026-11-21 |
| GECK Wiki, SetNumericGameSetting | https://geckwiki.com/index.php?title=SetNumericGameSetting | 2026-11-21 |
| GECK Wiki, SetStringGameSettingEx | https://geckwiki.com/index.php?title=SetStringGameSettingEx | 2026-11-21 |
| GECK Wiki, DisablePlayerControlsAlt | https://geckwiki.com/index.php?title=DisablePlayerControlsAlt | 2026-11-21 |
| GECK Wiki, EnablePlayerControlsAlt | https://geckwiki.com/index.php?title=EnablePlayerControlsAlt | 2026-11-21 |
| GECK Wiki, DisablePlayerControlsAltEx | https://geckwiki.com/index.php?title=DisablePlayerControlsAltEx | 2026-11-21 |
| GECK Wiki, EnablePlayerControlsAltEx | https://geckwiki.com/index.php?title=EnablePlayerControlsAltEx | 2026-11-21 |
| GECK Wiki, GetPlayerControlsDisabledAlt | https://geckwiki.com/index.php?title=GetPlayerControlsDisabledAlt | 2026-11-21 |
| GECK Wiki, GetPlayerControlsDisabledAltEx | https://geckwiki.com/index.php?title=GetPlayerControlsDisabledAltEx | 2026-11-21 |
| GECK Wiki, SetModLocalData | https://geckwiki.com/index.php?title=SetModLocalData | 2026-11-21 |
| GECK Wiki, GetModLocalData | https://geckwiki.com/index.php?title=GetModLocalData | 2026-11-21 |
| GECK Wiki, ModLocalDataExists | https://geckwiki.com/index.php?title=ModLocalDataExists | 2026-11-21 |
| GECK Wiki, RemoveModLocalData | https://geckwiki.com/index.php?title=RemoveModLocalData | 2026-11-21 |
| GECK Wiki, CompareNames | https://geckwiki.com/index.php?title=CompareNames | 2026-11-21 |
| GECK Wiki, GenericGetForm | https://geckwiki.com/index.php?title=GenericGetForm | 2026-11-21 |
| GECK Wiki, GenericAddForm | https://geckwiki.com/index.php?title=GenericAddForm | 2026-11-21 |
| GECK Wiki, GenericDeleteForm | https://geckwiki.com/index.php?title=GenericDeleteForm | 2026-11-21 |
| GECK Wiki, GenericReplaceForm | https://geckwiki.com/index.php?title=GenericReplaceForm | 2026-11-21 |
| GECK Wiki, PickOneOf | https://geckwiki.com/index.php?title=PickOneOf | 2026-11-21 |
| GECK Wiki, Label | https://geckwiki.com/index.php?title=Label | 2026-11-21 |
| GECK Wiki, Goto | https://geckwiki.com/index.php?title=Goto | 2026-11-21 |
| GECK Wiki, Loop | https://geckwiki.com/index.php?title=Loop | 2026-11-21 |
| GECK Wiki, EndVATScam | https://geckwiki.com/index.php?title=EndVATScam | 2026-11-21 |
| GECK Wiki, SetOutputLocalMapPicturesGrids | https://geckwiki.com/index.php?title=SetOutputLocalMapPicturesGrids | 2026-11-21 |
| GECK Wiki, OutputLocalMapPicturesOverride | https://geckwiki.com/index.php?title=OutputLocalMapPicturesOverride | 2026-11-21 |
| GECK Wiki, SetNthDefaultForm | https://geckwiki.com/index.php?title=SetNthDefaultForm | 2026-11-21 |

## Claims

**Factions and ranks**

### C1

- claim: `GetBaseNumFactions` takes an optional character form and may be called on an actor. It returns how many factions the base form belongs to.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBaseNumFactions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a base form in two factions the call returns another number.

### C2

- claim: `GetBaseNthFaction` takes NthFaction (integer) and an optional actor form (character or creature) and returns the faction at that place of the base form's membership list. `GetBaseNthRank` takes the same and returns the rank held in that faction as an integer. The same place means the same membership in both. Both may be called on an actor.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBaseNthFaction
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetBaseNthRank (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The rank at place 0 belongs to another faction than the one returned at place 0.

### C3

- claim: `GetNumRanks` takes a faction and returns its number of ranks.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumRanks
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A faction with four ranks gives another number.

### C4

- claim: `GetOwningFactionRequiredRank`, short form `GetOwningFactionRank`, is called on a reference and returns the rank a member of the owning faction needs to count as owner. `SetOwningFactionRequiredRank` takes Rank (integer) and sets it. The getter comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetOwningFactionRequiredRank
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetOwningFactionRequiredRank (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After setting 2 the getter returns another number.

### C5

- claim: `GetParentCellOwningFactionRequiredRank` is called on a reference and returns the rank needed for ownership of the cell the reference is in. Its short form is `CetCellFactionRank`, with a C: the misspelling is the registered name, and the spelling with G does not exist. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetParentCellOwningFactionRequiredRank
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script with the spelling `GetCellFactionRank` compiles.

**Perks**

### C6

- claim: `GetPerkRank` is called on the player only and takes a perk. It returns 0 when the player lacks the perk, otherwise the rank, counted from 1. It returns -1 when the perk argument or the calling reference is empty.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPerkRank
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call for a perk the player has at its first rank returns 0.

### C7

- claim: `GetAltPerkRank` is called on the player only, takes a perk and returns the rank of that perk on the companion side, the list of perks the player's followers get. It returns -1 when the perk argument or the calling reference is empty.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAltPerkRank
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns the same as `GetPerkRank` for a perk added only to the player.

**Quests**

### C8

- claim: `GetQuestObjectiveCount`, short form `GetObjectiveCount`, takes a quest and returns its number of objectives. `GetNthQuestObjective`, short form `GetNthObjective`, takes a quest and index (integer) and returns the id of the objective at that place. Both come from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetQuestObjectiveCount
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetNthQuestObjective (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The id at the last place cannot be read with the count less one as index.

### C9

- claim: `GetCurrentObjective`, short form `GetCurObjID`, takes nothing and returns the id of the current objective. Its syntax line shows a calling reference that the description does not use. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCurrentObjective
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns a quest form.

### C10

- claim: `SetCurrentQuest` takes a quest and makes it the active quest, exactly as the game's own function for forcing the active quest does. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetCurrentQuest
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The quest marker does not move to the named quest.

**Game settings**

### C11

- claim: `GetNumericGameSetting` takes settingName (string) and returns the value of a numeric game setting, whole or fractional by the setting. It comes from the Fallout 3 script extender. The compiler does not check the name.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumericGameSetting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call for an integer setting returns a string.

### C12

- claim: `SetNumericGameSetting` takes settingName (string) and a float, accepts variables, and returns 1 when the setting was changed and 0 when not, for instance when no setting has that name. The change is not stored in the save: it lasts for the session.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetNumericGameSetting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A setting changed this way keeps the new value after the game was ended and started again.

### C13

- claim: `SetStringGameSettingEx` takes one format string, with values for its specifiers after it, that holds the setting's name, a vertical bar and the new text. From the console an at sign stands in for the bar. It sets a text game setting and returns nothing. The page marks it as outdated in favour of a function of another plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetStringGameSettingEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call whose string holds name and text separated by a comma sets the text.

**Player controls per mod**

### C14

- claim: `DisablePlayerControlsAlt` takes seven optional flags in this order: movement, Pip-Boy, fighting, point of view, looking, rollover text, sneaking. With no arguments the first four are 1 and the last three 0, as with the game's own function. It disables the controls named by the flags that are 1.
- tag: documented
- source: https://geckwiki.com/index.php?title=DisablePlayerControlsAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with no arguments disables looking.

### C15

- claim: The alternative control functions differ from the game's own in two ways. Their effect is not stored in the save and is cleared whenever a save is loaded. And it is kept per mod: a control stays disabled as long as at least one mod has it disabled, so each mod only undoes its own request.
- tag: documented
- source: https://geckwiki.com/index.php?title=DisablePlayerControlsAlt
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=EnablePlayerControlsAlt (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two mods disable movement, one enables it again, and the player can move.

### C16

- claim: What each control flag does: movement also blocks activating objects and hides parts of the HUD (action points, health, crosshair); looking locks the view; Pip-Boy also blocks the wait menu; fighting blocks drawing a weapon and holsters a drawn one; point of view blocks third person and forces first person; rollover text hides the prompt on objects; sneaking blocks sneaking and ends it.
- tag: documented
- source: https://geckwiki.com/index.php?title=DisablePlayerControlsAlt
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=DisablePlayerControlsAltEx (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With only the Pip-Boy flag set the wait menu opens.

### C17

- claim: `DisablePlayerControlsAltEx` takes one optional integer, flags, a bit mask of controls to disable. Bit values: 1 movement, 2 looking, 4 Pip-Boy, 8 fighting, 16 point of view, 32 rollover text, 64 sneaking, 128 attacking (drawing still allowed), 256 entering VATS, 512 jumping, 1024 aiming or blocking, 2048 running (the player walks), 4096 sleeping, 8192 waiting, 16384 fast travel. The last three exist since version 6.3.5. Without the argument it disables movement, Pip-Boy, fighting and point of view.
- tag: documented
- source: https://geckwiki.com/index.php?title=DisablePlayerControlsAltEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call with 512 leaves the player able to jump.

### C18

- claim: The bit order is not the argument order of `DisablePlayerControlsAlt`: looking is the second bit but the fifth argument. The bit order is that of the game's own stored flags.
- tag: documented
- source: https://geckwiki.com/index.php?title=DisablePlayerControlsAltEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call with 2 disables the Pip-Boy.

### C19

- claim: `EnablePlayerControlsAlt` takes the same seven optional flags and `EnablePlayerControlsAltEx` the same optional bit mask. Each removes the calling mod's request for the named controls. With no arguments all controls are named. Neither undoes what the game's own disabling function did.
- tag: documented
- source: https://geckwiki.com/index.php?title=EnablePlayerControlsAlt
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=EnablePlayerControlsAltEx (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the game's own function disabled movement, `EnablePlayerControlsAlt` gives movement back.

### C20

- claim: `GetPlayerControlsDisabledAlt` takes an optional integer disabledHow (default 0) and then the seven optional flags; `GetPlayerControlsDisabledAltEx` takes disabledHow and an optional bit mask. Each returns 1 when at least one of the named controls is disabled. disabledHow 0 looks only at requests of the calling mod, 1 at requests of any mod through the alternative functions, 2 at those and at the game's own disabling. With no control arguments all controls are named.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPlayerControlsDisabledAlt
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetPlayerControlsDisabledAltEx (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With disabledHow 0 the call returns 1 for a control that only another mod disabled.

**Data kept per mod**

### C21

- claim: `SetModLocalData` takes Key (string) and Data and stores the data under that key for the mod that owns the calling script. Data is a string, a number or a form, never an array. Keys ignore letter case, and one key holds one value. It returns 1 on success.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetModLocalData
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A value stored by one mod is read by a script of another mod under the same key.

### C22

- claim: `GetModLocalData` takes Key and returns the value stored for the calling script's mod, or 0 when there is none. `ModLocalDataExists` returns 1 when a value exists. `RemoveModLocalData` deletes the entry and returns 1 when one existed, 0 when not.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetModLocalData
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ModLocalDataExists (saved 2026-11-21), https://geckwiki.com/index.php?title=RemoveModLocalData (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After removal `ModLocalDataExists` still returns 1.

**Names and generic lists**

### C23

- claim: `CompareNames` takes secondForm (base form) and an optional firstForm (base form), and may be called on a reference that then is the first form. It compares the display names of the two base forms. Equal names give 0. Otherwise the page says the result tells which name is longer: -1 when the first form's is, 1 when the second's is. It comes from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=CompareNames
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two forms with the same name give a result other than 0.

### C24

- claim: The page ties the sign of the result of `CompareNames` to name length. An ordinary text comparison gives a sign by alphabetical order, which the page's wording does not rule out for names of equal length.
- tag: documented
- source: https://geckwiki.com/index.php?title=CompareNames
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two different names of equal length give 0.

### C25

- claim: Four functions reach lists of forms that are part of another form, chosen by ListCode: 0 the hair styles of a race, 1 the eyes of a race, 5 the packages of a base actor, 6 its spells, 7 its levelled spells, 10 the head parts of a character, 13 the entries of a form list. Each takes ListCode (integer) and Target (the form that owns the list).
- tag: documented
- source: https://geckwiki.com/index.php?title=GenericGetForm
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GenericAddForm (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Code 5 with a character returns a spell.

### C26

- claim: `GenericGetForm` adds Index and returns the form at that place. `GenericAddForm` takes ToAdd (form) and Index and inserts there, with -2 meaning the end; it returns nothing. `GenericDeleteForm` takes Index and returns the form it removed. `GenericReplaceForm` takes New (form) and Index and returns the form it replaced. Places count from 0. A change to an actor's head parts shows after the actor's 3D is rebuilt.
- tag: documented
- source: https://geckwiki.com/index.php?title=GenericGetForm
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GenericAddForm (saved 2026-11-21), https://geckwiki.com/index.php?title=GenericDeleteForm (saved 2026-11-21), https://geckwiki.com/index.php?title=GenericReplaceForm (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GenericDeleteForm` returns the form that follows the removed one.

### C27

- claim: `PickOneOf` is called on a reference with an inventory and takes a form list. Of the items that are both in the inventory and in the list it returns one at random, or 0 when there is none.
- tag: documented
- source: https://geckwiki.com/index.php?title=PickOneOf
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns an item that is in the list but not in the inventory.

**Labels, jumps and the loop end**

### C28

- claim: `Label` takes labelID (integer) and marks a place in a script. `Goto` takes labelID and continues the script at the place of that label, which must have been passed before: jumps go backward, to make loops. Ids run from 0 to 255; others do not work. Both come from the Fallout 3 script extender, and the pages advise the loop statements of the New Vegas extender instead.
- tag: documented
- source: https://geckwiki.com/index.php?title=Label
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Goto (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A `Goto` to a label that lies further down in the script jumps forward.

### C29

- claim: `Loop` takes nothing and marks the end of a while or foreach block. The blocks are specified in xnvse-loops-and-language.
- tag: documented
- source: https://geckwiki.com/index.php?title=Loop
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A while block compiles without it.

**Single functions**

### C30

- claim: `EndVATScam` takes nothing. It deselects any target and leaves VATS, letting an attack that is under way finish.
- tag: documented
- source: https://geckwiki.com/index.php?title=EndVATScam
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The attack in progress is cut off.

### C31

- claim: `SetOutputLocalMapPicturesGrids`, short form `SetOLMPGrids`, takes uGridsOverride (integer). `OutputLocalMapPicturesOverride`, short form `OLMPOR`, was meant to run the console command that writes local map pictures with that number of loaded cells in place of the game's setting. It does not: it behaves exactly as the plain console command whatever number was set.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOutputLocalMapPicturesGrids
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=OutputLocalMapPicturesOverride (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The pictures written after setting an override cover more cells than the plain command's.
- engine: do not reproduce: the fixed behaviour is the target

### C32

- claim: `SetNthDefaultForm` takes Index (integer) and New (form) and replaces the entry at that place of the game's list of default objects, the forms the editor shows under its gameplay menu. It returns nothing and does not check that the new form fits the place.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetNthDefaultForm
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call the game still uses the old default object for that purpose.

## Open questions

- What `GetCurrentObjective` returns when no quest is active.
- The numbering of the default objects for `SetNthDefaultForm`; the page points to a place outside public documentation for it.
- Whether mod-local data is stored in the save or lasts for the session.
- Whether the per-mod control requests are told apart by plugin of the calling script, and what a call from the console counts as.
- Whether the generic list changes are stored in the save.
- The opcodes of these functions. The reference pages state none.
