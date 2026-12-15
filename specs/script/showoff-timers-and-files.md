---
topic: showoff-timers-and-files
system: script
status: draft
---

# ShowOff xNVSE script functions: auxiliary timers, cached INI files, JSON files and folders

## Scope

The functions of the ShowOff plugin that run named countdown timers on forms, read and write INI files through a copy held in memory, read and write JSON files, and create folders. The concept pages on auxiliary timers and on cached file functions are not in the archive; the claims come from the function pages.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, AuxTimerStart | https://geckwiki.com/index.php?title=AuxTimerStart | 2026-11-21 |
| GECK Wiki, SetOnAuxTimerStopHandler | https://geckwiki.com/index.php?title=SetOnAuxTimerStopHandler | 2026-11-21 |
| GECK Wiki, AuxTimerStop | https://geckwiki.com/index.php?title=AuxTimerStop | 2026-11-21 |
| GECK Wiki, AuxTimerPaused | https://geckwiki.com/index.php?title=AuxTimerPaused | 2026-11-21 |
| GECK Wiki, AuxTimerTimeLeft | https://geckwiki.com/index.php?title=AuxTimerTimeLeft | 2026-11-21 |
| GECK Wiki, AuxTimerTimeToCountdown | https://geckwiki.com/index.php?title=AuxTimerTimeToCountdown | 2026-11-21 |
| GECK Wiki, AuxTimerTimeElapsed | https://geckwiki.com/index.php?title=AuxTimerTimeElapsed | 2026-11-21 |
| GECK Wiki, SetOnAuxTimerStartHandler | https://geckwiki.com/index.php?title=SetOnAuxTimerStartHandler | 2026-11-21 |
| GECK Wiki, SetOnAuxTimerUpdateHandler | https://geckwiki.com/index.php?title=SetOnAuxTimerUpdateHandler | 2026-11-21 |
| GECK Wiki, GetINIFloatOrDefault Cached | https://geckwiki.com/index.php?title=GetINIFloatOrDefault_Cached | 2026-11-21 |
| GECK Wiki, SetINIValue Cached | https://geckwiki.com/index.php?title=SetINIValue_Cached | 2026-11-21 |
| GECK Wiki, GetINIStringOrDefault Cached | https://geckwiki.com/index.php?title=GetINIStringOrDefault_Cached | 2026-11-21 |
| GECK Wiki, GetINIFloatOrCreate Cached | https://geckwiki.com/index.php?title=GetINIFloatOrCreate_Cached | 2026-11-21 |
| GECK Wiki, GetINIStringOrCreate Cached | https://geckwiki.com/index.php?title=GetINIStringOrCreate_Cached | 2026-11-21 |
| GECK Wiki, HasINISetting Cached | https://geckwiki.com/index.php?title=HasINISetting_Cached | 2026-11-21 |
| GECK Wiki, SetINIInteger Cached | https://geckwiki.com/index.php?title=SetINIInteger_Cached | 2026-11-21 |
| GECK Wiki, SaveCachedIniFile | https://geckwiki.com/index.php?title=SaveCachedIniFile | 2026-11-21 |
| GECK Wiki, ReloadIniCache | https://geckwiki.com/index.php?title=ReloadIniCache | 2026-11-21 |
| GECK Wiki, ClearFileCacheShowOff | https://geckwiki.com/index.php?title=ClearFileCacheShowOff | 2026-11-21 |
| GECK Wiki, ModNumericINISetting | https://geckwiki.com/index.php?title=ModNumericINISetting | 2026-11-21 |
| GECK Wiki, ReadFromJSON | https://geckwiki.com/index.php?title=ReadFromJSON | 2026-11-21 |
| GECK Wiki, WriteToJSON | https://geckwiki.com/index.php?title=WriteToJSON | 2026-11-21 |
| GECK Wiki, CreateFolder | https://geckwiki.com/index.php?title=CreateFolder | 2026-11-21 |

## Claims

**Auxiliary timers**

### C1

- claim: An auxiliary timer has a name and an owner form. The owner is the reference the function is called on, or the form given as last argument; with neither, the owner is the player. This differs from the auxiliary variables of JIP LN, which need an owner.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxTimerStart
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A timer started with no owner cannot be found again on the player.

