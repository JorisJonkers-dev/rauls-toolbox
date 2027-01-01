---
topic: form-ids
system: esm
status: draft
---

# Form ids: the two parts, the master list and ids made during play

## Scope

What a form id is made of, how its top byte reads inside a file and in a running game, which ids the game hands out itself, and how base objects and placed references are told apart, as one public page states it for Oblivion. The page writes for players and for mod authors; only the rules are taken. Claims C16 to C20 are about Fallout 3 and New Vegas. The section after the claims compares with claim C7 of [container](container.md).

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| UESP, Oblivion Mod:Formid | https://en.uesp.net/wiki/Oblivion_Mod:Formid | 2026-11-21 |
| UESP, Oblivion Mod:Mod File Format/TES4 | https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/TES4 | 2026-11-21 |
| GECK Wiki, Scripting for Beginners | https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631 | 2026-11-21 |
| GECK Wiki, String Formatting | https://geckwiki.com/index.php?title=String_Formatting | 2026-11-21 |
| GECK Wiki, ReadArrayFromFile | https://geckwiki.com/index.php?title=ReadArrayFromFile | 2026-11-21 |
| fopdoc, Conventions (documentation of the plugin formats of Fallout 3 and New Vegas) | https://tes5edit.github.io/fopdoc/Conventions.html | read 2026-12-24 |
| Tome of xEdit, chapter 10, FAQ | https://tes5edit.github.io/docs/10-fo3edit-faq.html | read 2026-12-24 |

## Claims

**The two parts**

### C1

- claim: A form id is a 32-bit number, written as eight hexadecimal digits. The top byte, the first two digits, says which file the object comes from; the low three bytes are the object index. The object index of an object is unique inside its file and never changes once given.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Formid
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two records of one Oblivion plugin that share an object index and a top byte and are both loaded as separate objects.

### C2

- claim: The top byte is not fixed: it is the position of the source file in the load order of the moment, counted from 0. In the running game a file loaded fifth gives its objects the top byte 04. The base master file always loads first and so always has 00, in the editor and in the game.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Formid
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An object of a plugin loaded as the third file whose id, read in the console of the original game, has a top byte other than 02.

### C3

- claim: Inside a file, the top byte of a form id counts positions in that file's own list of masters, A file whose only master is the base master gives its own new objects 01; a file with more masters gives its own objects a higher number, and the page does not say which.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Formid
- method: read; page saved 2026-11-21; also read https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/TES4 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plugin with two masters whose own new records have top byte 01.

### C4

- claim: A record in a plugin that carries the form id of an object from one of its masters is not a new object: it replaces that object when both are loaded. Editing an existing object in the editor therefore writes the master's id, not a new one.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Formid
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plugin record with the id of a master's object after whose loading the game shows both the old and the new object.

### C5

- claim: Because the top byte is one byte and the value FF is kept for the game itself, at most 255 files can be loaded together, the base master included.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Formid
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A running original game that loads 256 plugin files and resolves the form ids of all of them.

### C6

- claim: The engine defines some default objects of its own with top byte 00; the editor shows them when it is started with no file loaded at all. The page concludes that the base master has to be the first file loaded.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Formid
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An Oblivion editor started without any file that lists no object.

**Ids made during play**

### C7

- claim: An object that is made while the game runs and belongs to the saved game, not to any file, gets the top byte FF. The page names spawned actors, items first taken out of a container or bought from a merchant, and items the player creates. An object that already existed keeps its id when it is picked up and dropped again.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Formid
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An item taken from a container in the original game whose id, read in the console after dropping it, has a top byte below FF.

### C8

- claim: The game gives out FF ids from a counter that goes up by one per object. After FFFFFFFF the counter starts again at FF000000 and ids no longer in use are handed out again. Before version 1.2.0416 of Oblivion the counter wrongly restarted at 00000000.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Formid
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A save of a patched Oblivion in which the counter has passed FFFFFFFF and a new object gets an id below FF000000.

