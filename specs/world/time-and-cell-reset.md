---
topic: time-and-cell-reset
system: world
status: draft
---

# Game time, the reset of cells, containers and ownership

## Scope

How the calendar runs, when a cell expires and what comes back when it is reset, what that means for containers and vendors, and who owns what. How a global variable stores its number and when the saved game wins over the plugin is in [language-variables-and-values](../script/language-variables-and-values.md). The items that come out of a list are in [leveled-lists](../inventory/leveled-lists.md). Where the plugins put an object is in [placed-reference](../records/placed-reference.md), and which plugin's version counts is in [record-winner](../records/record-winner.md). The colours of the day and the look of the weather are not here; the last part gives only how the weather is described and what is known of its choice.

## Sources

Pages read for this file. Each is cited by its live address; the saved copies of the wiki pages are in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, List of Fallout 3 Global Variables | https://geckwiki.com/index.php?title=List_of_Fallout_3_Global_Variables&oldid=34415 | 2026-11-21 |
| GECK Wiki, SetGameHour | https://geckwiki.com/index.php?title=SetGameHour&oldid=26598 | 2026-11-21 |
| GECK Wiki, GetGameDaysPassed | https://geckwiki.com/index.php?title=GetGameDaysPassed&oldid=40378 | 2026-11-21 |
| GECK Wiki, FreezeTime | https://geckwiki.com/index.php?title=FreezeTime&oldid=34599 | 2026-11-21 |
| GECK Wiki, GetGlobalTimeMultiplier | https://geckwiki.com/index.php?title=GetGlobalTimeMultiplier&oldid=32547 | 2026-11-21 |
| GECK Wiki, IsCellExpiredEx | https://geckwiki.com/index.php?title=IsCellExpiredEx&oldid=41281 | 2026-11-21 |
| GECK Wiki, GetExteriorCellState | https://geckwiki.com/index.php?title=GetExteriorCellState&oldid=41302 | 2026-11-21 |
| GECK Wiki, Settings | https://geckwiki.com/index.php?title=Settings&oldid=34339 | 2026-11-21 |
| GECK Wiki, OnReset | https://geckwiki.com/index.php?title=OnReset&oldid=32855 | 2026-11-21 |
| GECK Wiki, IsCellExpired | https://geckwiki.com/index.php?title=IsCellExpired&oldid=30080 | 2026-11-21 |
| GECK Wiki, SetZoneFlag | https://geckwiki.com/index.php?title=SetZoneFlag&oldid=31659 | 2026-11-21 |
| fopdoc, ECZN | https://tes5edit.github.io/fopdoc/FalloutNV/Records/ECZN.html | read 2026-12-24 |
| GECK Wiki, ResetInteriorAlt | https://geckwiki.com/index.php?title=ResetInteriorAlt&oldid=31922 | 2026-11-21 |
| GECK Wiki, Engine Bugs (Fallout New Vegas) | https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)&oldid=37312 | 2026-11-21 |
| fopdoc, CONT | https://tes5edit.github.io/fopdoc/FalloutNV/Records/CONT.html | read 2026-12-24 |
| GECK Wiki, GetContainerRespawns | https://geckwiki.com/index.php?title=GetContainerRespawns&oldid=2412 | 2026-11-21 |
| GECK Wiki, SetContainerRespawns | https://geckwiki.com/index.php?title=SetContainerRespawns&oldid=6580 | 2026-11-21 |
| GECK Wiki, Adding items to vendors | https://geckwiki.com/index.php?title=Adding_items_to_vendors&oldid=34938 | 2026-11-21 |
| fopdoc, FACT | https://tes5edit.github.io/fopdoc/FalloutNV/Records/FACT.html | read 2026-12-24 |
| GECK Wiki, GetMerchantContainer | https://geckwiki.com/index.php?title=GetMerchantContainer&oldid=23140 | 2026-11-21 |
| GECK Wiki, GetOwner | https://geckwiki.com/index.php?title=GetOwner&oldid=29934 | 2026-11-21 |
| GECK Wiki, HasOwnership | https://geckwiki.com/index.php?title=HasOwnership&oldid=29310 | 2026-11-21 |
| GECK Wiki, IsOwned | https://geckwiki.com/index.php?title=IsOwned&oldid=40389 | 2026-11-21 |
| GECK Wiki, GetOwningFactionRequiredRank | https://geckwiki.com/index.php?title=GetOwningFactionRequiredRank&oldid=29935 | 2026-11-21 |
| GECK Wiki, GetParentCellOwningFactionRequiredRank | https://geckwiki.com/index.php?title=GetParentCellOwningFactionRequiredRank&oldid=29947 | 2026-11-21 |
| fopdoc, CELL | https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html | read 2026-12-24 |
| GECK Wiki, AddItemOwnership | https://geckwiki.com/index.php?title=AddItemOwnership&oldid=39133 | 2026-11-21 |
| fopdoc, COED | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/COED.html | read 2026-12-24 |
| GECK Wiki, SetOwnershipTemp | https://geckwiki.com/index.php?title=SetOwnershipTemp&oldid=32455 | 2026-11-21 |
| GECK Wiki, PostalOut:OnSteal | https://geckwiki.com/index.php?title=PostalOut:OnSteal&oldid=40150 | 2026-11-21 |
| GECK Wiki, SendStealingAlarm | https://geckwiki.com/index.php?title=SendStealingAlarm&oldid=32950 | 2026-11-21 |
| fopdoc, CLMT | https://tes5edit.github.io/fopdoc/FalloutNV/Records/CLMT.html | read 2026-12-24 |
| GECK Wiki, GetClimateTraitNumeric | https://geckwiki.com/index.php?title=GetClimateTraitNumeric&oldid=36623 | 2026-11-21 |
| GECK Wiki, GetClimateNthWeatherChance | https://geckwiki.com/index.php?title=GetClimateNthWeatherChance&oldid=2348 | 2026-11-21 |
| GECK Wiki, GetClimateNthWeatherGlobal | https://geckwiki.com/index.php?title=GetClimateNthWeatherGlobal&oldid=2351 | 2026-11-21 |
| GECK Wiki, GetCellClimate | https://geckwiki.com/index.php?title=GetCellClimate&oldid=23495 | 2026-11-21 |
| GECK Wiki, GetWorldspaceClimate | https://geckwiki.com/index.php?title=GetWorldspaceClimate&oldid=24957 | 2026-11-21 |
| GECK Wiki, GetRegionWeatherPriority | https://geckwiki.com/index.php?title=GetRegionWeatherPriority&oldid=40579 | 2026-11-21 |
| GECK Wiki, GetRegionWeatherOverride | https://geckwiki.com/index.php?title=GetRegionWeatherOverride&oldid=40580 | 2026-11-21 |
| GECK Wiki, SetWeatherTransitionTimeOverride | https://geckwiki.com/index.php?title=SetWeatherTransitionTimeOverride&oldid=25577 | 2026-11-21 |
| GECK Wiki, GetWeatherTraitNumeric | https://geckwiki.com/index.php?title=GetWeatherTraitNumeric&oldid=39298 | 2026-11-21 |

