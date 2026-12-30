---
topic: idles-of-a-person
system: actors
status: draft
---

# Animations that a person plays by himself: how one is found

## Scope

The plugins hold a tree of animations with conditions (records of the type IDLE). Somebody who sits, lies, waits or listens plays one of them. This file says how the tree is built and how one animation is taken from it, and what the conditions ask of somebody on a piece of furniture. Where he is there is in [furniture](../nif/furniture.md), and when he goes there in [tasks-of-a-person](tasks-of-a-person.md).

The tree is searched instead of a table of our own from the kind of a mark to a file. So the animations of a mod count without a word of ours.

Left out are when somebody plays a small movement while he only stands, how often, and the movements that a script starts.

## Sources

| Page | Address | Read |
| --- | --- | --- |
| fopdoc, IDLE | https://tes5edit.github.io/fopdoc/FalloutNV/Records/IDLE.html | 2026-12-28 |
| fopdoc, CTDA | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html | 2026-12-25 |

What was counted in the plugins is in the observation [furniture-marks](../observations/furniture-marks.md).

## Claims

### C1

- claim: A record of an animation names two others: the group that it is in, and the one of the same group that comes before it. Either can be nothing.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/IDLE.html
- method: read 2026-12-28; in the plugins of [furniture-marks](../observations/furniture-marks.md) every one that is named as the one before is in the same group
- tried: rung 1
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: high
- falsified-by: A record whose one before is in another group.

### C2

- claim: A record whose path ends in `.kf` is an animation. Every other one is a group: its path is a folder, and nothing is played for it.
- tag: hypothesis
- source: none
- method: the records of [furniture-marks](../observations/furniture-marks.md) are of these two kinds, and all but one of those that others name as their group are of the second
- tried: rung 1, 2
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A path without that ending that the original plays.

### C3

- claim: The animations of a group stand in the order in which each names the one before it. Of several that name the same one, those of the plugin that comes later in the load order come first, each with all that follow it.
- tag: hypothesis
- source: none
- method: https://tes5edit.github.io/fopdoc/FalloutNV/Records/IDLE.html has the field and says nothing of an order, nor of several with the same one. Not measured. In the plugins of [furniture-marks](../observations/furniture-marks.md) 15 places are named by more than one
- tried: rung 1, 2
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two animations of two plugins without conditions after the same one, of which the original plays that of the earlier plugin.

### C4

- claim: The search goes through the tree from the top, in the order of C3. When the conditions of a group hold, what is in it is searched, and the first animation whose conditions hold is played. When there is none in it, the search goes on behind the group.
- tag: hypothesis
- source: none
- method: with this rule 97 of 100 marks of the placed furniture have a pose and a way to sit down, and those that belong together: see [furniture-marks](../observations/furniture-marks.md)
- tried: rung 1, 2
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Somebody of the original who sits in another pose than this rule gives, without a condition in it that draws lots.

### C5

- claim: `GetSitting` and `GetSleeping` give how far somebody is with a piece of furniture: 0 for who is on his feet, 1 for the pose in which he rests, 2 while he sits or lies down, 3 while he is there, and 4 while he gets up. The first is for a piece to sit or lean on and the second for one to lie on, and the other one gives 0.
- tag: hypothesis
- source: none
- method: https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html names the two functions and says nothing of what they give. The numbers with which the animations compare, by their files, in [furniture-marks](../observations/furniture-marks.md): with 1 stand the poses that repeat, with 2 those that move the root towards the seat, with 4 those that move it away. Nearly all other records, such as tasks and lines, compare with 3
- tried: rung 1, 2
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Another number from the console for somebody who has been sitting for a minute than 3.

### C6

- claim: `GetFurnitureMarkerID` gives the kind of the mark, `IsCurrentFurnitureRef` and `IsCurrentFurnitureObj` whether somebody is on this placed piece or on one of this record, `IsCurrentFurnitureObj` also for a list of records (`FLST`) when one of them is meant, `IsChild` whether his race has the mark for children, and `GetIsSex` whether he is a man for the parameter 0 and a woman for 1.
- tag: hypothesis
- source: none
- method: https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html has the names and the numbers. From the names. The poses for women are behind `GetIsSex` with 1. Of the 52 animations of New Vegas that ask `IsCurrentFurnitureObj` 30 name a piece of furniture and 22 another record; 16 of those were looked up, and each is a list of furniture
- tried: rung 1, 2
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A pose for a man that a woman has in the original, or the other way round.

### C7

- claim: The path of an animation counts from the folder `meshes`.
- tag: hypothesis
- source: none
- method: every file that a pose or a way in of [furniture-marks](../observations/furniture-marks.md) names is there
- tried: rung 1, 2
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A path that names a file from another folder.

### C8

- claim: `GetIsID` gives whether somebody is of this record, `GetEquipped` whether he wears this thing or one of this list, `GetRandomPercent` a whole number from 0 to 99, `IsWeaponOut` whether he has a weapon in his hands, and `GetSandman` whether somebody is about to kill him in his sleep.
- tag: hypothesis
- source: none
- method: https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html has the names and the numbers. From the names. The conditions of the animations compare `GetRandomPercent` with whole numbers, and the others with 0 and 1
- tried: rung 1, 2
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Another number from the console for somebody of whom it is seen.

## What a first version does

- It has the groups at the top that ask one of the two functions of C5 for something that is so for nobody on his feet. Three groups of the plugins do. Four animations at the top ask that somebody is not on a seat, such as a salute, and one group is for whoever stands.
- A function that nobody answers yet leaves its record out, and the event about sitting down names it. So a pose that comes later in the order can take its place.
- Which pose somebody has is found once, when he sits down. In the original small movements come after that, by lots and by time.

## Open questions

- When the original looks for the next one while somebody rests, and what the numbers for the length of a loop and for the pause before the next one count.
- What the numbers of `GetCurrentAIProcedure` mean. No page that can be read has them. The poses at a wall ask that it is not 44, so with the answer "nobody knows" people stand at a wall and do not lean on it.
- Which number `GetRandomPercent` gives when two records ask in the same moment. The first version gives both the same.
