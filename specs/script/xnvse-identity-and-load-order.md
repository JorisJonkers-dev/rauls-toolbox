---
topic: xnvse-identity-and-load-order
system: script
status: draft
---

# xNVSE: plugin names and versions, load-order queries, session flags, settings and run-time errors

## Scope

How scripts ask which extender and which extender plugins are present, the documented names plugins report, the opcode ranges, the functions that turn a plugin file name into a load-order index and an index into a form, the two once-per-script flags mods use to initialise, the extender's own settings file, and what counts as a run-time error. Other function families have their own files.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, New Vegas Script Extender | https://geckwiki.com/index.php?title=New_Vegas_Script_Extender | 2026-11-21 |
| GECK Wiki, IsPluginInstalled | https://geckwiki.com/index.php?title=IsPluginInstalled | 2026-11-21 |
| GECK Wiki, GetPluginVersion | https://geckwiki.com/index.php?title=GetPluginVersion | 2026-11-21 |
| GECK Wiki, GetNVSEVersion | https://geckwiki.com/index.php?title=GetNVSEVersion | 2026-11-21 |
| GECK Wiki, GetNVSERevision | https://geckwiki.com/index.php?title=GetNVSERevision | 2026-11-21 |
| GECK Wiki, GetNVSEBeta | https://geckwiki.com/index.php?title=GetNVSEBeta | 2026-11-21 |
| GECK Wiki, IsModLoaded | https://geckwiki.com/index.php?title=IsModLoaded | 2026-11-21 |
| GECK Wiki, GetModIndex | https://geckwiki.com/index.php?title=GetModIndex | 2026-11-21 |
| GECK Wiki, BuildRef | https://geckwiki.com/index.php?title=BuildRef | 2026-11-21 |
| GECK Wiki, GetNumLoadedMods | https://geckwiki.com/index.php?title=GetNumLoadedMods | 2026-11-21 |
| GECK Wiki, GetNthModName | https://geckwiki.com/index.php?title=GetNthModName | 2026-11-21 |
| GECK Wiki, GetSourceModIndex | https://geckwiki.com/index.php?title=GetSourceModIndex | 2026-11-21 |
| GECK Wiki, GetGameRestarted | https://geckwiki.com/index.php?title=GetGameRestarted | 2026-11-21 |
| GECK Wiki, GetGameLoaded | https://geckwiki.com/index.php?title=GetGameLoaded | 2026-11-21 |
| GECK Wiki, NVSE Config Options | https://geckwiki.com/index.php?title=NVSE_Config_Options | 2026-11-21 |
| GECK Wiki, NVSE Error | https://geckwiki.com/index.php?title=NVSE_Error | 2026-11-21 |
| GECK Wiki, NVSE Opcode Base | https://geckwiki.com/index.php?title=NVSE_Opcode_Base | 2026-11-21 |
| xNVSE repository, README (prose only) | https://github.com/xNVSE/NVSE | 2026-11-21 |

## Claims

**The extender**

### C1

- claim: The extender is started through its own loader program, nvse_loader.exe, or by the game's program itself once that was patched for 4 GB of memory. Its files lie in the game's root folder, not in the Data folder.
- tag: documented
- source: https://github.com/xNVSE/NVSE
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The original extender loads when its files lie only in the Data folder.

### C2

- claim: The extender supports the Steam and GOG releases of the game. It does not support the German low-violence release, the Game Pass release or the Bethesda.net release; the Epic release needs a separate patcher.
- tag: documented
- source: https://github.com/xNVSE/NVSE
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The README lists the Game Pass release as supported.

### C3

- claim: The extender has most of the functions of the Fallout 3 script extender; the reverse does not hold.
- tag: documented
- source: https://geckwiki.com/index.php?title=New_Vegas_Script_Extender
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A function page marked as coming from the Fallout 3 extender names a function the New Vegas extender lacks.

### C4