## Claims

**The clock**

### C1

- claim: Game time stands in the globals GameHour, GameDay, GameMonth, GameYear and GameDaysPassed. TimeScale says how many game minutes pass in one real minute; it is 30 unless something changed it.
- tag: documented
- source: https://geckwiki.com/index.php?title=List_of_Fallout_3_Global_Variables&oldid=34415
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetGameHour&oldid=26598 (saved 2026-11-21); the list is that of the older game; the page of the function names the same globals and the same 30; a fault stops the clock in some games, see the open questions
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Ten real minutes of play that take other than five game hours at a TimeScale of 30, with days passed and hour both read.

### C2

- claim: GameMonth counts from 0 to 11, so October is 9. The function for the days passed counts from 13 October 2281 unless it is told otherwise.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetGameDaysPassed&oldid=40378
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A game in October in which GameMonth is 10.

### C3

- claim: Around midnight the clock is not one value: GameDaysPassed can already be in the new day while GameHour still shows the old one, for several frames.
- tag: documented
- source: https://geckwiki.com/index.php?title=List_of_Fallout_3_Global_Variables&oldid=34415
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A trace at each frame over midnight in which both change at once every time.

### C4

- claim: The extender function SetGameHour takes an hour above 24 and moves the date with it: 104 is four days later at 8 o'clock. The page gives nothing for exactly 24 and for a number below 0, and warns that the plain globals can be spoiled by writing to them.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetGameHour&oldid=26598
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function called with 104, after which the date is unchanged.

