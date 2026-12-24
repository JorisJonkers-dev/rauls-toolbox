---
topic: record-winner
system: records
status: draft
---

# Which version of a record counts

## Scope

Which version of a record the game uses when several plugins hold the same form id, what orders the plugins, and what the flag for a deleted record means for it. What a form id is and how its top byte is read is in [form-ids](../esm/form-ids.md). How cells and worldspaces nest is not here.

## Sources

Pages read for this file. Each is cited by its live address; a saved copy, where there is one, is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| Tome of xEdit, chapter 2, overview | https://tes5edit.github.io/docs/2-overview.html | read 2026-12-24 |
| Tome of xEdit, chapter 5, conflicts | https://tes5edit.github.io/docs/5-conflict-detection-and-resolution.html | read 2026-12-24 |
| Tome of xEdit, chapter 7, cleaning | https://tes5edit.github.io/docs/7-mod-cleaning-and-error-checking.html | read 2026-12-24 |
| Tome of xEdit, chapter 10, FAQ | https://tes5edit.github.io/docs/10-fo3edit-faq.html | read 2026-12-24 |
| GECK Wiki, Checking if a Mod is affecting an Object | https://geckwiki.com/index.php?title=Checking_if_a_Mod_is_affecting_an_Object&oldid=34729 | 2026-11-21 |
| GECK Wiki, GetFormFlag | https://geckwiki.com/index.php?title=GetFormFlag&oldid=37186 | 2026-11-21 |
| LOOT, Introduction to load orders | https://loot.github.io/docs/help/introduction-to-load-orders/ | 2026-11-21 |
| LOOT, masterlist for New Vegas | https://github.com/loot/falloutnv | 2026-11-21 |
| fopdoc, Records | https://tes5edit.github.io/fopdoc/Fallout3/Records.html | read 2026-12-24 |
| fopdoc, TES4 | https://tes5edit.github.io/fopdoc/Fallout3/Records/TES4.html | read 2026-12-24 |

## Claims

**The version that counts**

### C1

- claim: When several plugins hold a record with the same form id, the game uses one version of it: that of the plugin that comes last in the load order. The earlier versions, the one of the plugin that made the object included, have no effect in play.
- tag: documented
- source: https://tes5edit.github.io/docs/5-conflict-detection-and-resolution.html
- method: read 2026-12-24, section 5.1, written for Fallout 3; also read chapter 7 (glossary) and question 10.2.5 of the same manual, and https://geckwiki.com/index.php?title=Checking_if_a_Mod_is_affecting_an_Object&oldid=34729 (last edited 2024-02-27, saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two plugins that give one item different weights, and the original shows the weight of the plugin that loads earlier.

### C2

- claim: The version is used as a whole. The game does not put a record together from several versions: a change made by an earlier plugin is lost even when the last version does not touch that field and only repeats the old value. That is why mod authors write patch plugins that hold the changes of both.
- tag: documented
- source: https://tes5edit.github.io/docs/5-conflict-detection-and-resolution.html
- method: read 2026-12-24, sections 5.1, 5.2 and 5.6. The page shows it by examples and does not state it as a rule
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An item to which an earlier plugin gives a script and whose last version has none, and which runs the script in the original.

### C3

- claim: One of the pages says that this rule has exceptions for complex kinds of record, and names one case only: when several plugins put objects into the same cell, all of the objects are there. A placed object is a record with a form id of its own, so by C1 it is counted by itself and not as part of the cell. The page does not list the complex kinds.
- tag: documented
- source: https://tes5edit.github.io/docs/7-mod-cleaning-and-error-checking.html
- method: read 2026-12-24, glossary. That a placed object is counted by itself is this project's reading of claim C13 of [form-ids](../esm/form-ids.md)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two plugins that each add one object to the same cell of the base master, and only the object of the later plugin is there.

**The load order**

### C4

- claim: In Fallout 3 and New Vegas the plugins load in the order of the dates of their files. All plugins with the master flag in their header load before all plugins without it, whatever their file extension is.
- tag: documented
- source: https://loot.github.io/docs/help/introduction-to-load-orders/
- method: read; page saved 2026-11-21. Sections 2.3 and 10.3.6 of the xEdit manual (https://tes5edit.github.io/docs/2-overview.html and https://tes5edit.github.io/docs/10-fo3edit-faq.html, read 2026-12-24) say the same of the dates and of the extension
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plugin with the master flag that is loaded after one without it, read with GetModIndex, or two plugins that both have the flag or both lack it and of which the one with the older date is loaded last.

**Deleted records**

### C5

- claim: The flag 0x00000020 in the header of a record marks it as deleted.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records.html
- method: read 2026-12-24; the page is about the plugins of Fallout 3 and New Vegas; also read https://geckwiki.com/index.php?title=GetFormFlag&oldid=37186 (last edited 2025-06-08, saved 2026-11-21), which gives the same bit for forms in play
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A record with this flag in a plugin that loads last, whose object is in play as if the flag were not set.

### C6

- claim: A version with the flag counts like any other version. When it is the last one, it hides the object that the earlier plugins define. A plugin that does not hold the record at all is something else: then the version before it is used.
- tag: documented
- source: https://tes5edit.github.io/docs/10-fo3edit-faq.html
- method: read 2026-12-24, question 10.3.14, written about undoing a change with the tool
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A deleted version in the last plugin, and the object of the earlier plugin is still in play.

### C7

- claim: When a plugin after the deleted version holds the record without the flag, the object is back. The page gives this only as the reason why it loads some plugins last: so that what they deleted stays deleted.
- tag: documented
- source: https://github.com/loot/falloutnv
- method: read; the notes on five plugins in the masterlist for New Vegas, saved 2026-11-21. A list of the community for sorting plugins, not a description of the game
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A deleted version followed by a version without the flag, and the object is not in play.

### C8

- claim: A deleted record can still do harm: something else that names it, such as a script, a list or a later plugin, no longer finds it, and the game can crash. The advice of the page for a placed object is to clear the flag, disable the object and move it far below the ground.
- tag: documented
- source: https://tes5edit.github.io/docs/7-mod-cleaning-and-error-checking.html
- method: read 2026-12-24, section 7.5.3; the page does not name the game. Question 10.3.9 of the same manual tells of a deleted list in a plugin of Fallout 3 that can crash the game
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original, a list that names a deleted item and a script that uses a deleted reference both work without a fault.

**The list of overridden records**

### C9

- claim: The header record of a plugin can hold ONAM, a list of form ids of records that the plugin overrides. The kinds in it are REFR, ACHR, ACRE, PMIS, PBEA, PGRE, LAND and NAVM. The page does not say which plugins carry it or what the game does with it.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/TES4.html
- method: read 2026-12-24; the page is about Fallout 3 and New Vegas
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An ONAM list in the data files that holds a form id of another kind, or one that the plugin has no record for.

## Open questions

- Is C1 with C2 what the original does, field by field? The pages show it by example. The request is [record-winner-last-plugin](../observations/record-winner-last-plugin.md).
- What becomes of a deleted version that is last, and of one that is followed by another version (claims C6 and C7)? The request is [record-deleted-version](../observations/record-deleted-version.md).
- Does a plugin with the master flag win a placed object without naming it in ONAM (claim C9)? If not, the last version is not always the one that counts. The request is [record-master-flag-override-list](../observations/record-master-flag-override-list.md).
- Which kinds of record are the complex ones of claim C3? No page read lists them. Until one does, or a probe shows one, this project uses C1 and C2 for every kind.
