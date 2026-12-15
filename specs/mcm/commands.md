---
topic: commands
system: mcm
status: draft
---

# The nine script commands of the Mod Configuration Menu plugin

## Scope

The commands that the script extender plugin of the Mod Configuration Menu (MCM) adds: their names, short forms, parameters and results, and how the plugin is identified by version. How a menu script uses the menu's tiles is in menu-protocol and option-traits; the INI files are in ini-storage.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, Category:Functions (MCM) | https://geckwiki.com/index.php?title=Category:Functions_(MCM) | 2026-11-21 |
| GECK Wiki, GetMCMFloat | https://geckwiki.com/index.php?title=GetMCMFloat | 2026-11-21 |
| GECK Wiki, SetMCMFloat | https://geckwiki.com/index.php?title=SetMCMFloat | 2026-11-21 |
| GECK Wiki, SetMCMString | https://geckwiki.com/index.php?title=SetMCMString | 2026-11-21 |
| GECK Wiki, SetMCMFloatMass | https://geckwiki.com/index.php?title=SetMCMFloatMass | 2026-11-21 |
| GECK Wiki, SetMCMStringMass | https://geckwiki.com/index.php?title=SetMCMStringMass | 2026-11-21 |
| GECK Wiki, SetMCMModList | https://geckwiki.com/index.php?title=SetMCMModList | 2026-11-21 |
| GECK Wiki, GetMCMListWidth | https://geckwiki.com/index.php?title=GetMCMListWidth | 2026-11-21 |
| GECK Wiki, GetModINISetting | https://geckwiki.com/index.php?title=GetModINISetting | 2026-11-21 |
| GECK Wiki, SetModINISetting | https://geckwiki.com/index.php?title=SetModINISetting | 2026-11-21 |
| GECK Wiki, NVSE Opcode Base | https://geckwiki.com/index.php?title=NVSE_Opcode_Base | 2026-11-21 |
| Nexus, The Mod Configuration Menu, changelog | https://www.nexusmods.com/newvegas/mods/42507?tab=logs | 2026-11-21 |
| Nexus, The Mod Configuration Menu, description | https://www.nexusmods.com/newvegas/mods/42507 | 2026-12-14 |
| MCM Guide v6, the modder's guide shipped as a file | https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000 | 2026-12-14 |

## Claims

**The plugin and its command set**

### C1

- claim: The plugin adds exactly nine script commands: GetMCMFloat, GetMCMListWidth, GetModINISetting, SetMCMFloat, SetMCMFloatMass, SetMCMModList, SetMCMString, SetMCMStringMass and SetModINISetting.
- tag: documented
- source: https://geckwiki.com/index.php?title=Category:Functions_(MCM)
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script compiled against the original plugin calls a tenth command of this plugin, or one of the nine names does not compile with the plugin installed.

### C2

- claim: Once the plugin is installed its commands can be called by any script of any mod, not only by MCM's own scripts.
- tag: documented
- source: https://geckwiki.com/index.php?title=Category:Functions_(MCM)
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script of a mod other than MCM fails to compile or run one of the nine commands although the plugin is loaded.

### C3

- claim: The plugin owns the opcode range 0x21C0 to 0x21C8, which holds nine opcodes, one per command.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Opcode_Base
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A compiled script that calls one of the nine commands holds an opcode outside 0x21C0 to 0x21C8.

### C4

- claim: Version 1.4 of the mod was the first to ship the plugin, and it carried only the two INI commands (GetModINISetting and SetModINISetting).
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A copy of version 1.3 holds a plugin DLL, or a copy of version 1.4 answers to SetMCMFloat.

### C5

- claim: Version 1.5 added the other seven commands: GetMCMFloat, SetMCMFloat, SetMCMString, SetMCMFloatMass, SetMCMStringMass, SetMCMModList and GetMCMListWidth.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A copy of version 1.4 or 1.4.1 compiles a script that calls one of these seven commands.

### C6

- claim: The mod asks for the script extender at version 2.0 beta 3 or later.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The mod's own page names a different least version of the script extender.

**GetMCMFloat and SetMCMFloat**

### C7

- claim: GetMCMFloat takes three parameters in this order: Child (integer), Grandchild (integer), Setting (string). It returns a float. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMCMFloat
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that passes these three arguments fails to compile, or the compiled call holds a different number or order of parameters.

### C8