**Names and ids**

### C9

- claim: An editor id is only a text alias of a form id. References between records are stored as form ids, a compiled script holds the form id of an object named in its source, and renaming an object in one plugin changes the alias for that plugin alone and breaks nothing.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Formid
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A compiled script in an Oblivion plugin that stops working after the editor id of an object it names is changed in another plugin and nothing is recompiled.

### C10

- claim: The console of the running game generally does not accept editor ids where an object is named; it wants the form id.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Formid
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A console command of original Oblivion that adds an item by its editor id.

### C11

- claim: A form id that was freed by deleting an object may be given to a new object, as long as no two objects of one file ever share an id.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Formid
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An editor that refuses to save a plugin in which a new record carries the object index of a record deleted earlier.

### C12

- claim: Many game settings (GMST) have form id 0 and changing the value of such a setting in the editor gives it a new non-zero form id. The page suspects, without proof, that the form id of a game setting is not used at all.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Formid
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A GMST record with form id 0 in the Oblivion master whose value the game does not apply.

**Base objects and placed references**

### C13

- claim: An object placed in the world has two form ids: that of the placed reference, which holds what is particular to this one placement such as its position, and that of the base object, which holds what all its placements share. Clicking an object in the console shows the id of the reference.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Formid
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A console click on a placed object in original Oblivion that shows the id of the base object.

### C14

- claim: In Oblivion only three record types are placed references: ACHR for a placed non-player character, ACRE for a placed creature and REFR for everything else. Types such as BOOK, WEAP, NPC_ and CREA are used for base objects only.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Formid
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A record of another type in the Oblivion master that sits in the children groups of a cell and has a position.

**The editor**

### C15

- claim: The Oblivion editor can load plugins that are not masters next to the one being edited, but it never makes the edited file depend on them. With such plugins loaded the new objects of the edited file show a top byte equal to its place in the load order, which is last, and the editor and the game appear to adjust for it when the file is later loaded without them.
- tag: documented
- source: https://en.uesp.net/wiki/Oblivion_Mod:Formid
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plugin saved by the Oblivion editor whose master list names a file without the master flag.

**Fallout 3 and New Vegas**

### C16

- claim: For Fallout 3 and New Vegas a page of the editor's wiki states the same two limits: the first two digits of a form id give the place of the source file in the load order, which lets up to 255 data files be loaded together with the base master counted in, and the prefix FF is kept for forms made during play.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An original New Vegas that runs with 256 data files active and resolves the forms of all of them.

### C17

- claim: In the plugins of New Vegas and Fallout 3 the top byte of a form id is an index into the plugin's own list of masters, as claim C3 says: of the ids below the master count 1,324 of 1,363 (New Vegas) and 1,862 of 1,862 (Fallout 3) name a record the named master defines, and every plugin has 0 or 1 master, so the data does not show what the top byte 00 means in a plugin of several masters. The unresolved ids of references all have an object index below 0x1000, the default objects of the engine (claim C6).
- tag: observed
- source: observation:plugin-form-id-top-byte
- method: counted in the owner's data files of New Vegas and Fallout 3, read as data and never decoded for content; the numbers are in the observation
- tried: rung 1: the claims of this page that bear on it; rung 2: observation:plugin-form-id-top-byte.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A reference in a plugin of the player's whose id resolves under the index reading in fewer than nine of ten cases.

### C18

- claim: A form id in a record field of a plugin is stored low byte first, in the fields of LAND, placed references, worlds and land textures that were counted; none resolves under the high-byte-first reading.
- tag: observed
- source: observation:plugin-form-id-byte-order
- method: counted in the owner's data files of New Vegas and Fallout 3, read as data and never decoded for content; the numbers are in the observation
- tried: rung 1: the claims of this page that bear on it; rung 2: observation:plugin-form-id-byte-order.
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A field in the player's plugins in which the high-byte-first reading resolves more ids than the low-byte-first one.

### C19

