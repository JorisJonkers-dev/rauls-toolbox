---
topic: leveled-lists
system: inventory
status: draft
---

# Leveled lists and encounter zones

## Scope

How a leveled list becomes items or an actor: which level counts, which entries can be drawn, how often is drawn, and what an encounter zone does to the level. A list that several plugins change is taken whole from the last of them, as every record is ([record-winner](../records/record-winner.md)). When a container or an actor gets new items is in [time-and-cell-reset](../world/time-and-cell-reset.md). The pages describe the parts of a list well and the drawing itself hardly at all, so that part of this file is a guess with a request to measure it.

## Sources

Pages read for this file. Each is cited by its live address; the saved copies of the wiki pages are in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| fopdoc, LVLI | https://tes5edit.github.io/fopdoc/FalloutNV/Records/LVLI.html | read 2026-12-24 |
| fopdoc, LVLN | https://tes5edit.github.io/fopdoc/FalloutNV/Records/LVLN.html | read 2026-12-24 |
| fopdoc, LVLC | https://tes5edit.github.io/fopdoc/FalloutNV/Records/LVLC.html | read 2026-12-24 |
| fopdoc, COED | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/COED.html | read 2026-12-24 |
| GECK Wiki, GetNthLevItemLevel | https://geckwiki.com/index.php?title=GetNthLevItemLevel&oldid=29912 | 2026-11-21 |
| GECK Wiki, GetNthLevItemCount | https://geckwiki.com/index.php?title=GetNthLevItemCount&oldid=29911 | 2026-11-21 |
| GECK Wiki, GetChanceNone | https://geckwiki.com/index.php?title=GetChanceNone&oldid=29049 | 2026-11-21 |
| GECK Wiki, GetChanceNoneGlobal | https://geckwiki.com/index.php?title=GetChanceNoneGlobal&oldid=29050 | 2026-11-21 |
| GECK Wiki, GetLeveledListFlags | https://geckwiki.com/index.php?title=GetLeveledListFlags&oldid=31601 | 2026-11-21 |
| GECK Wiki, LeveledListAddForm | https://geckwiki.com/index.php?title=LeveledListAddForm&oldid=31805 | 2026-11-21 |
| GECK Wiki, LeveledListRemoveForm | https://geckwiki.com/index.php?title=LeveledListRemoveForm&oldid=30163 | 2026-11-21 |
| GECK Wiki, BaseAddItemHealth | https://geckwiki.com/index.php?title=BaseAddItemHealth&oldid=40538 | 2026-11-21 |
| GECK Wiki, AddItemAlt | https://geckwiki.com/index.php?title=AddItemAlt&oldid=39730 | 2026-11-21 |
| GECK Wiki, Bethsoft Tutorial NPC population | https://geckwiki.com/index.php?title=Bethsoft_Tutorial_NPC_population&oldid=34424 | 2026-11-21 |
| fopdoc, ECZN | https://tes5edit.github.io/fopdoc/FalloutNV/Records/ECZN.html | read 2026-12-24 |
| GECK Wiki, GetZoneFlag | https://geckwiki.com/index.php?title=GetZoneFlag&oldid=31619 | 2026-11-21 |
| GECK Wiki, GetCellEncounterZone | https://geckwiki.com/index.php?title=GetCellEncounterZone&oldid=40233 | 2026-11-21 |
| GECK Wiki, GetWorldspaceEncounterZone | https://geckwiki.com/index.php?title=GetWorldspaceEncounterZone&oldid=31777 | 2026-11-21 |
| GECK Wiki, GetRefEncounterZone | https://geckwiki.com/index.php?title=GetRefEncounterZone&oldid=31774 | 2026-11-21 |
| GECK Wiki, GetZoneLevel | https://geckwiki.com/index.php?title=GetZoneLevel&oldid=30802 | 2026-11-21 |
| fopdoc, REFR | https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html | read 2026-12-24 |
| GECK Wiki, Bethsoft Tutorial Non-NPC population | https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Non-NPC_population&oldid=34426 | 2026-11-21 |
| fopdoc, NPC_ | https://tes5edit.github.io/fopdoc/FalloutNV/Records/NPC_.html | read 2026-12-24 |
| fopdoc, ACBS | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/ACBS.html | read 2026-12-24 |
| GECK Wiki, GetActorLevelingData | https://geckwiki.com/index.php?title=GetActorLevelingData&oldid=13914 | 2026-11-21 |
| GECK Wiki, Engine Bugs (Fallout New Vegas) | https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)&oldid=37312 | 2026-11-21 |

## Claims

**The list**

### C1

- claim: There are three kinds of leveled list: of items, of people and of creatures. An entry of the first is any item that can be carried or another list of items; an entry of the second is a person or a list of people; one of the third a creature or a list of creatures.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/LVLI.html
- method: read 2026-12-24; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/LVLN.html (read 2026-12-24), https://tes5edit.github.io/fopdoc/FalloutNV/Records/LVLC.html (read 2026-12-24)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A list of people in the data files with a creature or an item as an entry.

