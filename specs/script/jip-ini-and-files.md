---
topic: jip-ini-and-files
system: script
status: draft
---

# JIP LN NVSE script functions: settings files of mods, folders, text files and plugins

## Scope

The functions of the JIP LN plugin that read and write INI files of mods, list files and folders, read and write text files and arrays in files, and ask about plugins and the forms in them. The game's own INI settings are in xnvse-ini; the settings functions of the Mod Configuration Menu plugin are in the mcm specs.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetINIFloat | https://geckwiki.com/index.php?title=GetINIFloat | 2026-11-21 |
| GECK Wiki, GetINIString | https://geckwiki.com/index.php?title=GetINIString | 2026-11-21 |
| GECK Wiki, SetINIFloat | https://geckwiki.com/index.php?title=SetINIFloat | 2026-11-21 |
| GECK Wiki, SetINISection | https://geckwiki.com/index.php?title=SetINISection | 2026-11-21 |
| GECK Wiki, SetINIString | https://geckwiki.com/index.php?title=SetINIString | 2026-11-21 |
| GECK Wiki, GetINISection | https://geckwiki.com/index.php?title=GetINISection | 2026-11-21 |
| GECK Wiki, GetINISectionNames | https://geckwiki.com/index.php?title=GetINISectionNames | 2026-11-21 |
| GECK Wiki, RemoveINIKey | https://geckwiki.com/index.php?title=RemoveINIKey | 2026-11-21 |
| GECK Wiki, RemoveINISection | https://geckwiki.com/index.php?title=RemoveINISection | 2026-11-21 |
| GECK Wiki, GetFilesInFolder | https://geckwiki.com/index.php?title=GetFilesInFolder | 2026-11-21 |
| GECK Wiki, GetFoldersInFolder | https://geckwiki.com/index.php?title=GetFoldersInFolder | 2026-11-21 |
| GECK Wiki, FileExists | https://geckwiki.com/index.php?title=FileExists | 2026-11-21 |
| GECK Wiki, ReadStringFromFile | https://geckwiki.com/index.php?title=ReadStringFromFile | 2026-11-21 |
| GECK Wiki, WriteStringToFile | https://geckwiki.com/index.php?title=WriteStringToFile | 2026-11-21 |
| GECK Wiki, ReadArrayFromFile | https://geckwiki.com/index.php?title=ReadArrayFromFile | 2026-11-21 |
| GECK Wiki, WriteArrayToFile | https://geckwiki.com/index.php?title=WriteArrayToFile | 2026-11-21 |
| GECK Wiki, ModLogPrint | https://geckwiki.com/index.php?title=ModLogPrint | 2026-11-21 |
| GECK Wiki, GetModName | https://geckwiki.com/index.php?title=GetModName | 2026-11-21 |
| GECK Wiki, GetSelfModIndex | https://geckwiki.com/index.php?title=GetSelfModIndex | 2026-11-21 |
| GECK Wiki, ValidateModIndex | https://geckwiki.com/index.php?title=ValidateModIndex | 2026-11-21 |
| GECK Wiki, GetLoadOrderChanged | https://geckwiki.com/index.php?title=GetLoadOrderChanged | 2026-11-21 |
| GECK Wiki, GetFormFromMod | https://geckwiki.com/index.php?title=GetFormFromMod | 2026-11-21 |
| GECK Wiki, GetFormMods | https://geckwiki.com/index.php?title=GetFormMods | 2026-11-21 |
| GECK Wiki, IsFormOverridden | https://geckwiki.com/index.php?title=IsFormOverridden | 2026-11-21 |
| GECK Wiki, GetPluginHeaderVersion | https://geckwiki.com/index.php?title=GetPluginHeaderVersion | 2026-11-21 |
| GECK Wiki, RefToString | https://geckwiki.com/index.php?title=RefToString | 2026-11-21 |
| GECK Wiki, StringToRef | https://geckwiki.com/index.php?title=StringToRef | 2026-11-21 |

## Claims

**Settings files of mods**

### C1