### C2

- claim: `AuxTimerStart` takes timerName (string), an optional timeToCountdown (float, default -1), optional flags (integer, default 7) and the optional owner form, and returns 1 on success. It makes the timer and starts the countdown. For a timer that exists it starts the countdown again and lifts a pause.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxTimerStart
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A second call on a paused timer leaves it paused.

### C3

- claim: The flags are a mask: 1 runs while a menu is open; 2 runs in normal play; 4 counts in seconds, and without it in frames; 8 removes the timer on a load and on return to the main menu, for temporary timers only; 16 restarts by itself; 32 paused; 64 ignores the global time multiplier while a menu is open; 128 does not run while the game is paused (main menu, pause menu, console); 256 fires the update event, from version 1.65; 512 ignores the turbo slow-motion effect, from version 1.80; 1024 ignores the global time multiplier in normal play, from version 1.80. The values 64, 512 and 1024 matter for timers that count in seconds only.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxTimerStart
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A timer started with flags 2 counts down while a menu is open.

### C4

- claim: A timer with default flags follows the global time multiplier and is slowed by the turbo effect, which slows the world and not the player. The value 512 has an effect only while the time multiplier is not ignored.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxTimerStart
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A default timer of 5 seconds ends after 5 real seconds while the time multiplier is 0.5.

### C5