### C2

- claim: An entry has a level, a form and a count. It can also have an owner with a rank or a global variable, and a condition for the item.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/LVLI.html
- method: read 2026-12-24; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/COED.html (read 2026-12-24), https://geckwiki.com/index.php?title=GetNthLevItemLevel&oldid=29912 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetNthLevItemCount&oldid=29911 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An entry in the data files with a level, a form or a count that is not in the 12 bytes of its data.

### C3

- claim: A list has a chance to give nothing, a number from 0 to 255 in the record. A list of items can name a global variable that takes its place; most lists do not.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/LVLI.html
- method: read 2026-12-24; also read https://geckwiki.com/index.php?title=GetChanceNone&oldid=29049 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetChanceNoneGlobal&oldid=29050 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A list whose chance is not the one that GetChanceNone returns.

### C4

- claim: A list has three marks: 1 draw from all levels up to the level that counts, 2 draw again for each item of the count, 4 give all entries. The third exists for lists of items alone.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/LVLI.html
- method: read 2026-12-24; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/LVLN.html (read 2026-12-24), https://tes5edit.github.io/fopdoc/FalloutNV/Records/LVLC.html (read 2026-12-24), https://geckwiki.com/index.php?title=GetLeveledListFlags&oldid=31601 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A list of people or creatures in the data files with the mark 4.

### C5

- claim: When a script adds a list to a list, the new entry should have a condition of 0, as such entries of the game itself have. With another number the inner list may give less often.
- tag: documented
- source: https://geckwiki.com/index.php?title=LeveledListAddForm&oldid=31805
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An entry that a script adds and that is a list, with a condition of 1, that gives as often as one with 0.

### C6

- claim: A script can add entries to a list and take them out. When a script adds a list to an inventory with a condition, all items of the list get that condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=LeveledListAddForm&oldid=31805
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=LeveledListRemoveForm&oldid=30163 (saved 2026-11-21), https://geckwiki.com/index.php?title=BaseAddItemHealth&oldid=40538 (saved 2026-11-21), https://geckwiki.com/index.php?title=AddItemAlt&oldid=39730 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A list added with a condition of 50 percent that gives a new weapon.

**Drawing**

### C7

- claim: In the example of a tutorial a level of 10 meets a list with entries for three levels. The entry for level 9 is taken, as the nearest.
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_NPC_population&oldid=34424
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The list of the example at a level of 10 that gives another entry.

### C8

- claim: Without the mark 1 a list draws from the entries of the highest level that is not above the level that counts.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [leveled-draw](../observations/leveled-draw.md)
- tried: rung 1: the tutorial gives one example; the mark 1 has the name calculate from all levels up to the level of the player, and no page says what happens without it
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A list with entries for the levels 1, 5 and 9 that gives the entry for 5 at a level of 10.

### C9

- claim: With the mark 1 every entry whose level is not above the level that counts can be drawn, within the limit of C14.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLeveledListFlags&oldid=31601
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/LVLI.html (read 2026-12-24)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A list with this mark that never gives an entry of a lower level in many draws.

### C10

- claim: Entries that can be drawn are drawn with equal chance. An entry that stands in the list twice counts twice. C23 is an exception.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [leveled-draw](../observations/leveled-draw.md)
- tried: rung 1: no saved page says how one entry is chosen among several; the tutorial says at random
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A list with two entries of the same level that gives them in a ratio far from one to one.

### C11

- claim: The chance of nothing is a percentage and is tested once for each draw from a list; 100 and more give nothing. A list inside a list tests its own chance as well. When no entry has a level low enough, the list gives nothing.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [leveled-draw](../observations/leveled-draw.md)
- tried: rung 1: the pages name the chance and show the number 25 as an example; they give no unit and no step at which it is used
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A list with a chance of 50 and one inside it with 50 that gives nothing in about half of the draws, and not in three quarters.

### C12

- claim: When a list is asked for a count above 1, it draws once and gives the entry that many times. With the mark 2 it draws again for each one, with a new chance of nothing. The count of the entry multiplies what is drawn. For an entry that is a list, the inner list is drawn once for each of the count.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [leveled-draw](../observations/leveled-draw.md)
- tried: rung 1: the page gives the name of the mark: calculate for each item in count
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A list without the mark 2, asked for ten, that gives two kinds of item.

### C13

- claim: With the mark 4 every entry is given with its count, whatever its level, and the chance of nothing is still tested once for the whole list.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [leveled-draw](../observations/leveled-draw.md)
- tried: rung 1: the pages give the name of the mark alone
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A list with the mark 4 that leaves out an entry of a level above the one that counts.

### C14