- claim: GetMCMFloat reads the number held by the trait named Setting on the tile found by going from the tile StartMenu/MCM to its child number Child and from there to that child's child number Grandchild. Child and Grandchild count from 1.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetMCMFloat
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetMCMFloat (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With MCM open, GetMCMFloat 1 1 with a trait name returns a value that differs from GetUIFloat on the path StartMenu/MCM/*:1/*:1/ followed by the same trait name.

### C9

- claim: SetMCMFloat takes four parameters in this order: Child (integer), Grandchild (integer), Setting (string), Value (float). The reference page gives its result type as float.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetMCMFloat
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that passes these four arguments fails to compile, or the compiled call holds a different number or order of parameters.

### C10

- claim: SetMCMFloat writes Value to the same trait that GetMCMFloat would read for the same Child, Grandchild and Setting. A call SetMCMFloat 1 1 with trait name _enable and value 1 has the same effect as SetUIFloat on the path StartMenu/MCM/*:1/*:1/_enable with value 1.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetMCMFloat
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the SetMCMFloat call, GetUIFloat on the equivalent path does not return the written value.

**SetMCMString**

### C11

- claim: SetMCMString takes Child (integer), Grandchild (integer), Setting, then a format string, then up to 20 format arguments. It has no documented result.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetMCMString
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with 20 format arguments fails to compile, or a call with 21 compiles.

### C12

- claim: The reference page types the Setting parameter of SetMCMString as an integer, while its own example passes a trait name in quotes there, as the two float commands do. The parameter is taken here to be a string.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetMCMString
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A compiled SetMCMString call from the original stores its third argument as an integer and not as a string.

### C13

- claim: SetMCMString builds a text from the format string and its arguments and writes it to the string trait named Setting on the tile reached by Child and Grandchild. A call with 1, 2, trait name _title and a text has the same effect as SetUIString on the path StartMenu/MCM/*:1/*:2/_title with that text.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetMCMString
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call, the tile's trait shows a different text than the same SetUIString call produces.

### C14

- claim: The format string of SetMCMString does not work correctly when it is given as an inline expression or as a string variable; a literal is expected.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetMCMString
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A SetMCMString call whose text is a string variable writes the variable's content correctly in the original.

**The remaining three menu commands**

### C15

- claim: SetMCMFloatMass exists by that name since version 1.5. No saved page states its parameters or its result.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetMCMFloatMass
- method: read; page saved 2026-11-21; also read https://www.nexusmods.com/newvegas/mods/42507?tab=logs (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The name does not compile with version 1.5 of the plugin installed.

### C16

- claim: SetMCMStringMass exists by that name since version 1.5. No saved page states its parameters or its result.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetMCMStringMass
- method: read; page saved 2026-11-21; also read https://www.nexusmods.com/newvegas/mods/42507?tab=logs (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The name does not compile with version 1.5 of the plugin installed.

### C17

- claim: SetMCMModList exists by that name since version 1.5. No saved page states its parameters or its result.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetMCMModList
- method: read; page saved 2026-11-21; also read https://www.nexusmods.com/newvegas/mods/42507?tab=logs (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The name does not compile with version 1.5 of the plugin installed.

### C18

- claim: GetMCMListWidth exists by that name since version 1.5. No saved page states its parameters or its result.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMCMListWidth
- method: read; page saved 2026-11-21; also read https://www.nexusmods.com/newvegas/mods/42507?tab=logs (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The name does not compile with version 1.5 of the plugin installed.

### C19

- claim: SetMCMFloatMass and SetMCMStringMass write one value or one text to the same trait of a run of neighbouring grandchild tiles in a single call.
- tag: hypothesis
- source: none
- method: none: no public page read for this file states it
- tried: rung 1: the reference pages of both commands are empty stubs and the changelog gives only the names; the idea comes from the word Mass in the names.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: MCM's own compiled scripts pass arguments to these commands that cannot be read as a tile range, a trait name and a value.

### C20

- claim: SetMCMModList fills the list of mod names in the menu from the form list that mods register in, and GetMCMListWidth returns the width the list needs for its longest name.
- tag: hypothesis
- source: none
- method: none: no public page read for this file states it
- tried: rung 1: both reference pages are empty stubs; the changelog of version 1.5 only says that list behaviour improved and that a setting for the greatest list width was added.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: MCM's own scripts call these two commands in a place that has nothing to do with building the mod list.

**A fault of the plugin, kept apart**

### C21

- claim: In the original plugin the SetMCM commands do not show characters outside plain ASCII, such as letters with an umlaut, while the SetUI commands of the script extender do. The reference pages advise against the SetMCM commands for that reason.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetMCMFloat
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetMCMString (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A text with an umlaut written by SetMCMString shows correctly in the original menu.

**The two INI commands**

### C22

- claim: GetModINISetting has the short form GetModINI. It takes one string parameter and returns a number.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetModINISetting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Either name fails to compile, or the compiled forms of the two names differ in opcode.

### C23

- claim: SetModINISetting has the short form SetModINI. It takes a string and then a value.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetModINISetting
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Either name fails to compile, or the compiled forms of the two names differ in opcode.

### C24

- claim: The reference page gives the result of GetModINISetting as varying in type; the author's guide says it returns a float. The value is taken here to be a float.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetModINISetting
- method: read; page saved 2026-11-21; also read https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000 (saved 2026-12-14)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A GetModINI call on a key that holds text returns that text in the original.

### C25

- claim: The reference page gives the value parameter of SetModINISetting as varying in type; the author's guide types it as a float.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetModINISetting
- method: read; page saved 2026-11-21; also read https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000 (saved 2026-12-14)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A SetModINI call with a text as its second argument compiles and stores the text in the original.

## Open questions

- Which opcode in 0x21C0 to 0x21C8 belongs to which command. No saved page states it. A compiled script of a mod that calls each command settles it (rung 2).
- The parameters and results of SetMCMFloatMass, SetMCMStringMass, SetMCMModList and GetMCMListWidth. Their reference pages are stubs. MCM's own scripts call them (rung 2).
- The plugin's name and version as the script extender reports them to a plugin-version query. The rebuild file records "MCM Extensions, version 1" from another index; no saved page confirms it.
- Whether SetMCMFloat really returns a value, and which. The reference page writes a float result in its syntax line and does not say what it holds.
- Whether the special-character fault must be kept. Mods cannot rely on broken text, so a rebuild that shows the characters correctly is assumed to be safe.