- claim: A form id takes 4 bytes in a plugin of Fallout 3 and New Vegas. The pages on the plugin format and on the script functions that print or read an id write it with eight hexadecimal digits: two for the file and six for the object index. A tool or a script function that names the file separately takes the last six digits alone. No page read says how the console of the game shows it.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Conventions.html
- method: read on 2026-12-24; also read https://geckwiki.com/index.php?title=String_Formatting and https://geckwiki.com/index.php?title=ReadArrayFromFile (both saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A form id shown by the console of the original New Vegas that needs more than eight digits, or a form id field in a plugin that is not 4 bytes long.

### C20

- claim: In a plugin of several masters, 00 stands for the first file of the master list, 01 for the second and so on; every number equal to or above the number of masters stands for the plugin itself. This is how xEdit, a tool for the plugins of Fallout 3 and New Vegas, reads the ids as they are stored in the file. The page does not say what the game does. Claim C17 shows that the files of both games fit it, for plugins of 0 or 1 master.
- tag: documented
- source: https://tes5edit.github.io/docs/10-fo3edit-faq.html
- method: read on 2026-12-24, question 10.4.11 of the page
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The tool shows, for a plugin with three masters, an id with the top byte 01 as a record of the first or the third master.

### C21

- claim: In the plugins of mods for New Vegas with two or more masters, a top byte below the number of masters names the master at that place of the list, and 00 the first: of 78,187 record ids and 831,048 reference ids with the top byte 00, 1 record id and no reference id is defined only by a later master, and no other order of the master list names more ids in any of the 104 plugins read.
- tag: observed
- source: observation:plugin-form-id-several-masters
- method: counted in the plugins of the owner's mod folders and their masters, read as data; the numbers are in the observation
- tried: rung 1: claim C20, about a tool. Rung 2: observation:plugin-form-id-several-masters. It shows what tools wrote, not what the game does.
- date: 2027-01-01
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plugin with several masters in which more than one in a hundred ids of one top byte are defined only by a master at another place.

## Notes for the reader

Claim C7 of [container](container.md) says that the top byte is the index into the file's own master list and that an index equal to the number of masters means the file itself. C3 here supports the first half for Oblivion. For the second half the page says only that the file's own objects get 01 with one master and a higher number with more; it does not name the number, and it gives no rule for a top byte above the number of masters. C20 names both for the tool xEdit: the number of masters and everything above it stand for the file itself. Claim C7 of [container](container.md) rests on the same page and is about the tool as well. What the game does is asked by the requests in the open questions.

## Open questions

- One section of the page says that inside a plugin the top byte 00 marks an object as coming from one of the file's masters and not from the plugin, which can be read as any master. Claim C20, about a tool, and claim C21, counted in plugins with several masters, give 00 to the first master. What the game does is asked by [plugin-form-id-zero-several-masters](../observations/plugin-form-id-zero-several-masters.md).
- Settled on 2026-12-24 by claim C19: a form id has eight digits. The glossary of the wiki page calls it a six-digit number and in the next sentence gives it two leading digits for the file. Six digits is the length of the object index alone; every other page read for this file gives eight digits or 4 bytes.
- What does the game do with a top byte greater than the number of masters of the file? The Oblivion page does not say, and claim C20 speaks of a tool. The files hold 1 such record in New Vegas and 6 in Fallout 3. The request is [plugin-form-id-above-master-count](../observations/plugin-form-id-above-master-count.md).
- What does the game do with a record that has the prefix of a master which does not define it? New Vegas holds 39 of them (below the number of masters, not above it). The xEdit manual knows such records as injected ones, read on 2026-12-24 at https://tes5edit.github.io/docs/18-whatsnew.html. The request is [plugin-record-missing-from-master](../observations/plugin-record-missing-from-master.md).
- Does the counter of FF ids wrap in the same way there? The page speaks of Oblivion.
- Which further record types are placed references in New Vegas? The page names the three of Oblivion.
