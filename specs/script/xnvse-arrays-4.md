---
topic: xnvse-arrays-4
system: script
status: draft
---

# xNVSE script functions: arrays, part 4: queries on actors, factions, races and form lists

## Scope

The functions of the script extender that return an array with data of an actor or its base form, of a faction, of a race, of an inventory, of a leveled list, of a form list, of the default objects and of the current quest objective, as their reference pages give them. The array model is in part 1.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetActiveFactions | https://geckwiki.com/index.php?title=GetActiveFactions | 2026-11-21 |
| GECK Wiki, GetActiveRanks | https://geckwiki.com/index.php?title=GetActiveRanks | 2026-11-21 |
| GECK Wiki, GetBaseFactions | https://geckwiki.com/index.php?title=GetBaseFactions | 2026-11-21 |
| GECK Wiki, GetBaseRanks | https://geckwiki.com/index.php?title=GetBaseRanks | 2026-11-21 |
| GECK Wiki, GetBasePackages | https://geckwiki.com/index.php?title=GetBasePackages | 2026-11-21 |
| GECK Wiki, GetBaseSpellListLevSpells | https://geckwiki.com/index.php?title=GetBaseSpellListLevSpells | 2026-11-21 |
| GECK Wiki, GetBaseSpellListSpells | https://geckwiki.com/index.php?title=GetBaseSpellListSpells | 2026-11-21 |
| GECK Wiki, GetHeadParts | https://geckwiki.com/index.php?title=GetHeadParts | 2026-11-21 |
| GECK Wiki, GetFactionRankNames | https://geckwiki.com/index.php?title=GetFactionRankNames | 2026-11-21 |
| GECK Wiki, GetFactionRankFemaleNames | https://geckwiki.com/index.php?title=GetFactionRankFemaleNames | 2026-11-21 |
| GECK Wiki, GetRaceEyes | https://geckwiki.com/index.php?title=GetRaceEyes | 2026-11-21 |
| GECK Wiki, GetRaceHairs | https://geckwiki.com/index.php?title=GetRaceHairs | 2026-11-21 |
| GECK Wiki, GetInvRefsForItem | https://geckwiki.com/index.php?title=GetInvRefsForItem | 2026-11-21 |
| GECK Wiki, GetLevCharacterRefs | https://geckwiki.com/index.php?title=GetLevCharacterRefs | 2026-11-21 |
| GECK Wiki, GetLevCreatureRefs | https://geckwiki.com/index.php?title=GetLevCreatureRefs | 2026-11-21 |
| GECK Wiki, GetListForms | https://geckwiki.com/index.php?title=GetListForms | 2026-11-21 |
| GECK Wiki, GetDefaultForms | https://geckwiki.com/index.php?title=GetDefaultForms | 2026-11-21 |
| GECK Wiki, GetNthDefaultForm | https://geckwiki.com/index.php?title=GetNthDefaultForm | 2026-11-21 |
| GECK Wiki, GetCurrentQuestObjectiveTeleportLinks | https://geckwiki.com/index.php?title=GetCurrentQuestObjectiveTeleportLinks | 2026-11-21 |

## Claims

**Actors and their base forms**

### C1

- claim: `GetActiveFactions` takes one optional form or reference, Target (an actor), and returns an array of the Array kind with every faction the actor belongs to. It may be called on a reference, which then is the actor.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActiveFactions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C2

- claim: `GetActiveRanks` takes one optional form or reference, Target (an actor), and returns an array of the Array kind with the actor's current rank in each of its factions. It may be called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActiveRanks
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C3

