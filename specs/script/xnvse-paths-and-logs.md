---
topic: xnvse-paths-and-logs
system: script
status: draft
---

# xNVSE script functions: model and icon paths, log files and debug mode

## Scope

The functions of the script extender that read or change the model, icon and texture path of a form, write text to a file in the game folder, and switch per-mod debug output. The plugin and load-order queries that the reference lists in the same family are in xnvse-identity-and-load-order; the INI functions are in xnvse-ini.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetBipedIconPath | https://geckwiki.com/index.php?title=GetBipedIconPath | 2026-11-21 |
| GECK Wiki, GetBipedModelPath | https://geckwiki.com/index.php?title=GetBipedModelPath | 2026-11-21 |
| GECK Wiki, GetConsoleOutputFileName | https://geckwiki.com/index.php?title=GetConsoleOutputFileName | 2026-11-21 |
| GECK Wiki, GetDebugMode | https://geckwiki.com/index.php?title=GetDebugMode | 2026-11-21 |
| GECK Wiki, GetFalloutDirectory | https://geckwiki.com/index.php?title=GetFalloutDirectory | 2026-11-21 |
| GECK Wiki, GetIconPath | https://geckwiki.com/index.php?title=GetIconPath | 2026-11-21 |
| GECK Wiki, GetModelPath | https://geckwiki.com/index.php?title=GetModelPath | 2026-11-21 |
| GECK Wiki, GetScopeModelPath | https://geckwiki.com/index.php?title=GetScopeModelPath | 2026-11-21 |
| GECK Wiki, GetTexturePath | https://geckwiki.com/index.php?title=GetTexturePath | 2026-11-21 |
| GECK Wiki, HasConsoleOutputFileName | https://geckwiki.com/index.php?title=HasConsoleOutputFileName | 2026-11-21 |
| GECK Wiki, PrintDebugF | https://geckwiki.com/index.php?title=PrintDebugF | 2026-11-21 |
| GECK Wiki, PrintF | https://geckwiki.com/index.php?title=PrintF | 2026-11-21 |
| GECK Wiki, SetBipedIconPathEx | https://geckwiki.com/index.php?title=SetBipedIconPathEx | 2026-11-21 |
| GECK Wiki, SetBipedModelPathEx | https://geckwiki.com/index.php?title=SetBipedModelPathEx | 2026-11-21 |
| GECK Wiki, SetDebugMode | https://geckwiki.com/index.php?title=SetDebugMode | 2026-11-21 |
| GECK Wiki, SetIconPath | https://geckwiki.com/index.php?title=SetIconPath | 2026-11-21 |
| GECK Wiki, SetIconPathEx | https://geckwiki.com/index.php?title=SetIconPathEx | 2026-11-21 |
| GECK Wiki, SetModelPath | https://geckwiki.com/index.php?title=SetModelPath | 2026-11-21 |
| GECK Wiki, SetModelPathEx | https://geckwiki.com/index.php?title=SetModelPathEx | 2026-11-21 |
| GECK Wiki, SetScopeModelPath | https://geckwiki.com/index.php?title=SetScopeModelPath | 2026-11-21 |
| GECK Wiki, SetTexturePath | https://geckwiki.com/index.php?title=SetTexturePath | 2026-11-21 |
| GECK Wiki, SetBipedModelPathAlt | https://geckwiki.com/index.php?title=SetBipedModelPathAlt | 2026-11-21 |
| GECK Wiki, SetBipedIconPathAlt | https://geckwiki.com/index.php?title=SetBipedIconPathAlt | 2026-11-21 |
| GECK Wiki, PrintDebug | https://geckwiki.com/index.php?title=PrintDebug | 2026-11-21 |

## Claims

**Reading paths**

### C1

- claim: `GetModelPath` takes an optional form, Object, or is called on a reference, and returns a string: the path of the form's model file. The path is relative to the meshes folder, as in the page's example, and uses backslashes.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetModelPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The result starts with the name of the data folder or of the meshes folder.

