---
topic: jip-utility
system: script
status: draft
---

# JIP LN NVSE script functions: numbers, strings, console access, version checks, optional patches and the main-loop callback

## Scope

Small helper functions of the JIP LN plugin: minimum, maximum and random numbers, regular expressions on strings, string game settings, joining arrays, running a console line, version and state checks, the optional game patches with their settings file, clearing the plugin's saved data, and the callback that runs every few frames.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetMaxOf | https://geckwiki.com/index.php?title=GetMaxOf | 2026-11-21 |
| GECK Wiki, GetMinOf | https://geckwiki.com/index.php?title=GetMinOf | 2026-11-21 |
| GECK Wiki, GetRandomInRange | https://geckwiki.com/index.php?title=GetRandomInRange | 2026-11-21 |
| GECK Wiki, Sv RegexMatch | https://geckwiki.com/index.php?title=Sv_RegexMatch | 2026-11-21 |
| GECK Wiki, Sv RegexSearch | https://geckwiki.com/index.php?title=Sv_RegexSearch | 2026-11-21 |
| GECK Wiki, Sv RegexReplace | https://geckwiki.com/index.php?title=Sv_RegexReplace | 2026-11-21 |
| GECK Wiki, Ar Cat | https://geckwiki.com/index.php?title=Ar_Cat | 2026-11-21 |
| GECK Wiki, GetStringSetting | https://geckwiki.com/index.php?title=GetStringSetting | 2026-11-21 |
| GECK Wiki, SetStringSetting | https://geckwiki.com/index.php?title=SetStringSetting | 2026-11-21 |
| GECK Wiki, GetTimeStamp | https://geckwiki.com/index.php?title=GetTimeStamp | 2026-11-21 |
| GECK Wiki, Console | https://geckwiki.com/index.php?title=Console | 2026-11-21 |
| GECK Wiki, Search | https://geckwiki.com/index.php?title=Search | 2026-11-21 |
| GECK Wiki, GetNVSEVersionFull | https://geckwiki.com/index.php?title=GetNVSEVersionFull | 2026-11-21 |
| GECK Wiki, GetLNVersion | https://geckwiki.com/index.php?title=GetLNVersion | 2026-11-21 |
| GECK Wiki, GetIsLAA | https://geckwiki.com/index.php?title=GetIsLAA | 2026-11-21 |
| GECK Wiki, GetDebugModeState | https://geckwiki.com/index.php?title=GetDebugModeState | 2026-11-21 |
| GECK Wiki, SetOptionalPatch | https://geckwiki.com/index.php?title=SetOptionalPatch | 2026-11-21 |
| GECK Wiki, GetOptionalPatch | https://geckwiki.com/index.php?title=GetOptionalPatch | 2026-11-21 |
| GECK Wiki, ClearJIPSavedData | https://geckwiki.com/index.php?title=ClearJIPSavedData | 2026-11-21 |
| GECK Wiki, SetGameMainLoopCallback | https://geckwiki.com/index.php?title=SetGameMainLoopCallback | 2026-11-21 |

## Claims

**Numbers**

### C1