- claim: In a list with the mark 1 two settings limit how far below the level that counts an entry may lie: iLevItemLevelDifferenceMax for items and iLevCreaLevelDifferenceMax for creatures. An entry further below is not drawn. A list without the mark takes its entry by C8, however far below it lies.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [leveled-draw](../observations/leveled-draw.md)
- tried: rung 1: the page on settings gives the two names alone; the page of the setting is not saved
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A list with the mark 1 that goes on giving an entry whose level is further below than the setting, or a list without the mark whose only entry lies further below and that gives nothing.

**The level that counts**

### C15

- claim: For an actor from a list the level comes from the level of the player and the encounter zone of the cell together.
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_NPC_population&oldid=34424
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An actor from a list in a zone with a lowest level of 10 and without the mark of C20 that is drawn by the level of a player of level 2.

### C16

- claim: An encounter zone has a lowest level, an owner with a rank, and two marks: never resets (1), and match the player below the lowest level (2). A zone can belong to a cell, to a worldspace or to a single placed object.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/ECZN.html
- method: read 2026-12-24; also read https://geckwiki.com/index.php?title=GetZoneFlag&oldid=31619 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetCellEncounterZone&oldid=40233 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetWorldspaceEncounterZone&oldid=31777 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetRefEncounterZone&oldid=31774 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A zone in the data files with a mark other than these two.

### C17

- claim: An encounter zone gives its place a lowest level. A player of level 2 in a zone with a lowest level of 10 meets actors from lists as a player of level 10 would. The page does not speak of the mark that matches the player below the lowest level (C20).
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_NPC_population&oldid=34424
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A zone with a lowest level of 10 and without that mark in which a player of level 2 meets actors of the level 2.

### C18

- claim: Above the lowest level the zone has the level of the player at the first entry, and nothing limits it at the top. Outside of every zone the level of the player counts.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [leveled-zone-level](../observations/leveled-zone-level.md)
- tried: rung 1: the tutorial speaks of a lowest level and of the level of the player, and gives an example only for a player below the lowest level
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A zone with a lowest level of 10 that has another level than 30 after a player of level 30 has entered it for the first time.

### C19

- claim: The level is fixed when the player enters the zone for the first time. It does not change at later visits, whatever the level of the player. The pages do not say whether a reset of the zone fixes it anew.
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_NPC_population&oldid=34424
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetZoneLevel&oldid=30802 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A zone whose level is higher at the second visit.

### C20

- claim: With the mark match the player below the lowest level, the zone takes the level of the player even when it is lower.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [leveled-zone-level](../observations/leveled-zone-level.md)
- tried: rung 1: the page of the function gives the name of the mark alone
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A zone with this mark and a lowest level of 10 that has the level 10 for a player of level 2.

### C21

- claim: A placed marker for an actor from a list has a difficulty: none, easy, medium, hard or boss. It moves the level away from the level of the zone. Easy takes any actor of the list that counts as easy, and not the nearest one.
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_NPC_population&oldid=34424
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html (read 2026-12-24), https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Non-NPC_population&oldid=34426 (saved 2026-11-21); the names medium, hard and boss are those of the editor; the record holds a number
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A marker with easy that always gives the same actor from a list with several easy ones.

### C22

- claim: A person whose template is a list of people takes parts of its data from the actor that is drawn. With the mark for the player's level the level of an actor is a factor times the level of the player, between a lowest and a highest level. The pages give neither the rounding nor the meaning of a highest level of 0, nor whether the level of the zone takes the place of the player's.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/NPC_.html
- method: read 2026-12-24; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/ACBS.html (read 2026-12-24), https://geckwiki.com/index.php?title=GetActorLevelingData&oldid=13914 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An actor with a factor of 0.75 and a lowest level of 5 who has the level 3 for a player of level 4.

### C23

- claim: A fault of New Vegas, which Fallout 3 does not have: when an entry of a list is an actor template, that entry is chosen nearly every time. The page does not say whether it means an actor who has a template or one who is used as one.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)&oldid=37312
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two lists of two people each, one with a person who has a template and one with a person who is used as one, that both give each person in about half of the draws.

## Open questions

- Which entries a list without the mark 1 draws from (C8), how an entry is drawn, when the chance of nothing is tested, and what the marks 2 and 4 do (C10 to C13). Request: [leveled-draw](../observations/leveled-draw.md).
- What the two settings on the difference of levels do (C14), and with which value the game comes. Request: [leveled-draw](../observations/leveled-draw.md).
- Which level counts for items in a container and for items that a script adds: the level of the player or that of the zone. The tutorial speaks of actors alone. Request: [leveled-zone-level](../observations/leveled-zone-level.md).
- By how much each difficulty moves the level. The tutorial points to a page on difficulty modifiers that is not saved. Request: [leveled-zone-level](../observations/leveled-zone-level.md).
- Whether the level of a zone is fixed again after the zone has been reset, and what the level of an actor with a factor is in a zone.
- The page Leveled Item and the page Encounter Zone of the wiki are not saved. Both would answer several of these questions.
