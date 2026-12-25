---
topic: stacks
system: inventory
status: draft
---

# Things in containers, on people and in the world

## Scope

How things lie in the inventory of a container or a person: what makes one stack, what sets a thing apart from another of its kind, how it moves, and what it is in the world. What a container starts with is in [leveled-lists](leveled-lists.md), when it is filled again and who owns what in [time-and-cell-reset](../world/time-and-cell-reset.md). The functions that extenders add are in [jip-inventory](../script/jip-inventory.md).

## Sources

Pages read for this file. Each is cited by its live address; the saved copies of the wiki pages are in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, Inventory Reference | https://geckwiki.com/index.php?title=Inventory_Reference&oldid=32549 | 2026-11-21 |
| GECK Wiki, GetAllItemRefs | https://geckwiki.com/index.php?title=GetAllItemRefs&oldid=32553 | 2026-11-21 |
| GECK Wiki, GetRefCount | https://geckwiki.com/index.php?title=GetRefCount&oldid=29971 | 2026-11-21 |
| GECK Wiki, DropAlt | https://geckwiki.com/index.php?title=DropAlt&oldid=21615 | 2026-11-21 |
| GECK Wiki, RemoveItemTarget | https://geckwiki.com/index.php?title=RemoveItemTarget&oldid=31989 | 2026-11-21 |
| GECK Wiki, GetItemRefCurrentHealth | https://geckwiki.com/index.php?title=GetItemRefCurrentHealth&oldid=32591 | 2026-11-21 |
| GECK Wiki, AddItemHealthPercentOwner | https://geckwiki.com/index.php?title=AddItemHealthPercentOwner&oldid=39132 | 2026-11-21 |
| fopdoc, Item | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/Item.html | read 2026-12-25 |
| fopdoc, REFR | https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html | read 2026-12-25 |
| fopdoc, LIGH | https://tes5edit.github.io/fopdoc/FalloutNV/Records/LIGH.html | read 2026-12-25 |

## Claims

**Stacks**

### C1

- claim: What a container or a person holds lies in stacks. Things of one base form are in one stack when they have the same health, the same owner and the same other values; when one of these differs, they are in another stack.
- tag: documented
- source: https://geckwiki.com/index.php?title=Inventory_Reference&oldid=32549
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetAllItemRefs&oldid=32553 (saved 2026-11-21), which says that items with the same health can be stacked
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two items of one base form with a different health that an extender returns as one stack.

### C2

- claim: An entry of a container names one of these types of record: ALCH, AMMO, ARMO, BOOK, CCRD, CHIP, CMNY, IMOD, KEYM, LIGH, MISC, MSTT, NOTE, STAT and WEAP, or a leveled list (LVLI).
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/Item.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An entry in the data files that names a record of another type.

### C3

- claim: Nobody can take up a static or a movable static that stands in the world, though an entry of a container can name one (C2). A light can be taken up only when it has the mark can be carried, 0x02 in the flags of its data.
- tag: hypothesis
- source: none
- method: not measured yet, and the request is not written yet: place one record of each type of C2 and a light with and without the mark next to the player, and try to take each
- tried: rung 1: https://tes5edit.github.io/fopdoc/FalloutNV/Records/LIGH.html (read 2026-12-25) gives the name of the mark; no page read says what can be taken up
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A static that is in the inventory after the player has activated it.

### C4

- claim: The health of a thing can be given as a part of its whole health, from 0.0 to 1.0.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetItemRefCurrentHealth&oldid=32591
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html (read 2026-12-25), where a reference has a health that is a 32-bit float, without a unit
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A new weapon for which the function returns a percentage of 100 in place of 1.0.

**Counts and moves**

### C5

- claim: A reference in the world can stand for several things of one kind, which have one count. A thing that is dropped keeps its health, its owner and its other values when an extender drops it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRefCount&oldid=29971
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html (read 2026-12-25), where a reference has a count, and https://geckwiki.com/index.php?title=DropAlt&oldid=21615 (saved 2026-11-21) for the drop
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A stack of 30 that is dropped and gives 30 references.

### C6

- claim: A count of things is at most 2,147,483,647, the largest whole number of 32 bits with a sign. What the game does with more than that is not known.
- tag: hypothesis
- source: none
- method: not measured yet, and the request is not written yet: give the player that many of one item by script, then one more, and read the count
- tried: rung 1: the record has a count of 32 bits with a sign, and script functions take a whole number; no page read names a limit
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A count that a script reads and that is above this number.

### C7

- claim: When a script removes a count of a base form, the plain things go first, then those with an owner alone, then those with a health of their own, the lowest health first.
- tag: hypothesis
- source: none
- method: not measured yet, and the request is not written yet: give a container one plain item and four with other health and owners, remove them one at a time by script and list what is left after each
- tried: rung 1: no page read says from which stack the plain remove function takes; the order here is the order in which this engine keeps its stacks
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A container with a plain and a worn item that has the plain one left after one was removed.

### C8

- claim: A thing that a script moves with the extender function from one inventory to another keeps its health, its script, its weapon mods and its owner. The plain function that removes an item destroys it.
- tag: documented
- source: https://geckwiki.com/index.php?title=RemoveItemTarget&oldid=31989
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon with half its health that is whole after the move.

### C9

- claim: Some things have no health, such as caps. The function that adds an item with a health does nothing for them.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddItemHealthPercentOwner&oldid=39132
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A stack of caps for which a script reads a health below 1.0.

## Open questions

- What can be taken up (C3), what happens at the end of a count (C6), and from which stack a script takes (C7). No request is written yet.