- claim: `GetMaxOf` takes two to five floats and returns the largest; `GetMinOf` takes the same and returns the smallest.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMaxOf
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetMinOf (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetMaxOf 1 7 3` returns a number other than 7.

### C2

- claim: `GetRandomInRange` takes min and max (integers) and returns a random whole number that is at least min and below max.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRandomInRange
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Many calls with 0 and 3 return a 3.

### C3

- claim: The page of `GetRandomInRange` states the upper bound as excluded in its description and as included in the comment of its example. The two disagree.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRandomInRange
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Many calls with 0 and 3 show whether 3 occurs.

**Strings and arrays**

### C4

- claim: `Sv_RegexMatch` takes targetSeq (a string variable), a format string that holds a regular expression, and up to 20 values, and returns 1 when the string matches the pattern, else 0. The page's example counts a string as matching a pattern that describes only its beginning.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_RegexMatch
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The string "abc" tested against the pattern "abd" gives 1.

### C5

- claim: `Sv_RegexSearch` takes targetSeq (a string variable), a format string with a regular expression and up to 20 values, and returns an array of every part of the string that matches the pattern.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_RegexSearch
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a string with three matching words the array has another size.

### C6

- claim: `Sv_RegexReplace` takes targetSeq (a string variable), one format string and up to 20 values. The format string holds the replacement text, a vertical bar and then the pattern. It returns a copy of the string in which every match of the pattern is replaced. The variable itself is not changed.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_RegexReplace
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The pattern is read from the part before the vertical bar.

### C7

- claim: A pattern that is not a valid regular expression makes the original game crash in all three functions. A script that cannot be sure of its pattern checks it first with a function of another plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=Sv_RegexMatch
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Sv_RegexSearch (saved 2026-11-21), https://geckwiki.com/index.php?title=Sv_RegexReplace (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An invalid pattern returns 0 and the game continues, in the original.
- engine: do not reproduce: the fixed behaviour is the target

### C8

- claim: `Ar_Cat`, also registered as `pinto_Cat`, takes baseArray, toAddArray and an optional integer overrideOldKeys (default 0). It adds the elements of the second array to the first. It does nothing when either array is invalid or when the two are of different kinds. For key-value arrays, a key present in both keeps the first array's value unless overrideOldKeys is set. Arrays of the keyed kinds and the third argument are supported since version 56.34; before, only list arrays worked.
- tag: documented
- source: https://geckwiki.com/index.php?title=Ar_Cat
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With overrideOldKeys 0, a shared key takes the second array's value.

### C9

- claim: `GetStringSetting` takes setting (string) and returns the text of a string game setting. `SetStringSetting` takes settingName and newValue (strings) and sets it. The pages say the extender's own functions for the same purpose do not work correctly.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetStringSetting
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetStringSetting (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetStringSetting`, `GetStringSetting` returns the old text.

### C10

- claim: `GetTimeStamp` takes nothing and returns the local clock time as a string of hours, minutes and seconds, two digits each, joined by hyphens.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetTimeStamp
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The result contains colons.

**Console and checks**

### C11

- claim: `Console` takes one format string and runs it as a line typed into the game's console, which lets a script use any console command. It returns a float whose meaning the page does not state. In version 57.30 of the plugin the function was broken; other plugins repaired it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Console
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `Console` with the collision toggle command leaves collision unchanged on a version other than 57.30.

### C12

- claim: `Search` is a console command the plugin adds: it takes name (string) and an optional type, and prints to the console every form whose name or editor id contains the text. The type narrows the output and may be given as a form type number or as the four-letter record code. A text with a space is written in quotation marks.
- tag: documented
- source: https://geckwiki.com/index.php?title=Search
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The command with a type prints forms of other types.

### C13

- claim: `GetNVSEVersionFull` takes nothing and returns one float that combines the extender's version, revision and beta numbers. It occupies an opcode of the base game that is otherwise unused and returns 0 there, so a script may call it to test for the extender and this plugin without failing when they are absent: the result is then 0. Before version 57.05 of the plugin the function was broken, and scripts compiled before must be compiled again.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNVSEVersionFull
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the extender and the plugin loaded the call returns 0.

### C14

- claim: `GetLNVersion`, also `GetJIPLNVersion`, takes nothing and now always returns 0. It is kept so old scripts compile; the plugin's version is asked through the extender's plugin version query.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLNVersion
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns the plugin's version number.

### C15

- claim: `GetIsLAA` takes nothing and returns 0 when the game's program is not marked to use more than 2 GB of memory, 1 when it is marked but a test allocation failed, and 2 when both hold.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetIsLAA
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: On a program patched for large addresses the call returns 0.

### C16

- claim: Compatibility note: the question has no meaning for this engine, which is a 64-bit program. Scripts use the answer to warn the player, so the fitting answer here is 2.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetIsLAA
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A mod's script shows its memory warning here.

### C17

- claim: `GetDebugModeState` takes debugMode (integer 0 to 4) and returns whether that console toggle is on: 0 god mode, 1 AI, 2 combat AI, 3 collision, 4 the toggle the console calls TB. It works in scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDebugModeState
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the collision toggle the call with 3 returns the same as before.

**Optional patches**

### C18

- claim: `SetOptionalPatch` takes patchName (string) and enable (flag) and switches one of the plugin's optional game patches on or off while the game runs. `GetOptionalPatch` takes patchName and returns 1 when it is on. The same names are keys of the plugin's settings file, jip_nvse.ini in the plugins folder of the extender under Data; a patch set to on there is applied when the game starts.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOptionalPatch
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetOptionalPatch (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetOptionalPatch` returns 0 for a patch that the settings file switches on.

### C19

- claim: Four keys switch on repairs of faults of the original game. bIgnoreDTDRFix: in the original the weapon effect meant to bypass armour does nothing; the patch gives it its effect. bProjImpactDmgFix: in the original a direct hit by an exploding projectile hurts by the blast alone; with the patch the target also takes the damage of the hit itself. bGameDaysPassedFix: in the original the two global clocks, days passed and hour of day, stand still during normal play and move only when time is skipped by sleep, waiting or fast travel, so the hardcore needs stand still too; the patch keeps them running. bHardcoreNeedsFix: hardcore needs can reach negative values and then rise wrongly or not at all.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOptionalPatch
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The original game with none of the patches shows none of these four faults.
- engine: do not reproduce: the fixed behaviour is the target

### C20

- claim: More repairs: bNoFailedScriptLocks: in the original a script that fails once is not run again until the game restarts; the patch keeps it running. bMultiProjectileFix removes short stalls when a weapon with several projectiles per shot hits living targets. bCreatureSpreadFix: non-human actors get the full spread penalty for unaimed fire because they have no aiming animations; the patch removes that, which makes some enemies deadlier. bSneakBoundingBoxFix: the collision box of an actor does not shrink when crouching in the original, so a crouched player cannot pass low gaps; the patch scales it. bLoadScreenFix makes the loading menu prefer screens tied to the current location.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOptionalPatch
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The original game lets a crouched player pass a gap lower than standing height.
- engine: do not reproduce: the fixed behaviour is the target

### C21

- claim: bDoublePrecision makes script arithmetic and comparisons work in double precision instead of single, which in the original gives wrong comparison results and inexact sums for large numbers, and it guarantees that a division by zero in a script causes neither an error nor a crash.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOptionalPatch
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original without the patch, two large equal numbers computed in different ways compare as equal in every case.
- engine: do not reproduce: the fixed behaviour is the target

### C22

- claim: Patches that change the rules of play rather than repair: bEnableFO3Repair brings back the repair menu of Fallout 3 and caps repair at the player's repair skill in percent of full condition. bEnableBigGunsSkill restores big guns as a working skill. bLocalizedDTDR counts head armour only for head hits and body armour only for body hits, and needs bIgnoreDTDRFix. bNPCWeaponMods gives non-player characters a chance, rising with level, to carry weapon mods on their main weapon. bVoiceModulationFix adds a slight distortion to the voices of talking activators and holotapes. uNPCPerks lets perks work on every non-player character, not only on the player and companions.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOptionalPatch
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With bEnableFO3Repair on and a repair skill of 75, an item can be repaired to full condition.

### C23

- claim: Two convenience patches: bQttSelectShortKeys lets the player move a whole stack with Shift held and a single item with Ctrl held in the inventory, container and barter menus, skipping the quantity menu. bEnableNVACAlerts shows a corner message and console details when the separate anti-crash plugin caught a failure.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOptionalPatch
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With bQttSelectShortKeys on, Shift-click on a stack opens the quantity menu.

### C24

- claim: `ClearJIPSavedData` takes four flags: scriptVars, linkedRefs, auxVars and refMaps. It deletes the data of the named kinds that this plugin stores in its part of the save: script variables that the calling mod added at run time, linked references the calling mod set, auxiliary variables and reference-keyed arrays. For the last two, 1 selects the permanent ones private to the calling mod and 2 the permanent public ones. Deleted data is not written with the next save.
- tag: documented
- source: https://geckwiki.com/index.php?title=ClearJIPSavedData
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call with auxVars 1, a private permanent auxiliary variable of the calling mod still reads its value.

**The main-loop callback**

### C25

- claim: `SetGameMainLoopCallback`, short form `SGMLC`, takes callbackScript (a user-defined function with no arguments), setORremove (1 registers, 0 removes), an optional callDelay (integer, in frames, default 1) and an optional modeFlag (integer mask, default 3). Once registered the function is called again and again with that many frames between calls.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetGameMainLoopCallback
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With callDelay 30 the function runs every frame.

### C26

- claim: Mode flag values: 1 run while the game is in play, 2 run while a menu is open, 8 remove the callback by itself when a game is loaded or the main menu is entered. The default 3 runs in both modes and keeps the callback across loads.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetGameMainLoopCallback
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With mode flag 1 the function runs while the Pip-Boy is open.

### C27

- claim: When the registering call is made on a reference, each call of the function is made on that reference; otherwise on the player.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetGameMainLoopCallback
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Registered on a companion's reference, the function sees the player as its calling reference.

## Open questions

- What `Sv_RegexMatch` requires: a match of the whole string or of a part.
- The regular expression dialect of the three functions.
- How `GetNVSEVersionFull` combines the three numbers into one float.
- Whether a main-loop callback registered twice runs twice, and whether callbacks are stored in the save.
- Which settings besides the patch names jip_nvse.ini holds; the plugin's own page would say.
- The opcodes of these functions. The reference pages state none, apart from the remark on `GetNVSEVersionFull`.