- claim: The INI functions of this family work on files under the Config folder inside the Data folder, the same place the Mod Configuration Menu's settings functions use. A file name may include sub-folders. The file name is the last argument and is optional: without it the name of the plugin that owns the calling script is used.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetINIFloat
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetINIString (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call without a file name from a script of plugin A reads a file named after plugin B.

### C2

- claim: A setting is named by one string that holds the section and the key with a colon between them, section first. A backslash or a forward slash may stand in place of the colon. Note the order: the extender's functions for the game's own INI files put the setting first and the section second.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetINIString
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetINIFloat (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A key string with the key first and the section second finds the value.

### C3

- claim: A file name may be given without the ini ending; the page says this has held since version 41.10 of the plugin. Forward and backward slashes are both accepted in the file path.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetINISection
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with a name that lacks the ending creates a file without the ending.

### C4

- claim: Writing to a file that does not exist creates it, together with any folders of its path that are missing.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetINIFloat
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetINIString (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a write to a path with a new sub-folder, no file exists there.

### C5

- claim: `GetINIFloat` takes keystring (string) and the optional filename (string) and returns the key's value as a float. The reference credits this family to the Lutana plugin, whose functions JIP LN carries.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetINIFloat
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a key whose value is 3 the call returns another number.

### C6

- claim: `GetINIString` takes keystring and the optional filename and returns the key's value as a string.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetINIString
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a key with a text value the call returns a number.

### C7

- claim: `SetINIFloat` takes keystring, value (float) and the optional filename; `SetINIString` takes keystring, value (string) and the optional filename. Each writes the value under the key, adding section and key when they are missing.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetINIFloat
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetINIString (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetINIFloat` with 2.5, `GetINIFloat` for the same key returns another number.

### C8

- claim: `GetINISection` takes section (string), the optional filename and an optional flag getNumeric. It returns a string-keyed array with one element per key of the section: the key's name as key and its value as value. Values are strings unless getNumeric is set, then floats. The section is read through a buffer of 64 thousand characters.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetINISection
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With getNumeric unset a value that looks like a number comes back as a number.

### C9

- claim: `SetINISection` takes section (string), a string-keyed array and the optional filename, and writes every element of the array as a key with its value into the section.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetINISection
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call a key of the array is missing from the file.

### C10

- claim: `GetINISectionNames` takes the optional filename and returns an array of the names of all sections in the file, read through a buffer of 64 thousand characters.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetINISectionNames
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a file with two sections the array has another size.

### C11

- claim: `RemoveINIKey` takes keystring and the optional filename and deletes that key. `RemoveINISection` takes section and the optional filename and deletes the whole section.
- tag: documented
- source: https://geckwiki.com/index.php?title=RemoveINIKey
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=RemoveINISection (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `RemoveINIKey` the key is still listed by `GetINISection`.

### C12

- claim: A file name with a sub-folder, written as a literal in a script line, may exceed what the original script compiler accepts in one line; the script then compiles but fails when run. Passing the name in a string variable avoids it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetINIFloat
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetINIFloat (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A line with a long literal path compiles and works in the original.
- engine: do not reproduce: the fixed behaviour is the target

### C13

- claim: Reading many settings one by one with these functions is slow, since each call goes to the file. The pages point to cached readers of another plugin for use during play.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetINIFloat
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Timing a hundred reads shows no file access after the first.

**Folders and files**

### C14

- claim: `GetFilesInFolder`, short form `GetFiles`, takes folderpath (string, relative to the Data folder) and an optional filter (string, with wildcards) and returns an array of the file names in that folder, each with its extension. An empty folder path means the Data folder itself.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFilesInFolder
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The names in the result lack their extensions.

### C15

- claim: `GetFoldersInFolder`, short form `GetFolders`, takes folderpath (string, relative to the Data folder) and an optional filter with wildcards and returns an array of the names of the folders inside it. An empty path means the Data folder itself.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFoldersInFolder
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The result lists files as well.

### C16

- claim: `FileExists` takes filePath (string, relative to the Data folder) and an optional flag isFolder. It returns 1 when the file exists as a loose file, 2 when it exists only inside an archive, and 0 when it does not exist. With the flag it looks for a folder; folders inside archives are not seen and give 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=FileExists
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a file that is only in an archive the call returns 1.

### C17

- claim: `ReadStringFromFile` takes filePath (string, relative to the game's installation folder, not to Data), and two optional integers, startAtLine and lineCount. It returns the file's text as a string: from the first line or from the given line, the whole rest or the given number of lines. At most 16384 characters of a file are read; what lies beyond is never returned, whichever lines are asked for.
- tag: documented
- source: https://geckwiki.com/index.php?title=ReadStringFromFile
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A line that starts after character 20000 of a file can be read by giving its line number.

### C18

- claim: `WriteStringToFile` takes filePath (string, relative to the installation folder), append (flag), a format string and up to 20 values, and returns 1 on success. It writes the formatted string to the file, creating the file when missing. With append set the text goes at the end; otherwise everything in the file is replaced.
- tag: documented
- source: https://geckwiki.com/index.php?title=WriteStringToFile
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With append 0 the old content remains in front of the new text.

### C19

- claim: `ReadArrayFromFile` takes filePath (string) and an optional flag transpose and returns an array made from a text file. Values on a line are separated by one or more tab characters. A value is a number unless it is marked: a dollar sign in front marks a string, and an at sign marks a form, written as the plugin's file name, a colon and the six-digit local form id.
- tag: documented
- source: https://geckwiki.com/index.php?title=ReadArrayFromFile
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A value written with a dollar sign in front comes back as a number.

### C20

- claim: A file of one line gives a plain list array. A file of several lines gives an array of arrays. Without transpose the first index selects the column and the second the row; with transpose the first index selects the row.
- tag: documented
- source: https://geckwiki.com/index.php?title=ReadArrayFromFile
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a file of two lines with three values each, the outer array has size 2 without transpose.

### C21

- claim: `WriteArrayToFile` takes filePath (string, relative to the installation folder), append (flag), an array and an optional flag transpose, and returns 1 on success. It writes the array's values in the layout `ReadArrayFromFile` reads; keys are not written. For an array of arrays each inner array becomes a column, or a row when transpose is set. The file is created when missing; append decides between adding and replacing.
- tag: documented
- source: https://geckwiki.com/index.php?title=WriteArrayToFile
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An array written and read back with the same transpose value differs from the original.

### C22

- claim: `ModLogPrint` takes indent (integer), a format string and up to 20 values, and adds the formatted text as a new line to a log file of the plugin that owns the calling script. The file lies in a folder named Mod Logs in the game's installation folder and is named after the plugin's file name with a log ending added. It is created when missing; indent sets how far the line is indented.
- tag: documented
- source: https://geckwiki.com/index.php?title=ModLogPrint
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call from a script of one plugin writes into the log of another.

**Plugins and forms**

### C23

- claim: `GetModName` takes index (integer) and an optional flag keepext and returns the file name of the plugin at that load-order place, without its extension unless the flag is 1.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetModName
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For place 0 with the flag the result lacks an extension.

### C24

- claim: `GetSelfModIndex` takes nothing and returns the load-order place of the plugin that owns the calling script.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetSelfModIndex
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns the place of the plugin loaded last.

### C25

- claim: `ValidateModIndex` takes modIndex (integer), a load-order place a script stored in an earlier session, and returns the place the same plugin has now, or -1 when it cannot be resolved, for instance because the plugin is no longer loaded.
- tag: documented
- source: https://geckwiki.com/index.php?title=ValidateModIndex
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a plugin moved from place 5 to 7 between sessions, the call with 5 returns 5.

### C26

- claim: `GetLoadOrderChanged` takes nothing and returns 1 when the load order differs from the one in use when the loaded save was made, else 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLoadOrderChanged
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After loading a save made with the same load order the call returns 1.

### C27

- claim: Compatibility note: these pages treat the load-order place as a number that fits one byte. Here places are wide (ADR 0049); the functions return and take the wide place, and -1 stays the answer of `ValidateModIndex` for a plugin that is gone.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetModName
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetSelfModIndex (saved 2026-11-21), https://geckwiki.com/index.php?title=ValidateModIndex (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A place above 255 passed to `GetModName` here returns the name of another plugin than the one at that place.

### C28

- claim: `GetFormFromMod`, short form `GFFM`, takes pluginName (string) and hexFormID (string: the local form id in hexadecimal, without the load-order digits) and returns the form. Unlike the extender's id-building function and `StringToRef`, it does not resolve a reference that is not persistent and not loaded.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFormFromMod
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a non-persistent reference in an unloaded cell the call returns the reference.

### C29

- claim: `GetFormMods` takes a form and returns an array of the file names of every plugin that defines or overrides it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFormMods
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a form of the main game file that no other plugin touches, the array has more than one element.

### C30

- claim: `IsFormOverridden` takes formToCheck and returns 1 when a plugin that loads after the plugin of the calling script overrides the form, else 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsFormOverridden
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a form overridden only by a plugin that loads before the calling plugin the call returns 1.

### C31

- claim: `GetPluginHeaderVersion` takes PluginName (string) and returns as a float the version number stored in the header of that plugin file.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPluginHeaderVersion
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a plugin saved by the New Vegas editor the call returns 0.

### C32

- claim: `RefToString` takes an optional form and may be called on a reference. It returns a string that identifies the form independently of the load order, meant as a key in string-keyed arrays, since forms cannot be array keys. Called on a reference it identifies that reference; given the same reference as argument it identifies the base form.
- tag: documented
- source: https://geckwiki.com/index.php?title=RefToString
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The strings for one reference obtained in the two ways are equal.

### C33

- claim: `StringToRef` takes refString (string) and returns the form that a string from `RefToString`, or from two id-string functions of other plugins, identifies. It resolves the plugin by name first, so the string stays valid when the load order changes.
- tag: documented
- source: https://geckwiki.com/index.php?title=StringToRef
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A string made in one session resolves to another form after the load order changed.

## Open questions

- The exact text layout of a `RefToString` result. The pages do not give it, and scripts store these strings in saves and files.
- How numbers are formatted by `SetINIFloat` and `WriteArrayToFile` (digits, decimal mark).
- Whether INI section and key names are matched without regard to case, and what a getter returns for a missing key or file.
- Whether file paths may leave the game folder through parent-folder steps. This engine must refuse that whatever the original does.
- The character encoding the text file functions read and write.
- The opcodes of these functions. The reference pages state none.