### C2

- claim: `GetIconPath` takes an optional form, or is called on a reference, and returns a string: the path of the form's icon texture, which starts at the folder of interface textures.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetIconPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C3

- claim: `GetTexturePath` takes an optional form, or is called on a reference, and returns the texture path. It gives what `GetIconPath` gives and also works for kinds of form that `GetIconPath` does not cover, such as skills and classes.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetTexturePath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For an item with an icon, the two functions return different strings.

### C4

- claim: `GetBipedModelPath` takes BipedPathCode (integer) and an optional form, or is called on a reference, and returns the path of one of the four models of a wearable form.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBipedModelPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C5

- claim: `GetBipedIconPath` takes BipedPathCode (integer) and an optional form, or is called on a reference, and returns the path of one of the icons of a wearable form.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBipedIconPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C6

- claim: BipedPathCode is 0 for the male worn path, 1 for the female worn path, 2 for the male ground path and 3 for the female ground path.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBipedModelPath
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetBipedIconPath (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Code 1 returns the male path of a form whose two paths differ.

### C7

- claim: `GetScopeModelPath` takes a weapon form and returns a string: the path of the weapon's scope model.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetScopeModelPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

**Changing paths**

### C8

- claim: `SetModelPath` takes NewPath (string) and an optional base form, or is called on a reference, whose base form is then used. It sets the model path of the base form and returns 1 on success and 0 on failure.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetModelPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C9

- claim: The new path is relative to the meshes folder under Data. The change is not kept in the save. A model already loaded keeps showing until it is loaded again, for instance by a function that rebuilds the reference's 3D.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetModelPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a save and a load in a fresh session, the form still has the path a script gave it.

### C10

- claim: `SetModelPath` was once removed in favour of `SetModelPathEx` and came back in version 6.3.6, from which on it returns the success value.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetModelPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls SetModelPath compiles on version 6.3.5.

### C11

- claim: `SetModelPathEx` takes NewPath as a format string with its arguments and then an optional base form held in a reference variable, or is called on a reference. It returns nothing. It is deprecated.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetModelPathEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C12

- claim: `SetModelPathEx` is faulty in the original extender and is kept unchanged because mods depend on it. Only the form called on a reference works as expected.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetModelPathEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call that passes a base form in a variable after a plain path changes that form's model in the original.

### C13

- claim: In the original, a base form given by its editor id after the path does not compile; a base form in a variable compiles only after a format string that uses all 20 format arguments, and the short form that compiles without them has no effect.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetModelPathEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with a plain path and an editor id compiles in the original editor.

### C14

- claim: `SetTexturePath` takes NewPath (string) and an optional form, or is called on a reference, and sets the form's texture path. It returns nothing. It covers more kinds of form than `SetIconPath`.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetTexturePath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C15

- claim: `SetIconPath` takes NewPath (string) and an optional form, or is called on a reference, and sets the icon path. It is deprecated.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetIconPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C16

- claim: `SetIconPathEx` takes NewPath as a format string with its arguments, then a form. It is deprecated; the page points to `SetTexturePath`.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetIconPathEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C17

- claim: `SetBipedModelPathEx` takes NewPath as a format string with its arguments, then BipedPathCode (integer) and an optional form, or is called on a reference. It is deprecated and reported as not working; the page points to a function named `SetBipedModelPathAlt`. A call without any format argument does not compile.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetBipedModelPathEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with a plain path and no format argument compiles in the original editor.

### C18

- claim: `SetBipedIconPathEx` takes NewPath as a format string with its arguments, then BipedPathCode (integer) and an optional form, or is called on a reference. It is deprecated and reported as not working; the page points to `SetBipedIconPathAlt`.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetBipedIconPathEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C19

- claim: `SetBipedModelPathAlt` is a function of JIP LN NVSE, not of the extender. It takes an armour form, modelSlot (integer, 0 to 3, numbered like BipedPathCode) and filePath as a format string with up to 20 arguments, and sets that model path, relative to the meshes folder.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetBipedModelPathAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Slot 1 changes the male worn model.

### C20

- claim: `SetBipedIconPathAlt` is a function of JohnnyGuitar NVSE. It takes NewPath (string), isFemale (integer) and a form, and sets the male or the female icon path of a wearable form.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetBipedIconPathAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With isFemale 0 the female icon path changes.

### C21

- claim: The example on the page of `SetBipedIconPathEx` passes no format argument after the path, which the page of `SetBipedModelPathEx` says does not compile for that function. The two pages do not settle whether the icon function compiles that way.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetBipedIconPathEx
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetBipedModelPathEx (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The icon function and the model function both refuse, or both accept, a call without a format argument.

### C22

- claim: `SetScopeModelPath` takes ModelPath (string) and a weapon form and sets the weapon's scope model path. It returns nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetScopeModelPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

**Files in the game folder**

### C23

- claim: `GetFalloutDirectory` takes nothing and returns a string: the full path of the game's root folder, ending in a separator.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFalloutDirectory
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The result lacks the final separator.

### C24

- claim: `PrintF` takes OutputFileName (string) and OutputText (string) and writes the text to that file in the game's root folder. An existing file is added to; a missing file is created. It returns nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=PrintF
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A second call with the same file name leaves only the second text in the file.

### C25

- claim: `PrintDebugF` (short form `PrintDF`) takes the same two strings and writes only when debug mode is on for the calling script's mod.
- tag: documented
- source: https://geckwiki.com/index.php?title=PrintDebugF
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C26

- claim: `PrintDebug` (short form `PrintD`) takes one string expression and prints it to the console only when debug mode is on for the calling script's mod.
- tag: documented
- source: https://geckwiki.com/index.php?title=PrintDebug
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With debug mode off for the mod, the text appears in the console.

### C27

- claim: `HasConsoleOutputFileName` (short form `HasCOF`) takes nothing and returns 1 while console output is being copied to a file.
- tag: documented
- source: https://geckwiki.com/index.php?title=HasConsoleOutputFileName
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C28

- claim: `GetConsoleOutputFileName` (short form `GetCOF`) takes nothing and returns the name of that file, or an empty string when there is none.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetConsoleOutputFileName
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With no output file set, the function returns a string that is not empty.

**Debug mode**

### C29

- claim: `SetDebugMode` (short form `DBMode`) takes bEnableDebugMessages (integer) and an optional modIndex (integer) and switches debug output on or off for every script of one mod. In a script the mod is the calling script's own; in the console the mod is named by its load-order place in decimal.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetDebugMode
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C30

- claim: `GetDebugMode` (short form `GetDBMode`) takes an optional modIndex (integer) and returns whether debug mode is on for that mod, or for the calling script's mod when the argument is left out.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDebugMode
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After SetDebugMode 1 in one mod's script, GetDebugMode in another mod's script returns 1.

**Compatibility notes**

### C31

- claim: The debug switch is kept per load-order place and the console form takes that place as a number. The documented interface assumes fewer than 255 plugins. Here the place may be larger (ADR 0049), and the function takes the wide place.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetDebugMode
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A mod at a place above 255 cannot have its debug mode switched from the console.

### C32

- claim: The documented result of GetFalloutDirectory is a Windows path with a drive letter and backslashes, and scripts join file names onto it. A rebuild on another platform has to return a string that such joined paths still resolve from, and has to keep PrintF inside the game folder.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFalloutDirectory
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=PrintF (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that appends a file name to the result and passes it to a file function reaches no file here.

## Open questions

- Whether PrintF accepts a file name with folders or with steps upward, and whether the original confines it to the game folder.
- Whether PrintF ends each text with a line end.
- Whether debug mode is saved, or is off again after a restart.
- Which function starts and stops the copying of console output to a file; the two query pages link it without naming it in their text.
- The opcodes of these functions. The reference pages state none.