- claim: When the countdown ends, the stop event fires. After that the timer is deleted, unless it restarts by itself; then it starts again and the start event fires. When the owner form stops being valid during the countdown, the timer is deleted without a stop event.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxTimerStart
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetOnAuxTimerStopHandler (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A timer without flag 16 can still be queried after it ran out.

### C6

- claim: The examples of the start function show the class of a timer in its name, as for auxiliary variables: a plain name gives a permanent and private timer, and a name that begins with an asterisk and an underscore gives a temporary and public one. The pages do not say which of the two characters stands for which property.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxTimerStart
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A timer with a plain name is gone after saving and loading.

### C7

- claim: `AuxTimerStop`, alias `AuxTimerErase`, takes timerName, an optional flag fireEvent (default off) and the optional owner form. It stops the timer and deletes it, and returns 1, or 0 when there was no such timer. The stop event fires only with the flag set.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxTimerStop
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A stop without the flag runs the stop handler.

### C8

- claim: `AuxTimerPaused` takes timerName, an optional setPaused (integer, default -1) and the optional owner form. It returns 1 when the timer is paused, 0 when not, and -1 when it does not exist. When setPaused is given, the pause state is then set to it; the result is the state before the change.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxTimerPaused
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call that pauses a running timer returns 1.

### C9

- claim: `AuxTimerTimeLeft` takes timerName and the optional owner form and returns the time until the timer ends by itself. `AuxTimerTimeToCountdown` takes the same and returns the full time the timer was started with. Both return -1 when the timer does not exist or has been stopped.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxTimerTimeLeft
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=AuxTimerTimeToCountdown (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a stopped timer either call returns 0.

### C10

- claim: `AuxTimerTimeElapsed` takes timerName, an optional integer that is not used, and the optional owner form. It returns the time since the timer started, not counting time spent paused, or -1 when the timer does not exist or has been stopped.
- tag: documented
- source: https://geckwiki.com/index.php?title=AuxTimerTimeElapsed
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The result grows while the timer is paused.

### C11

- claim: `SetOnAuxTimerStartHandler` (alias `SetOnTimerStartHandler`) and `SetOnAuxTimerStopHandler` (alias `SetOnTimerStopHandler`) take setORremove (1 adds, 0 removes), handlerScript (a user-defined function), timerName and an optional owner form, the player when absent. Note that the flag comes before the script here, the reverse of the JIP LN handlers. The handler is called with the timer name and the owner form when that timer starts or restarts, or stops.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnAuxTimerStartHandler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetOnAuxTimerStopHandler (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler receives the remaining time as its first argument.

### C12

- claim: `SetOnAuxTimerUpdateHandler`, alias `SetOnTimerUpdateHandler`, takes the same arguments. Its handler runs on every frame in which the timer runs, but only for a timer started with flag 256. It is called with the timer name, the owner form and the time since the last update: a difference in seconds, or always 1 for a timer that counts frames.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnAuxTimerUpdateHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler runs for a timer started with default flags.

### C13

- claim: The timer handlers are dropped when a save is loaded and when the game returns to the main menu. A mod sets them again after each load.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnAuxTimerStartHandler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetOnAuxTimerUpdateHandler (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler set before a load still runs after it.

**INI files through a copy in memory**

### C14

- claim: The cached INI functions work on a copy of the file held in memory. The first use of a file loads it into the copy. Reads come from the copy and writes go to the copy only; the file on disk changes when the copy is saved. The copy stays until it is cleared.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetINIFloatOrDefault_Cached
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetINIValue_Cached (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a cached write and no save, the file on disk shows the new value.

### C15

- claim: The file argument iniPath is optional. Files live in the config folder under Data, as for the INI functions of the Mod Configuration Menu. Without a file name, the name of the calling mod's plugin is used. The path may include sub-folders. The key is given as one string, section and key joined by a colon; a backslash or a slash also separates them.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetINIValue_Cached
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetINIFloatOrDefault_Cached (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with no file name uses a file named after the script.

### C16

- claim: A script line with a long literal path can exceed the compiler's limit on a line's compiled size; such a script compiles but does not work in the game. Passing the path in a string variable avoids it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetINIFloatOrDefault_Cached
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A long literal path in the call works in the game.

### C17

- claim: `GetINIFloatOrDefault_Cached` (alias `GetINIFloat_Cached`) and `GetINIStringOrDefault_Cached` (alias `GetINIString_Cached`) take sectionAndKey (string), an optional iniPath and an optional defaultValue (0, or an empty string). They return the key's value as a float or a string, or the default when the key is not found.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetINIFloatOrDefault_Cached
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetINIStringOrDefault_Cached (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a missing key the float function returns -1 with no default given.

### C18

- claim: `GetINIFloatOrCreate_Cached` (alias `GetINIFltOrCreateC`) and `GetINIStringOrCreate_Cached` (alias `GetINIStrOrCreateC`) take sectionAndKey, an optional iniPath, an optional createValue (0, or an empty string) and an optional comment (string). They return the key's value; when the key is not found they return createValue and also write it into the copy, with the comment, when not empty, on the line above the new key.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetINIFloatOrCreate_Cached
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetINIStringOrCreate_Cached (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call for a missing key, `HasINISetting_Cached` returns 0 for it.

### C19

- claim: The page of the string variant shows the float variant's name in its syntax line. This is taken as a slip of the page; the title, the alias and the result type are those of the string variant.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetINIStringOrCreate_Cached
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The extender accepts only the name in the syntax line.

### C20

- claim: `HasINISetting_Cached`, alias `HasINISettingC`, takes sectionAndKey and an optional iniPath and returns 1 when the key exists, 0 when not.
- tag: documented
- source: https://geckwiki.com/index.php?title=HasINISetting_Cached
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns 1 for a key that is absent.

### C21

- claim: `SetINIValue_Cached` (alias `SetINIValC`) takes sectionAndKey, newValue (a string or a number), an optional iniPath and an optional comment. `SetINIInteger_Cached` (alias `SetINIIntC`) takes the same with an integer value. Each sets the key in the copy and returns 1 when the key existed and was changed, 2 when it was added, -1 on an error. A comment is written above a key that is added.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetINIValue_Cached
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetINIInteger_Cached (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Setting a key that already exists returns 2.

### C22

- claim: `SaveCachedIniFile`, alias `SaveCachedIni`, takes an optional iniPath, writes the copy out to the file and returns 1 on success. The file is rebuilt whole, so a mod calls it once after a run of changes. Writing a file that does not exist creates it, and the folders on its path.
- tag: documented
- source: https://geckwiki.com/index.php?title=SaveCachedIniFile
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call the file on disk lacks a key set in the copy.

### C23

- claim: `ReloadIniCache` takes an optional iniPath and loads the file again into an existing copy; unsaved changes in the copy are lost. It returns 1 on success.
- tag: documented
- source: https://geckwiki.com/index.php?title=ReloadIniCache
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call a value set in the copy and not saved is still returned.

### C24

- claim: `ClearFileCacheShowOff`, alias `CloseFileSO`, takes filePath (string) and toClearType (integer: 0 an INI copy, 1 a JSON copy). It frees the copy of that file and returns 1 when a copy was found, 0 when not.
- tag: documented
- source: https://geckwiki.com/index.php?title=ClearFileCacheShowOff
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns 1 for a file that was never loaded.

### C25

- claim: `ModNumericINISetting` takes settingName (string) and valueModifier (float). It adds the number to a numeric setting of the game's own INI files, named in the form the extender's function for numeric INI settings uses. It returns 1 on success and 0 on failure, for example when the setting is not found.
- tag: documented
- source: https://geckwiki.com/index.php?title=ModNumericINISetting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns 1 for a setting name that does not exist.

**JSON files and folders**

### C26

- claim: `ReadFromJSON` takes filepath (string, relative to the game's installation folder) and three optional arguments: jsonPointer (string, default empty), parserMode (integer, default 0) and useCache (flag, default off). It parses the file and returns the value the pointer selects, converted to a script value. An empty pointer selects the whole document. The pointer follows the standard JSON Pointer syntax. It works in scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=ReadFromJSON
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With an empty pointer the call returns only the first member of the document.

### C27

- claim: Parser modes: 0 standard JSON, 1 the extended JSON dialect named JAXN, 2 the configuration dialect named TaoConfig.
- tag: documented
- source: https://geckwiki.com/index.php?title=ReadFromJSON
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Mode 0 accepts a file with comments.

### C28

- claim: Conversion: a JSON string becomes a string; a number or a boolean becomes a float; null becomes the extender's null array value; an object becomes a string-keyed array. A JSON array becomes an array, which is the natural reading; the part of the page that shows it was not read in full.
- tag: documented
- source: https://geckwiki.com/index.php?title=ReadFromJSON
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A JSON boolean true is returned as a string.

### C29

- claim: A JSON string that begins with an at sign is read as a form: the at sign, the plugin file name, a colon, and the form id in hexadecimal without the load order part. Leading zeros may be left out.
- tag: documented
- source: https://geckwiki.com/index.php?title=ReadFromJSON
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A string in that form is returned as a plain string.

### C30

- claim: With useCache set, the parsed document stays in memory for the rest of the session, so later calls skip parsing. It is freed with `ClearFileCacheShowOff` and type 1.
- tag: documented
- source: https://geckwiki.com/index.php?title=ReadFromJSON
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=WriteToJSON (saved 2026-11-21), https://geckwiki.com/index.php?title=ClearFileCacheShowOff (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the cache on, a later read shows a change made to the file on disk by another program.

### C31

- claim: `WriteToJSON` takes toWrite (any script value), filepath (string) and five optional arguments: jsonPointer (default empty), parserMode (default 0), useCache (default off), saveFile (default on) and compactFormatting (default off). It converts the value to JSON and returns 1 on success. With an empty pointer the value becomes the whole document. When the file already holds valid JSON for the chosen parser, the value replaces only the part the pointer selects. With saveFile off the change stays in the cached copy and the file is not written.
- tag: documented
- source: https://geckwiki.com/index.php?title=WriteToJSON
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A write with a pointer to one member of an existing file removes the other members.

### C32

- claim: `CreateFolder`, alias `CreateDirectory`, takes folderPath (string, relative to the game's installation folder), creates that folder and returns 1 on success.
- tag: documented
- source: https://geckwiki.com/index.php?title=CreateFolder
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The folder is created under Data.

**Compatibility note**

### C33

- claim: Compatibility note: the form notation in JSON files names a plugin file and a form id without the load order part, so it does not depend on the 255-plugin limit of the original and carries over unchanged to an engine with 64-bit form ids. The length of the hexadecimal part the original accepts is not documented.
- tag: documented
- source: https://geckwiki.com/index.php?title=ReadFromJSON
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The original refuses a form string whose hexadecimal part has more than six digits.

## Open questions

- Which character of a timer name marks temporary and which marks public.
- Whether timeToCountdown of -1 means a timer that never ends.
- Whether a cached INI copy is shared between mods that name the same file.
- What `WriteToJSON` does when the file exists and does not parse.
- The opcodes of these functions. The reference pages state none.
