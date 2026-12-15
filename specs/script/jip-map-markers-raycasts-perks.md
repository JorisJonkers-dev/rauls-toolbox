---
topic: jip-map-markers-raycasts-perks
system: script
status: draft
---

# JIP LN NVSE script functions: map markers, ray casts, names and perk entries

## Scope

The functions of the JIP LN plugin that the register files first under the families Map Marker, Movement (the ray casts), Name and Perk. 36 names. The fast trigonometry of the Math family is in jip-input-and-math.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, IsMapMarker | https://geckwiki.com/index.php?title=IsMapMarker | 2026-11-21 |
| GECK Wiki, GetMapMarkerName | https://geckwiki.com/index.php?title=GetMapMarkerName | 2026-11-21 |
| GECK Wiki, SetMapMarkerName | https://geckwiki.com/index.php?title=SetMapMarkerName | 2026-11-21 |
| GECK Wiki, GetMapMarkerRep | https://geckwiki.com/index.php?title=GetMapMarkerRep | 2026-11-21 |
| GECK Wiki, SetMapMarkerRep | https://geckwiki.com/index.php?title=SetMapMarkerRep | 2026-11-21 |
| GECK Wiki, GetMapMarkerType | https://geckwiki.com/index.php?title=GetMapMarkerType | 2026-11-21 |
| GECK Wiki, SetMapMarkerType | https://geckwiki.com/index.php?title=SetMapMarkerType | 2026-11-21 |
| GECK Wiki, GetMapMarkerTravel | https://geckwiki.com/index.php?title=GetMapMarkerTravel | 2026-11-21 |
| GECK Wiki, SetMapMarkerTravel | https://geckwiki.com/index.php?title=SetMapMarkerTravel | 2026-11-21 |
| GECK Wiki, GetMapMarkerHidden | https://geckwiki.com/index.php?title=GetMapMarkerHidden | 2026-11-21 |
| GECK Wiki, SetMapMarkerHidden | https://geckwiki.com/index.php?title=SetMapMarkerHidden | 2026-11-21 |
| GECK Wiki, SetMapMarkerVisible | https://geckwiki.com/index.php?title=SetMapMarkerVisible | 2026-11-21 |
| GECK Wiki, GetRayCastRef | https://geckwiki.com/index.php?title=GetRayCastRef | 2026-11-21 |
| GECK Wiki, GetRayCastMaterial | https://geckwiki.com/index.php?title=GetRayCastMaterial | 2026-11-21 |
| GECK Wiki, GetRayCastPos | https://geckwiki.com/index.php?title=GetRayCastPos | 2026-11-21 |
| GECK Wiki, GetPointRayCastPos | https://geckwiki.com/index.php?title=GetPointRayCastPos | 2026-11-21 |
| GECK Wiki, GetP2PRayCastRange | https://geckwiki.com/index.php?title=GetP2PRayCastRange | 2026-11-21 |
| GECK Wiki, LNGetName | https://geckwiki.com/index.php?title=LNGetName | 2026-11-21 |
| GECK Wiki, LNSetName | https://geckwiki.com/index.php?title=LNSetName | 2026-11-21 |
| GECK Wiki, GetPerkLevel | https://geckwiki.com/index.php?title=GetPerkLevel | 2026-11-21 |
| GECK Wiki, SetPerkLevel | https://geckwiki.com/index.php?title=SetPerkLevel | 2026-11-21 |
| GECK Wiki, GetPerkFlag | https://geckwiki.com/index.php?title=GetPerkFlag | 2026-11-21 |
| GECK Wiki, SetPerkFlag | https://geckwiki.com/index.php?title=SetPerkFlag | 2026-11-21 |
| GECK Wiki, IsTrait | https://geckwiki.com/index.php?title=IsTrait | 2026-11-21 |
| GECK Wiki, GetPerkEntryCount | https://geckwiki.com/index.php?title=GetPerkEntryCount | 2026-11-21 |
| GECK Wiki, GetNthPerkEntryType | https://geckwiki.com/index.php?title=GetNthPerkEntryType | 2026-11-21 |
| GECK Wiki, GetNthPerkEntryForm | https://geckwiki.com/index.php?title=GetNthPerkEntryForm | 2026-11-21 |
| GECK Wiki, SetNthPerkEntryForm | https://geckwiki.com/index.php?title=SetNthPerkEntryForm | 2026-11-21 |
| GECK Wiki, GetNthPerkEntryString | https://geckwiki.com/index.php?title=GetNthPerkEntryString | 2026-11-21 |
| GECK Wiki, SetNthPerkEntryString | https://geckwiki.com/index.php?title=SetNthPerkEntryString | 2026-11-21 |
| GECK Wiki, GetNthPerkEntryValue1 | https://geckwiki.com/index.php?title=GetNthPerkEntryValue1 | 2026-11-21 |
| GECK Wiki, SetNthPerkEntryValue1 | https://geckwiki.com/index.php?title=SetNthPerkEntryValue1 | 2026-11-21 |
| GECK Wiki, GetNthPerkEntryValue2 | https://geckwiki.com/index.php?title=GetNthPerkEntryValue2 | 2026-11-21 |
| GECK Wiki, SetNthPerkEntryValue2 | https://geckwiki.com/index.php?title=SetNthPerkEntryValue2 | 2026-11-21 |
| GECK Wiki, GetNthPerkEntryFunction | https://geckwiki.com/index.php?title=GetNthPerkEntryFunction | 2026-11-21 |
| GECK Wiki, SetNthPerkEntryFunction | https://geckwiki.com/index.php?title=SetNthPerkEntryFunction | 2026-11-21 |