- claim: Opcodes 0x0000 to 0x13FF (5120) belong to the game itself and 0x1400 to 0x1FFF (3072) to the extender. Plugins take ranges above: JIP LN NVSE 0x2200 to 0x2FFF, JohnnyGuitar NVSE 0x3100 to 0x35FF, the author of AnhNVSE 0x3600 to 0x36FF, Tale of Two Wastelands 0x3800 to 0x38FF, the author of kNVSE 0x3911 to 0x3960, SUP NVSE 0x3961 to 0x3A66, ShowOff NVSE 0x3C93 to 0x3D74, the author of lStewieAl's Tweaks 0x2132 to 0x213F, the Mod Configuration Menu 0x21C0 to 0x21C8.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Opcode_Base
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A compiled call of a function of one of these plugins holds an opcode outside its range.

**Asking for the extender and for plugins**

### C5

- claim: `GetNVSEVersion` takes nothing and returns an integer: the major version of the installed extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNVSEVersion
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C6

- claim: `GetNVSERevision` takes nothing and returns an integer: the revision number within that version.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNVSERevision
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C7

- claim: `GetNVSEBeta` takes nothing and returns an integer: the beta number, or 0 for a release that is not a beta.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNVSEBeta
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C8

- claim: A script that uses any feature newer than the installed extender does not run at all, so a version check only helps in a script that uses nothing else of the extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNVSEVersion
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script whose first line uses a newer feature still reaches its version check on an older extender.

### C9

- claim: `IsPluginInstalled` takes PluginName (string) and returns 1 when an extender plugin that registered under that name is loaded, else 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsPluginInstalled
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C10

- claim: The name is the one the plugin gives when it registers, which the extender writes to its log file nvse.log. It is not the name of the plugin's file.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsPluginInstalled
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with a plugin's DLL file name returns 1.

### C11

- claim: `GetPluginVersion` takes PluginName (string) and returns the version number the plugin registered, or -1 when no plugin of that name is loaded.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPluginVersion
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call for a name that is not loaded returns 0.

### C12

- claim: Nearly every plugin reports a whole number. The convention for a version written with two decimals is that number times 100: version 1.80 of ShowOff reports 180.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPluginVersion
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: ShowOff version 1.80 reports 1.8.

### C13

- claim: JIP LN NVSE alone reports a number with a fraction: version 57.30 reports 57.30.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPluginVersion
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: JIP LN NVSE version 57.30 reports 5730.

### C14

- claim: Documented plugin names that mods test for: `JIP NVSE Plugin` (JIP LN NVSE), `JohnnyGuitarNVSE`, `ShowOffNVSE Plugin`, `kNVSE`, `lStewieAl's Tweaks`, `MCM Extensions` (the Mod Configuration Menu), `AnhNVSE`, `SUP NVSE Plugin`, `UI Organizer Plugin`, `Extensions for NVSE` (NX), `pn_nvse` (Project Nevada), `yUI`, `NVTF`, `NVAC - New Vegas Anti Crash`, `MLF` (Mod Limit Fix).
- tag: documented
- source: https://geckwiki.com/index.php?title=IsPluginInstalled
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: One of these plugins registers under a name that differs from the one listed, in letters or in spacing.

### C15

- claim: Further documented names: `AimTransitionFix`, `ARESPlugin`, `Book Menu Restored`, `Charisma Overhaul`, `ClimateControl`, `Console Clipboard`, `Controller Support`, `CobbCrashLogger`, `CUM`, `FogCulling`, `GAAARY`, `hNVSE`, `HeightRandomizer`, `HighResLocalMaps`, `HighResBloom`, `HDPipboy`, `HighResWaterDepth`, `hot_reload`, `Improved Console`, `Improved Lighting Shaders for FNV`, `RWO Plugin`, `MyFirstPlugin` (the kNVSE JSON generator), `Manual Reload`, `MoonlightNVSE`, `EnhancedCamera`, `NewVegasReloaded`, `sr_New_Vegas_Stutter_Remover`, `NO TAGS REDONE`, `OneTweak`, `PipBoyShadingFix`, `Plugins+`, `FNVReShadeHelper`, `Hard Hardcore`, `ExteriorFogRemover`, `SUPDate Checker`, `PipBoyTweaks`, `yGTM`.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsPluginInstalled
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: One of these plugins registers under another name.

