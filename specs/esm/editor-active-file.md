---
topic: editor-active-file
system: esm
status: draft
---

# The active file of the editor

## Scope

Which plugin the editor of Fallout 3 and New Vegas writes to when it saves, which files it loads with it and in what position, as two public pages of the editor's wiki state it. This is behaviour of the editor, not of the game; a tool that writes plugins the way the editor does builds on it.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, Active File | https://geckwiki.com/index.php?title=Active_File&oldid=34963 | 2026-11-21 |
| GECK Wiki, Data | https://geckwiki.com/index.php?title=Data&oldid=1224 | 2026-11-21 |

## Claims

### C1

- claim: The active file is the one plugin that receives every change when the editor saves. It is chosen in the Data dialog while files are picked for loading. A save with no active file makes a new file, and that file is the active file from then on.
- tag: documented
- source: https://geckwiki.com/index.php?title=Active_File&oldid=34963
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A save in the editor with no active file chosen that writes the changes into one of the loaded plugins.

### C2

- claim: Only a plugin (esp) can be the active file; the editor does not save changes into a master file. With the GECK Extender a master (esm) can be made active.
- tag: documented
- source: https://geckwiki.com/index.php?title=Active_File&oldid=34963
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An unextended editor that accepts a file with the master flag as active and saves into it.

### C3

- claim: The editor loads the active file after all other files, whatever the date of the file is, so that no other plugin can hide what the active file holds.
- tag: documented
- source: https://geckwiki.com/index.php?title=Active_File&oldid=34963
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An editor session in which a plugin with a later file date overrides a record of the active file.

### C4

- claim: When only a master is loaded no active file has to be chosen: a change to the master's objects is saved as a new plugin, for which the editor asks a name, and that plugin becomes the active file.
- tag: documented
- source: https://geckwiki.com/index.php?title=Active_File&oldid=34963
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An editor that refuses to load a master alone until an active file is set.

### C5

- claim: The Data dialog lists the masters and plugins found in the data folder and shows for each whether it is a master, a plugin or the active file. For the file selected it shows the files that file needs, its masters; loading the selected file loads every one of them whether or not they were ticked.
- tag: documented
- source: https://geckwiki.com/index.php?title=Data&oldid=1224
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An editor that loads a plugin while one of the masters named in its header stays unloaded.

## Open questions

- In which order does the editor load the files that are not the active file? The first page implies that the file date plays a part and does not state the rule.
- What does the editor do when a master named by a file is missing from the data folder?