- claim: The ranks come in the order of the factions that the matching faction function returns: `GetActiveFactions` for `GetActiveRanks`, `GetBaseFactions` for `GetBaseRanks`. Element N of one array belongs to element N of the other.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActiveRanks
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetBaseRanks (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The rank array is longer or shorter than the faction array for the same actor.

### C4

- claim: `GetBaseFactions` takes one optional form or reference, Target (an actor, which may be a base form), and returns an array of the Array kind with every faction on the actor's base form. It may be called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBaseFactions
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C5

- claim: `GetBaseRanks` takes one optional form or reference, Target (an actor or a non-player character base form), and returns an array of the Array kind with the rank in each faction of the base form. It may be called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBaseRanks
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C6

- claim: `GetBasePackages` takes one optional form or reference, Target (an actor), and returns an array of the Array kind with every package on the actor's base form. It may be called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBasePackages
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C7

- claim: `GetBaseSpellListSpells` takes one optional form or reference, Target (an actor), and returns an array of the Array kind with every actor effect on the base form's spell list. It may be called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBaseSpellListSpells
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C8

- claim: `GetBaseSpellListLevSpells` takes one optional form or reference, Target (an actor), and returns an array of the Array kind with every leveled spell on the base form's spell list. It may be called on a reference. The page notes that the game's own data may not use leveled spells.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBaseSpellListLevSpells
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C9

- claim: `GetHeadParts` takes one optional form or reference, Target (a non-player character), and returns an array of the Array kind with the head parts of that character. It may be called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHeadParts
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

**Factions and races**

### C10

- claim: `GetFactionRankNames` takes one form, Target (a faction), and returns an array of the Array kind with the male name of each rank of the faction, as strings. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFactionRankNames
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C11

- claim: `GetFactionRankFemaleNames` takes one form, Target, and returns an array of the Array kind with the female name of each rank of the faction, as strings. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFactionRankFemaleNames
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C12

- claim: The page labels the parameter of `GetFactionRankFemaleNames` as an actor, but its text and its example give a faction. A faction is the reading taken here.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFactionRankFemaleNames
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The function accepts an actor and returns that actor's rank names.

### C13

- claim: `GetRaceEyes` takes one form, Target (a race), and returns an array of the Array kind with every eyes form the race allows. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRaceEyes
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C14

- claim: `GetRaceHairs` takes one form, Target (a race), and returns an array of the Array kind with every hair form the race allows. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRaceHairs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

**Inventories, lists and default objects**

### C15

- claim: `GetInvRefsForItem` takes one form, Type (a base form), and returns an array of the Array kind with an inventory reference for each item of that base form in the container it is called on. It is called on a reference, the container.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetInvRefsForItem
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C16

- claim: The example shows the inventory references with form ids that start with the two hexadecimal digits FF, the range of forms made at run time. Compat note for ADR 0049: a script may test for that prefix.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetInvRefsForItem
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The inventory references returned have form ids in the range of a loaded plugin.

### C17

- claim: `GetLevCharacterRefs` takes one form, Source (a leveled character), and returns an array of the Array kind with the entries of that leveled list. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLevCharacterRefs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C18

- claim: `GetLevCreatureRefs` takes one form, Source (a leveled creature), and returns an array of the Array kind with the entries of that leveled list. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLevCreatureRefs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C19

- claim: `GetListForms` takes one form, ToMatch (a form list), and returns an array of the Array kind with the forms of the list in list order. It is not called on a reference. The page recommends it for walking a form list with a `foreach` loop.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetListForms
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C20

- claim: `GetDefaultForms` takes no parameters and returns an array of the Array kind with every default object of the game, the forms listed under default objects in the editor's gameplay menu. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDefaultForms
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C21

- claim: `GetNthDefaultForm` takes one integer, Index, and returns a form: the default object at that position of the same list. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNthDefaultForm
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C22

- claim: `GetCurrentQuestObjectiveTeleportLinks` takes no parameters and returns an array of the Array kind that describes the way to the target of the player's current objective of the current quest: zero or more doors to pass, in order, and then the target itself. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCurrentQuestObjectiveTeleportLinks
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C23

- claim: The function builds the door path when it does not exist yet. Normally the path exists already from the moment the quest became active.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCurrentQuestObjectiveTeleportLinks
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call right after the quest became active returns an empty array while an objective with a target is shown.

## Open questions

- What do the leveled-list functions put in the array: the listed base forms alone, or level and count as well?
- What does `GetCurrentQuestObjectiveTeleportLinks` return when an objective has several targets, or when no quest is active?
- What do the actor functions return when called with neither a calling reference nor Target?
- How many default objects are there, and in what order?