### C16

- claim: The page lists the name `ttw_nvse` beside a plugin called ROOGNVSE Plugin, not beside Tale of Two Wastelands.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsPluginInstalled
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The plugin that ships with Tale of Two Wastelands registers under a name other than ttw_nvse, and the ROOG plugin under that name.

### C17

- claim: The editor extension registers as `ZeGaryHax`, and the two query functions cannot be used for it.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsPluginInstalled
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: IsPluginInstalled with that name returns 1 in the game.

**Plugin files and the load order**

### C18

- claim: `IsModLoaded` takes modName (string), the file name of a plugin with its extension, and returns 1 when that plugin is active, else 0. It also answers for the game's official add-ons. It came from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsModLoaded
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C19

- claim: `GetModIndex` takes modName (string) and returns an integer: the place of that plugin in the load order.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetModIndex
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C20

- claim: In the original, `GetModIndex` returns 255 for a plugin that is not loaded.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetModIndex
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call for a file that is not in the load order returns 0 or -1 in the original.

### C21

- claim: `GetNumLoadedMods` takes nothing and returns the number of active plugins as an integer.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumLoadedMods
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C22

- claim: `GetNthModName` takes ModIndex (integer, not a hexadecimal text) and returns a string: the file name of the plugin at that place.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNthModName
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C23

- claim: `GetSourceModIndex` takes an optional base form, or is called on a reference, and returns the load-order place of the plugin the form comes from.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetSourceModIndex
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C24

- claim: `BuildRef` takes ModIndex (integer) and a second integer, the form's id without its load-order part, given in decimal or in the 0x form, and returns the form or reference with that id in that plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=BuildRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: BuildRef with a plugin's index and a local id returns a form of another plugin.

### C25

- claim: `BuildRef` lets a script reach forms of a plugin it does not name as a master. It does no checking: an id that names nothing, or something of another kind, yields a value that crashes the original when it is used, so scripts are told to test the result for validity and kind first.
- tag: documented
- source: https://geckwiki.com/index.php?title=BuildRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Using the result of a BuildRef for an id that does not exist is harmless in the original.

### C26

- claim: The original editor evaluates every condition on a line joined with a logical and, so validity tests of a built reference had to be on separate lines; since version 6.0 an expression evaluated by the extender stops at the first false part.
- tag: documented
- source: https://geckwiki.com/index.php?title=BuildRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In version 6.0, the second part of a joined condition is still evaluated after the first is false.

**Compatibility notes**

### C27

- claim: The documented interface has one byte for the load-order place: 255 is both the highest place and the answer for a plugin that is not loaded. This engine has no limit of 255 plugins and 64-bit form ids (ADR 0049). `GetModIndex` returns the wide place here, and the value for a plugin that is not loaded has to stay 255 for scripts that compare with it; what a script sees for the plugin that really sits at place 255 is an open question below.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetModIndex
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that compares the result with 255 to detect a missing plugin takes a loaded plugin for missing.

### C28

- claim: `BuildRef` takes the wide place and the local id and returns a 64-bit id; a script that computes place times 16777216 plus local id by its own arithmetic gets the same value.
- tag: documented
- source: https://geckwiki.com/index.php?title=BuildRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: BuildRef and the script's own arithmetic give different ids for a plugin beyond place 255.

**Once-per-script flags**

### C29

- claim: `GetGameRestarted` takes nothing and returns 1 exactly once per script and per run of the game program, then 0. Loading a save again, or starting a new game in the same run, does not make it 1 again. It came from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetGameRestarted
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a reload in the same run, a script that already saw 1 sees 1 again.

### C30

- claim: The flag is kept per script, not per call site: a second call in the same script returns 0 even on the same frame. Any number of different scripts each get their own single 1.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetGameRestarted
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two calls in one script both return 1 on the first frame.

### C31

- claim: `GetGameLoaded` takes nothing and returns 1 exactly once per script after each load of a save, then 0. It is 1 again after a load from the main menu, a reload after death and a load from the pause menu.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetGameLoaded
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a load from the pause menu the function stays 0 for a script that saw 1 before.