### C5

- claim: Sleeping, waiting and fast travel advance the game time even when an extension has frozen it.
- tag: documented
- source: https://geckwiki.com/index.php?title=FreezeTime&oldid=34599
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A wait of one hour with frozen time after which the hour is the same.

### C6

- claim: The speed of the whole game is one factor. It goes back to 1.0 when a game is loaded, when the dialogue menu opens, and when VATS closes. Other menus leave it alone, and it has no effect while they are open. The page does not say whether it also changes how fast the game clock runs.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetGlobalTimeMultiplier&oldid=32547
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A factor of 0.5 that is still there after a talk.

**When a cell expires**

### C7

- claim: The setting iHoursToRespawnCell gives the time in game hours. It is 72 as the game comes.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsCellExpiredEx&oldid=41281
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetExteriorCellState&oldid=41302 (saved 2026-11-21), https://geckwiki.com/index.php?title=Settings&oldid=34339 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A game without mods in which GetGameSetting returns another number.

### C8

- claim: Time runs from the moment at which the cell was left and is compared in whole game hours. The cell has expired when the whole hours passed in the game, less the hour of leaving, reach the setting, so 72 whole hours are enough.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsCellExpiredEx&oldid=41281
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetExteriorCellState&oldid=41302 (saved 2026-11-21); the first page gives the comparison and says that it is the one of the original; the second says that the hours have to reach the setting
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A cell that is new again after 70 game hours, with the setting at 72.

### C9

- claim: By the page of the script block OnReset the three days run from the moment at which the player last entered the cell.
- tag: documented
- source: https://geckwiki.com/index.php?title=OnReset&oldid=32855
- method: read; page saved 2026-11-21; it contradicts C8; the page of IsCellExpired says after the last visit, which fits both; the request [cell-expiry-start](../observations/cell-expiry-start.md) settles it
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A stay of 71 hours in a cell and 2 hours outside, after which the cell is not reset.

### C10

- claim: A cell that was never visited, or in which the player stands, has no such time and cannot expire.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsCellExpired&oldid=30080
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsCellExpiredEx&oldid=41281 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A cell that is reset around the player.

### C11

- claim: An encounter zone with the mark never resets keeps its cells from being reset.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetZoneFlag&oldid=31659
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/ECZN.html (read 2026-12-24)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A cell in such a zone that is new after 72 hours.

### C12

- claim: A script can mark an interior cell as expired at once. Nothing happens to it before it is loaded the next time.
- tag: documented
- source: https://geckwiki.com/index.php?title=ResetInteriorAlt&oldid=31922
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsCellExpired&oldid=30080 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A cell that changes while the player stands outside its door, without being loaded.

**What a reset does**

### C13

- claim: The reset happens when the expired cell is loaded. A script on an object in it is not told while the cell has not been unloaded, nor when the player goes straight back into the cell.
- tag: documented
- source: https://geckwiki.com/index.php?title=OnReset&oldid=32855
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ResetInteriorAlt&oldid=31922 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An OnReset block that runs in a cell that was never unloaded.

### C14

- claim: Block OnReset runs once for each object with a script. It does not run for most disabled objects, and the page calls it unreliable in general. With an encounter zone set on the object itself it runs at every entry.
- tag: documented
- source: https://geckwiki.com/index.php?title=OnReset&oldid=32855
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)&oldid=37312 (saved 2026-11-21); the second page lists the last sentence among the faults of the original
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Ten disabled activators with a script, most of whose OnReset blocks run at a reset.

### C15

- claim: After the time has run out, dead actors with the mark respawn come back. When a script reset the cell with ResetInterior, they do not; with the extender function ResetInteriorAlt they do.
- tag: documented
- source: https://geckwiki.com/index.php?title=ResetInteriorAlt&oldid=31922
- method: read; page saved 2026-11-21; an extension has a setting that changes this
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A dead actor with the mark who stands there again after ResetInterior.

