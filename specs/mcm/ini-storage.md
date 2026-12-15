---
topic: ini-storage
system: mcm
status: draft
---

# INI storage of the Mod Configuration Menu plugin

## Scope

How GetModINISetting and SetModINISetting name a file, a section and a key, where the files live, what happens when something is missing, and the plugin's log file. The commands' signatures are in commands.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetModINISetting | https://geckwiki.com/index.php?title=GetModINISetting | 2026-11-21 |
| GECK Wiki, SetModINISetting | https://geckwiki.com/index.php?title=SetModINISetting | 2026-11-21 |
| Nexus, The Mod Configuration Menu, changelog | https://www.nexusmods.com/newvegas/mods/42507?tab=logs | 2026-11-21 |
| MCM Guide v6, the modder's guide shipped as a file | https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000 | 2026-12-14 |

## Claims

### C1

- claim: The single string argument names three things in order: the file name without its extension, the section name, and the key name.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetModINISetting
- method: read; page saved 2026-11-21; also read https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000 (saved 2026-12-14)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call whose string names file, section and key in that order reads a different key than the one named.

### C2

- claim: The three parts may be separated by a forward slash.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetModINISetting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A string with forward slashes between the parts is not understood.

### C3

- claim: A colon and a backslash are accepted as separators between the three parts as well as the forward slash.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A string that uses a colon or a backslash between the parts fails where the same string with forward slashes works.

### C4

- claim: The file is looked for in the folder Config inside the game's Data folder, and the extension .ini is added to the given file name.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetModINISetting
- method: read; page saved 2026-11-21; also read https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000 (saved 2026-12-14)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call that names the file Example reads or writes a file other than Data/Config/Example.ini.

### C5

- claim: File names may hold spaces: the reference example reads a file whose name is two words.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetModINISetting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file name with a space in it cannot be read.

### C6

- claim: GetModINISetting returns 0 when the file, the section or the key does not exist. It creates nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetModINISetting
- method: read; page saved 2026-11-21; also read https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000 (saved 2026-12-14)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A read of a missing key returns something other than 0, or leaves a new file or key behind.

### C7

- claim: SetModINISetting creates the file when it does not exist, and creates the section and the key when they do not exist, then stores the value.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetModINISetting
- method: read; page saved 2026-11-21; also read https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000 (saved 2026-12-14)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A write to a missing file fails or leaves no file with the section and key in it.

### C8

- claim: A number is stored as decimal text with four digits after the decimal point: the guide's sample file shows the value 2 stored as 2.0000.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A file written by the original for the value 2 holds a different text for it.

### C9

- claim: The file is an ordinary INI file: a section header in square brackets followed by lines of key, equals sign, value.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A file written by the original has a different layout.

### C10

- claim: Values stored this way are shared by all saved games, because they live in a file and not in a save. The guide's pattern is to read them once after a game is loaded and to write them when the player changes or resets an option.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A value written in one save is absent when another save is loaded in the same installation.

### C11

- claim: The plugin writes what passes through the two INI commands to a log file named mcm.log in the game's root folder.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: No file of that name appears in the game's root folder after the commands are used.

### C12

- claim: The INI commands exist since version 1.4 of the mod.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A copy of version 1.3 answers to GetModINISetting.

### C13

- claim: MCM itself has INI settings since version 1.4 (one that switches its tutorial messages) and more since version 1.5 (the list width and the first message). No saved page names their file, sections or keys.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The changelog of the mod lists no INI setting for those versions.

## Open questions

- The file, sections and keys of MCM's own settings (tutorial messages, list width, first message, greatest list width). They are in the mod's shipped INI, which is a data file of the player (rung 2).
- Whether section and key names are matched without regard to case, and how a value that is not a number reads back. No saved page says.
- Whether the path may hold sub-folders in the file part, given that a backslash is also a separator.
- What the lines of mcm.log look like. Nothing depends on it; a rebuild may write its own log.