### C32

- claim: `GetGameLoaded` does not become 1 when the console command that moves to a cell is used from the main menu after a game was already running.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetGameLoaded
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns 1 in that case.

**The extender's own settings**

### C33

- claim: The extender reads its settings from the file nvse_config.ini in the folder nvse under Data. A key that is absent has its default.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Config_Options
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The extender ignores a key in that file.

### C34

- claim: Section `Release`: `bWarnScriptErrors` (default 0) shows script errors as corner messages as well as in the console; `bAllowScriptsToCrash` (default 1) keeps a script running after a command failed or a reference was missing; `bNoSaveWarnings` (default 0) hides the warning that the co-save grew past a size limit; `AlternateUpdate3D` (default 0) changes the 3D refresh command so that it also works on the player.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Config_Options
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With bAllowScriptsToCrash at 1 a script stops at the first failing command.

### C35

- claim: Section `Release`, key `LogLevel` (default 3): how much goes to the log, from 1 errors only, 2 warnings, 3 messages, 4 verbose, to 5 debug. A value of 0 is read as 3.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Config_Options
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A value of 0 silences the log.

### C36

- claim: Section `Logging`: `EnableGameErrorLog` (default 0) writes the game's own errors to falloutnv_error.log and falloutnv_havok.log in the game folder; `bAppendErrorLogs` (default 0) keeps those files between sessions instead of clearing them.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Config_Options
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With EnableGameErrorLog at 1 no such files appear.

### C37

- claim: Section `Memory`: `DefaultHeapInitialAllocMB` (default 200, at most 500), which does nothing when a heap replacer plugin is installed, and `ScrapHeapSizeMB` (default 64, at most 128).
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Config_Options
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A value of 600 for the first key is used as 600.

### C38

- claim: Section `Fixes`: `DisableSCOFfixes` (default 0) switches the extender's fixes of the save-to-file console output off.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Config_Options
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The key is absent from the documented list.

### C39

- claim: Section `Tests`: `EnableRuntimeTests` (default 0, since version 6.2.7) runs the script test files in the folder nvse/unit_tests under Data.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Config_Options
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the key at 1, files in that folder are not run.

**Run-time errors**

### C40

- claim: The extender checks types when a script is compiled and reports what it can then; where a type cannot be known at that time the expression is accepted and may fail when it runs.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Error
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An expression that multiplies two array elements is refused at compile time.

### C41

- claim: A run-time error is written to the console and to nvse.log together with the form id of the script, the plugin file, the position in the compiled script and the command.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Error
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A run-time error leaves no line in nvse.log.

### C42

- claim: These are run-time errors: arithmetic on an array element that holds no number; reading an element of an array variable that was never assigned; reading a key that the array does not have; writing to a list-type array at an index above its length; using a function's number or form result where a string or array is needed; calling a function on an empty reference variable or on a base form where a reference is needed; dividing by zero.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Error
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: One of these cases runs without an error in the original.

### C43

- claim: An array variable that was never assigned holds the array id 0, so the variable itself tests false.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Error
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A fresh array variable tests true.

### C44

- claim: Writing to a key that does not exist creates the element, in every array kind except the list kind beyond its end.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Error
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Writing a new string key to a map-type array is an error.

### C45

- claim: The function `TestExpr` evaluates an expression, reports whether it failed, and keeps the error message from being shown.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Error
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An error inside TestExpr prints to the console.

## Open questions

- What GetModIndex returns in this engine for a plugin that really sits at place 255, and whether any mod depends on 255 meaning "not loaded" in arithmetic rather than in a comparison.
- The numbers GetNVSEVersion, GetNVSERevision and GetNVSEBeta return for the current extender (6.x), and the lowest values popular mods accept. The pages give only examples with version 4.
- The plugin name and version number the extender itself should report for the plugins this project rebuilds, per plugin and release; mods compare with thresholds that only their own scripts show (rung 2).
- The meaning of the fixes that DisableSCOFfixes switches off.