### C16

- claim: At the reset of a cell, doors, locks, placed items that were taken, and objects that were moved go back to their state in the plugins. Dropped items and actors without the mark respawn that died are removed. A persistent reference that is somewhere else at that moment is left alone.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [cell-reset-contents](../observations/cell-reset-contents.md)
- tried: rung 1: no saved page lists what is restored; the page on IHoursToRespawnCell is not saved
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An item from the plugins that was taken and has not come back after the reset.

**Containers and vendors**

### C17

- claim: A container has the mark respawns in its base form (0x02). A change to it counts for all containers of that form.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/CONT.html
- method: read 2026-12-24; also read https://geckwiki.com/index.php?title=GetContainerRespawns&oldid=2412 (saved 2026-11-21), https://geckwiki.com/index.php?title=SetContainerRespawns&oldid=6580 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two containers of one form of which only one is filled again.

### C18

- claim: The container of a vendor is filled again after three days when it has the mark. The page does not say from which moment the days run.
- tag: documented
- source: https://geckwiki.com/index.php?title=Adding_items_to_vendors&oldid=34938
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A vendor whose container has the mark and who has the same goods after four days.

### C19

- claim: Items that a script adds to a container with the mark are not filled again.
- tag: documented
- source: https://geckwiki.com/index.php?title=Adding_items_to_vendors&oldid=34938
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An item added by a script once that is there again after the second reset.

### C20

- claim: At a reset a container with the mark loses everything, also what the player put in, and gets the items of its base form, with the lists drawn anew. A container without the mark keeps what it has, also when its cell is reset.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [cell-reset-contents](../observations/cell-reset-contents.md)
- tried: rung 1: the pages say that the mark makes a container respawn and do not say what happens to what the player put in
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An item of the player that is still in a container with the mark after the reset.

### C21

- claim: A vendor with more than 32767 caps takes goods and gives nothing for them.
- tag: documented
- source: https://geckwiki.com/index.php?title=Adding_items_to_vendors&oldid=34938
- method: read; page saved 2026-11-21; a fault of the original; a rebuild need not copy it
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A vendor with 32768 caps who pays.

### C22

- claim: A vendor sells from the containers that belong to him or to a faction of his. That faction needs the mark allow sell.
- tag: documented
- source: https://geckwiki.com/index.php?title=Adding_items_to_vendors&oldid=34938
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/FACT.html (read 2026-12-24), https://geckwiki.com/index.php?title=GetMerchantContainer&oldid=23140 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A container of a faction without the mark whose goods are for sale.

**Ownership**

### C23

- claim: The owner of a reference or of a cell is a person or a faction. For a faction a lowest rank can be given: its members from that rank on count as owners.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetOwner&oldid=29934
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=HasOwnership&oldid=29310 (saved 2026-11-21), https://geckwiki.com/index.php?title=IsOwned&oldid=40389 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetOwningFactionRequiredRank&oldid=29935 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetParentCellOwningFactionRequiredRank&oldid=29947 (saved 2026-11-21), https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html (read 2026-12-24)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A member of the faction with a rank below the number who can take the item without stealing.

### C24

- claim: An item in an inventory can have an owner and a rank of its own, given with the entry in the base form or by a script.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddItemOwnership&oldid=39133
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/COED.html (read 2026-12-24)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An entry with an owner in the data files whose item can be taken without stealing.

### C25

- claim: The owner of a reference counts before the owner of its cell. Without either, the reference belongs to nobody. An item in a container without an owner of its own belongs to the owner of the container.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [cell-ownership-order](../observations/cell-ownership-order.md)
- tried: rung 1: the pages give functions for each of the owners and no order between them
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An item with the player as its owner, in a cell of somebody else, whose prompt is red.

### C26

- claim: A change of an owner by a script is kept in the saved game.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOwnershipTemp&oldid=32455
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An owner set by a script who is gone after a load.

### C27

- claim: A theft costs the player karma. A script can also report a theft: the owner gets an alarm as if the item had been stolen, and the thief loses karma when the owner does not detect him. No page says how much karma it is, or whether a theft that the owner sees costs karma too (C28).
- tag: documented
- source: https://geckwiki.com/index.php?title=PostalOut:OnSteal&oldid=40150
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SendStealingAlarm&oldid=32950 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A theft without a witness and without a loss of karma.