## Claims

**Map markers**

### C1

- claim: The map marker functions are called on a map marker reference. `IsMapMarker` tells whether the calling reference is one. `GetMapMarkerName` returns the marker's name as a string and `SetMapMarkerName` takes name (string). `GetMapMarkerRep` returns the reputation form tied to the marker and `SetMapMarkerRep` takes reputation; without the argument it removes the reputation from the marker.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsMapMarker
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetMapMarkerName (saved 2026-11-21), https://geckwiki.com/index.php?title=SetMapMarkerName (saved 2026-11-21), https://geckwiki.com/index.php?title=GetMapMarkerRep (saved 2026-11-21), https://geckwiki.com/index.php?title=SetMapMarkerRep (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetMapMarkerRep` with no argument, `GetMapMarkerRep` returns a reputation form.

### C2

- claim: `GetMapMarkerType` returns the type id that selects the marker's icon and `SetMapMarkerType` takes typeID. The ids are 0 none, 1 city, 2 settlement, 3 encampment, 4 natural landmark, 5 cave, 6 factory, 7 memorial, 8 military, 9 office, 10 town ruins, 11 urban ruins, 12 sewer ruins, 13 metro, 14 vault.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMapMarkerType
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetMapMarkerType (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetMapMarkerType 14`, `GetMapMarkerType` on that marker returns another number.

### C3

- claim: Three marks of a marker can be set, each by a function that takes one true-or-false argument: `SetMapMarkerVisible` the visible mark, `SetMapMarkerTravel` the mark that allows fast travel to it, `SetMapMarkerHidden` the mark that keeps the marker hidden when `ShowAllMapMarkers` is called. `GetMapMarkerTravel` and `GetMapMarkerHidden` read the last two. The three setter pages share one rule about lasting: when `ShowMap` or `ShowAllMapMarkers` has been called on the marker the change is permanent, otherwise it ends when the game exits. `SetMapMarkerVisible` does not allow fast travel, whatever value is passed; `ShowMap` or `SetMapMarkerTravel` does that.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMapMarkerTravel
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetMapMarkerTravel (saved 2026-11-21), https://geckwiki.com/index.php?title=GetMapMarkerHidden (saved 2026-11-21), https://geckwiki.com/index.php?title=SetMapMarkerHidden (saved 2026-11-21), https://geckwiki.com/index.php?title=SetMapMarkerVisible (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetMapMarkerVisible 1` on a marker never shown before, the player can fast travel to it.

**Ray casts**

### C4

- claim: Three ray casts start at a node of the calling reference and follow that node's position and rotation; without nodeName the root node is used. Each takes collisionFlag (integer), which selects the collision layers the ray can hit; the examples pass 6 for the projectile layers and the list of values is on a page that was not saved. `GetRayCastRef` takes collisionFlag and nodeName (string) and returns the first reference hit. `GetRayCastMaterial` takes the same and returns the material type of the first object or terrain hit, or -1 when nothing was hit: 0 stone, 1 dirt, 2 grass, 3 glass, 4 metal, 5 wood, 6 organic, 7 cloth, 8 water, 9 hollow metal. `GetRayCastPos` takes xOut, yOut and zOut, three global variables, then startingOffset (float), collisionFlag, nodeName and maxRange (float); it writes the world coordinates of the first hit into the globals and returns whether it succeeded. The starting offset moves the start along the ray, a negative number backwards. The syntax lines do not mark which arguments are optional; the text calls the node name and the starting offset optional.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRayCastRef
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetRayCastMaterial (saved 2026-11-21), https://geckwiki.com/index.php?title=GetRayCastPos (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetRayCastMaterial` from a node that points at open sky returns 0.

### C5

- claim: Two ray casts need no reference. `GetPointRayCastPos` takes originX, originY, originZ, rotationX and rotationY (floats), then xOut, yOut and zOut, three script variables, then collisionFlag and maxRange; the ray leaves the origin in the direction the two rotations give, the hit point is written to the three variables, and the result tells whether it succeeded. `GetP2PRayCastRange` takes originX, originY, originZ, targetX, targetY, targetZ (floats) and collisionFlag, casts from the origin towards the target and returns the distance in game units to the first hit. Neither page says what happens when nothing is hit.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPointRayCastPos
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetP2PRayCastRange (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetP2PRayCastRange` from a point straight down onto flat ground 500 units below returns a number far from 500.

**Names**

### C6

- claim: `LNGetName` is called on a reference or takes object, a base form, and returns the full name as a string, for every kind of form that has a name. Unlike the extender's `GetName` it returns the right name for a reference renamed with `SetRefName`. `LNSetName` takes name (string) and object in the same either-or way and sets the name of the base form; when a reference is given, its base form is renamed.
- tag: documented
- source: https://geckwiki.com/index.php?title=LNGetName
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=LNSetName (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `LNGetName` on a reference renamed with `SetRefName` returns the base form's name.

**Perks**

### C7

- claim: `GetPerkLevel` takes perk and returns the level the perk requires; `SetPerkLevel` takes perk and reqLevel. `GetPerkFlag` takes perk and flagID and returns 1 or 0; `SetPerkFlag` takes the same and flagSet (0 or 1). The ids are 0 is a trait, 1 is playable, 2 is hidden. `IsTrait` takes perk and tells whether it is a trait.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPerkLevel
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetPerkLevel (saved 2026-11-21), https://geckwiki.com/index.php?title=GetPerkFlag (saved 2026-11-21), https://geckwiki.com/index.php?title=SetPerkFlag (saved 2026-11-21), https://geckwiki.com/index.php?title=IsTrait (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `IsTrait` returns true for a perk whose flag 0 reads 0.

### C8

- claim: A perk has a list of entries indexed from 0. `GetPerkEntryCount` takes perk and returns the number of entries. `GetNthPerkEntryType` takes perk and nth and returns the entry's type: 0 dynamic, 1 entry point with one value, 2 entry point with two values, 3 entry point with a leveled list, 4 entry point with an activate option, 5 ability, 6 quest. The other functions take perk and index, the setters also value. `GetNthPerkEntryForm` and `SetNthPerkEntryForm` handle the entry's form: the leveled list of type 3, the ability of type 5, the quest of type 6; the setter's page names only types 5 and 6. `GetNthPerkEntryString` and `SetNthPerkEntryString` handle the activate prompt of type 4. `GetNthPerkEntryValue1` and `SetNthPerkEntryValue1` handle the first value as a float, which for type 6 is the quest stage; `GetNthPerkEntryValue2` and `SetNthPerkEntryValue2` handle the second value, which only type 2 has.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPerkEntryCount
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetNthPerkEntryType (saved 2026-11-21), https://geckwiki.com/index.php?title=GetNthPerkEntryForm (saved 2026-11-21), https://geckwiki.com/index.php?title=SetNthPerkEntryForm (saved 2026-11-21), https://geckwiki.com/index.php?title=GetNthPerkEntryString (saved 2026-11-21), https://geckwiki.com/index.php?title=SetNthPerkEntryString (saved 2026-11-21), https://geckwiki.com/index.php?title=GetNthPerkEntryValue1 (saved 2026-11-21), https://geckwiki.com/index.php?title=SetNthPerkEntryValue1 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetNthPerkEntryValue2 (saved 2026-11-21), https://geckwiki.com/index.php?title=SetNthPerkEntryValue2 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetNthPerkEntryType` returns 6 for an entry that the editor shows as an ability.

### C9

- claim: `GetNthPerkEntryFunction` takes perk and index and returns the entry point code of the entry; `SetNthPerkEntryFunction` takes perk, index and code. The codes run from 0 to 73. 0 weapon damage, 1 my critical hit chance, 2 my critical hit damage, 3 weapon attack action point cost, 4 mine explode chance, 5 range penalty, 6 limb damage, 7 weapon range, 8 to-hit chance, 9 experience points, 10 gained skill points, 11 book skill points, 12 recovered health, 13 inventory action point cost, 14 disposition, 15 should attack, 16 should assist, 17 buy price, 18 bad karma, 19 good karma, 20 ignore locked terminal, 21 add leveled list on death, 22 maximum carry weight, 23 addiction chance, 24 addiction duration, 25 positive chem duration, 26 drinking radiation, 27 activate, 28 mysterious stranger, 29 paralyzing palm, 30 hacking science bonus, 31 ignore running during detection, 32 ignore broken lock, 33 concentrated fire, 34 gun spread, 35 player kill action point reward, 36 enemy critical hit chance, 37 reload speed, 38 equip speed, 39 action point regeneration, 40 action point cost, 41 miss fortune, 42 run speed, 43 attack speed, 44 radiation consumed, 45 pip hacker, 46 meltdown, 47 see enemy health, 48 jury rigging, 49 threat range, 50 threat, 51 fast travel always, 52 knockdown chance, 53 weapon strength requirement, 54 aiming move speed, 55 light items, 56 damage threshold of the defender, 57 chance for ammo item, 58 damage threshold of the attacker, 59 throwing velocity, 60 chance for item on fire, 61 to 66 the unarmed power attacks forward, back, crouched, counter, left and right, 67 VATS helper chance, 68 item damage, 69 improved detection, 70 improved spotting, 71 improved item detection, 72 explosion radius, 73 heavy weapon weight.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNthPerkEntryFunction
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetNthPerkEntryFunction (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetNthPerkEntryFunction` on an entry the editor shows as the activate entry point returns a code other than 27.

## Compatibility notes

This project's remarks, not claims of the pages. The entry point codes are the same numbering the plugin files use for perk entries, so a rebuild reads them from the record and needs no table of its own. The marker marks that last only until the game exits imply state outside the save.

## Open questions

- Which values does collisionFlag take, and which layers does each select? The page that lists them is not saved.
- What do the ray casts return or write when nothing is hit within range (other than the material function's -1)?
- Which of the arguments of `GetRayCastPos` after the three globals are optional?