### C28

- claim: A theft follows the rule of that function: the owner is alarmed when he detects the thief, the thief loses karma when he does not, and never both.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [theft-alarm-and-karma](../observations/theft-alarm-and-karma.md)
- tried: rung 1: the page describes the function and compares it to a theft; it does not describe the theft itself
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A theft that the owner sees and that costs karma, or one that nobody sees and after which the owner is alarmed.

**Weather**

### C29

- claim: A climate has a list of kinds of weather, each with a chance or a global variable, the times of sunrise and sunset, and a number for how fast the weather changes. The times are stored in one byte each and read in minutes; no page gives the factor between the two.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/CLMT.html
- method: read 2026-12-24; also read https://geckwiki.com/index.php?title=GetClimateTraitNumeric&oldid=36623 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetClimateNthWeatherChance&oldid=2348 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetClimateNthWeatherGlobal&oldid=2351 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A climate for which GetClimateTraitNumeric returns the byte of the record itself as the minutes of sunrise.

### C30

- claim: A cell, a worldspace and a region can each have a say in the weather. A region has a priority and a mark for overriding.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCellClimate&oldid=23495
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetWorldspaceClimate&oldid=24957 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetRegionWeatherPriority&oldid=40579 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetRegionWeatherOverride&oldid=40580 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A region in the data files with weather and without a priority.

### C31

- claim: A new kind of weather fades in. The time comes from a value of the weather itself and is at most 30 real seconds.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeatherTransitionTimeOverride&oldid=25577
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetWeatherTraitNumeric&oldid=39298 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A change of weather without mods that takes a minute.

### C32

- claim: The months have the lengths of the usual calendar, and no year is a leap year: February always has 28 days.
- tag: hypothesis
- source: none
- method: not measured yet, and the request is not written yet: set the clock to the last hour of each month, and to 28 February of 2284, let two hours pass, and read GameDay, GameMonth and GameYear
- tried: rung 1: no saved page says how many days a month has or whether there are leap years
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The globals show 29 February at any time, or another day than the first after the last of a month above.

### C33

- claim: GameDaysPassed is the number of days since the first hour of 13 October 2281, with the part of the present day as its fraction, so it reaches a whole number at midnight.
- tag: hypothesis
- source: none
- method: not measured yet, and the request is not written yet: read GameDaysPassed, GameHour and the date together at a few moments of a new game and after waiting
- tried: rung 1: the page of GetGameDaysPassed gives the date from which that function counts (C2), and the list of globals says that the global and the hour change around the same midnight (C3); neither says what the global holds at the start of a game
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The fraction of GameDaysPassed times 24 is another number than GameHour in the middle of a day.

## Open questions

- From which moment the three days run (C8 and C9). Request: [cell-expiry-start](../observations/cell-expiry-start.md).
- What a reset restores and what happens to the things of the player (C16 and C20). Request: [cell-reset-contents](../observations/cell-reset-contents.md).
- Which owner counts when a reference, its container and its cell name different ones (C25). Request: [cell-ownership-order](../observations/cell-ownership-order.md).
- Whether a theft that is noticed costs karma too, and how much. Request: [theft-alarm-and-karma](../observations/theft-alarm-and-karma.md).
- Whether the clock stands still in normal play. [jip-utility](../script/jip-utility.md) C19 describes a repair for a fault that stops days passed and hour outside of waiting, sleep and travel; that file says that the engine follows the running clock of C1. The page does not say in which games the fault appears.
- For exterior cells no page says whether each cell has a time of its own when the player walks along its border. The function for one exterior cell suggests it.
- How the next weather is drawn, how often, and in which order region, cell and worldspace are asked. No saved page says it, and this file therefore states no rule.
- How many days a month has in the game, and whether leap years exist (C32), and what GameDaysPassed holds at the start of a game (C33). No saved page says it, and no request is written yet.
- What the clock does when a script writes the day, the month or the year. C4 has a warning and no rule. No request is written yet.
- Whether an expired cell with a quest reference in it is reset.
