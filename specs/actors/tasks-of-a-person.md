---
topic: tasks-of-a-person
system: actors
status: draft
---

# Tasks of a person: which one runs, when, and what it does

## Scope

What a person does is decided by a list of tasks (the pages call them AI packages, the record is PACK). This file says how the list is kept, how one task is taken from it, what a schedule and a place are, and what the kinds that a first version needs do. The layout of the record is in [layouts](../records/layouts.md), the conditions in [conditions-and-topics](../dialogue/conditions-and-topics.md), fights in [factions](factions.md).

## Sources

Pages read for this file. Each is cited by its live address; the saved copies are in the private archive
([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| fopdoc, NPC_ | https://tes5edit.github.io/fopdoc/FalloutNV/Records/NPC_.html | read 2026-12-25 |
| fopdoc, CREA | https://tes5edit.github.io/fopdoc/FalloutNV/Records/CREA.html | read 2026-12-25 |
| GECK Wiki, AddPackageAt | https://geckwiki.com/index.php?title=AddPackageAt&oldid=40440 | 2026-11-21 |
| GECK Wiki, RemovePackageAt | https://geckwiki.com/index.php?title=RemovePackageAt&oldid=31195 | 2026-11-21 |
| GECK Wiki, GetBasePackages | https://geckwiki.com/index.php?title=GetBasePackages&oldid=31205 | 2026-11-21 |
| fopdoc, ACBS | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/ACBS.html | read 2026-12-25 |
| GECK Wiki, GetActorTemplateFlag | https://geckwiki.com/index.php?title=GetActorTemplateFlag&oldid=38182 | 2026-11-21 |
| GECK Wiki, GetCurrentStablePackage | https://geckwiki.com/index.php?title=GetCurrentStablePackage&oldid=31202 | 2026-11-21 |
| GECK Wiki, GetInterruptPackage | https://geckwiki.com/index.php?title=GetInterruptPackage&oldid=31347 | 2026-11-21 |
| GECK Wiki, GetCurrentPackage | https://geckwiki.com/index.php?title=GetCurrentPackage&oldid=31201 | 2026-11-21 |
| GECK Wiki, OnPackageChange | https://geckwiki.com/index.php?title=OnPackageChange&oldid=32851 | 2026-11-21 |
| GECK Wiki, OnPackageStart | https://geckwiki.com/index.php?title=OnPackageStart&oldid=32853 | 2026-11-21 |
| GECK Wiki, OnPackageDone | https://geckwiki.com/index.php?title=OnPackageDone&oldid=32852 | 2026-11-21 |
| fopdoc, PACK | https://tes5edit.github.io/fopdoc/FalloutNV/Records/PACK.html | read 2026-12-25 |
| GECK Wiki, Quest and Dialogue Tutorial | https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382 | 2026-11-21 |
| fopdoc, CTDA | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html | read 2026-12-25 |
| GECK Wiki, GetPackageLocation | https://geckwiki.com/index.php?title=GetPackageLocation&oldid=21265 | 2026-11-21 |
| GECK Wiki, GetPackageLocationRadius | https://geckwiki.com/index.php?title=GetPackageLocationRadius&oldid=21267 | 2026-11-21 |
| GECK Wiki, GetPackageTargetDistance | https://geckwiki.com/index.php?title=GetPackageTargetDistance&oldid=21268 | 2026-11-21 |
| fopdoc, REFR | https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html | read 2026-12-25 |
| fopdoc, ACHR | https://tes5edit.github.io/fopdoc/FalloutNV/Records/ACHR.html | read 2026-12-25 |
| GECK Wiki, Bethsoft Tutorial NPC population | https://geckwiki.com/index.php?title=Bethsoft_Tutorial_NPC_population&oldid=34424 | 2026-11-21 |
| GECK Wiki, GetPackageFlag | https://geckwiki.com/index.php?title=GetPackageFlag&oldid=31605 | 2026-11-21 |
| GECK Wiki, TravelToRef | https://geckwiki.com/index.php?title=TravelToRef&oldid=16380 | 2026-11-21 |
| GECK Wiki, GetTargetUnreachable | https://geckwiki.com/index.php?title=GetTargetUnreachable&oldid=33005 | 2026-11-21 |
| fopdoc, IDLM | https://tes5edit.github.io/fopdoc/FalloutNV/Records/IDLM.html | read 2026-12-25 |
| GECK Wiki, GetIdleMarkerTraitNumeric | https://geckwiki.com/index.php?title=GetIdleMarkerTraitNumeric&oldid=30546 | 2026-11-21 |
| GECK Wiki, Settings | https://geckwiki.com/index.php?title=Settings&oldid=34339 | 2026-11-21 |
| GECK Wiki, Stats List | https://geckwiki.com/index.php?title=Stats_List&oldid=35783 | 2026-11-21 |
| GECK Wiki, GetRunSpeed | https://geckwiki.com/index.php?title=GetRunSpeed&oldid=21309 | 2026-11-21 |
| GECK Wiki, GetActorsByProcessingLevel | https://geckwiki.com/index.php?title=GetActorsByProcessingLevel&oldid=35517 | 2026-11-21 |

## What a first version needs

A game in which people stand, travel, patrol and wander needs these claims, in this order:

| Behaviour | Claims | Still a hypothesis in it |
| --- | --- | --- |
| The game picks a task | C1, C2, C3, C4, C8, C9, C10 | C3, C4, C9 |
| Somebody stands | C5 | C5 |
| Somebody travels | C11, C15, C19, C20, C21, C28 | C21 |
| Somebody patrols | C13, C24, C25, C26 | none |
| Somebody wanders | C11, C22 | C22 |
| Somebody eats, sleeps or uses a thing at a piece of furniture | C11, C14, C20, C31, C32, C33 | C32, C33 |

A hypothesis here is also the choice for a first version: build it as it is written, in one place, until its request is answered. No page gives a speed (C28), so a first version picks its own for walking and running and marks them as its own. The way over the ground, also through a door, is in [ground-for-paths](../world/ground-for-paths.md). What can wait: the marks for doors and talk (C16, C17), Sandbox with its furniture (C23, C27), Follow and the kinds that are left (C18), these three at a place that is no piece of furniture (C33), and people far away (C30): until then a person whose cell comes to life starts at his place in the plugin, unless the place of his task is a piece of furniture. Then he starts on it.

## Claims

**The list of a person**

### C1

- claim: The record of a person or a creature names any number of tasks, each by the form id of a PACK record. They stand in an order that counts: a script can put a task at a place of the list, the tasks from there on then move one place up, and the place -1 is the end.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/NPC_.html
- method: read 2026-12-25; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/CREA.html (read 2026-12-25), https://geckwiki.com/index.php?title=AddPackageAt&oldid=40440 (saved 2026-11-21), https://geckwiki.com/index.php?title=RemovePackageAt&oldid=31195 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A task that a script put at place 0 and that is not the first one when the list is read back.

### C2

- claim: The list that a person starts with stands in his base record, so all copies of him start with the same one. A script changes the list of one person; whether the other copies change with him the pages do not say. A person made from a template takes the list of the template when the bit 0x20 of its template flags is set.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBasePackages&oldid=31205
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/ACBS.html (read 2026-12-25), https://geckwiki.com/index.php?title=GetActorTemplateFlag&oldid=38182 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two copies of one base record that read back different lists in a new game, or a person with the bit who follows his own list.

### C3

- claim: The game goes through the list from the first task to the last and takes the first one whose schedule holds and whose conditions pass. It does not look at the tasks behind it.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-task-choice](../observations/actor-task-choice.md)
- tried: rung 1: the pages show that the place in the list counts and state no rule. The page AI Package and the pages of the kinds are not saved.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person who runs the second task of the list while the schedule and the conditions of the first hold.

### C4

- claim: The choice is made again when the running task is done, when a script asks for it, and by itself every few seconds of real time. When it gives the running task again, that task goes on where it was.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-task-choice](../observations/actor-task-choice.md)
- tried: rung 1: no saved page says when the list is looked at. The page EvaluatePackage is not saved.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person whose first task comes to hold and who still runs the second one minutes later, without a script.

### C5

- claim: A person for whom no task of the list holds stands where he is, keeps his direction and looks again at the next choice.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-task-choice](../observations/actor-task-choice.md)
- tried: rung 1: one tutorial empties the list of a person and then adds a task, and does not say what the empty list does.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person with an empty list who walks.

### C6

- claim: A task of the list and a task that interrupts it are kept apart. A fight and a conversation interrupt: they take the place of the task for a time, and the task of the list can still be read while they last.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCurrentStablePackage&oldid=31202
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetInterruptPackage&oldid=31347 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetCurrentPackage&oldid=31201 (saved 2026-11-21), https://geckwiki.com/index.php?title=OnPackageChange&oldid=32851 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person in a fight whose stable task reads back as the fight.

### C7

- claim: A script is told of three moments: once when a task starts, once when another task takes its place, and once when it is done. An interruption is no change, and the same task chosen again after it was done is no change either.
- tag: documented
- source: https://geckwiki.com/index.php?title=OnPackageStart&oldid=32853
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=OnPackageChange&oldid=32851 (saved 2026-11-21), https://geckwiki.com/index.php?title=OnPackageDone&oldid=32852 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The block for a change that runs when a conversation starts.

**When a task may run**

### C8

- claim: The schedule of a task has five numbers: month, day of the week, date, time and duration. The day of the week is -1 for any day, 0 to 6 for Sunday to Saturday, 7 for the weekdays, 8 for the weekend, 9 for Monday, Wednesday and Friday, and 10 for Tuesday and Thursday. A task for any time with a duration of 0 is active all the time. The page does not say which number means any month, any date or any time.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/PACK.html
- method: read 2026-12-25; also read https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A task with day 7 that starts on a Sunday, or a task in the data files with a day outside of -1 to 10.

### C9

- claim: The time is the full hour of the game clock at which a task may begin, and the duration counts hours of that clock. The schedule holds from that hour until the duration is over, also past midnight into a day on which the task may not begin. Only a task for any time with a duration of 0 has no end (C8). A person who comes late, for instance because his cell was not loaded, still takes the task until then.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-task-schedule](../observations/actor-task-schedule.md)
- tried: rung 1: the record page gives the five numbers without a unit. The layouts that this repository ships call the duration one in hours; that name comes from another project and is no proof.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A task from 22 with a duration of 8 that is not chosen at 3 in the night.

### C10

- claim: A task has a list of conditions with the same fields as those of dialogue, so what [conditions-and-topics](../dialogue/conditions-and-topics.md) says of them is taken to hold here too: the comparison, the marks, and on whom each one runs.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/PACK.html
- method: read 2026-12-25; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html (read 2026-12-25)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A condition that passes in dialogue and fails, with the same person and the same numbers, as the condition of a task.

**Where, and what with**

### C11

- claim: A task has a place and may have a second one. A place is a kind, a value and a radius. The kinds: 0 near a given reference, 1 in a given cell, 2 near where the person is now, 3 near where the editor put him, 4 near a thing of a given base form, 5 near a thing of a given type, 6 near his linked reference, 7 at the place of the task itself.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/PACK.html
- method: read 2026-12-25; also read https://geckwiki.com/index.php?title=GetPackageLocation&oldid=21265 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetPackageLocationRadius&oldid=21267 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A task in the data files with a place of another kind, or a person with kind 3 who gathers round the point where he was when the task began.

### C12

- claim: A task may have a target and a second one: 0 one given reference, 1 a thing of a given base form, 2 a thing of one of 30 types, 3 the linked reference. One number goes with it, which is a distance for some kinds of task and a count of things for others.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/PACK.html
- method: read 2026-12-25; also read https://geckwiki.com/index.php?title=GetPackageTargetDistance&oldid=21268 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A target of another kind in the data files.

### C13

- claim: A placed person, marker or piece of furniture names at most one linked reference. On a person it points to a marker of his patrol; on a marker it points to the next marker.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html
- method: read 2026-12-25; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/ACHR.html (read 2026-12-25), https://geckwiki.com/index.php?title=Bethsoft_Tutorial_NPC_population&oldid=34424 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A placed reference with two linked references.

**Kinds and marks**

### C14

- claim: The kinds of task by number: 0 Find, 1 Follow, 2 Escort, 3 Eat, 4 Sleep, 5 Wander, 6 Travel, 7 Accompany, 8 Use Item At, 9 Ambush, 10 Flee Not Combat, 12 Sandbox, 13 Patrol, 14 Guard, 15 Dialogue, 16 Use Weapon. The number 11 has no name.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/PACK.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A task in the data files of another kind than these.

### C15

- claim: The marks of any task that change what a person does, as bits of 32: 0x2 must reach its place, 0x4 must be completed, 0x200 goes on while the player is near, 0x400 once a day, 0x2000 always run, 0x20000 always sneak, 0x40000 may swim, 0x80000 may drop from a height, 0x200000 without a weapon, 0x400000 fight only in defence, 0x800000 with the weapon in hand, 0x1000000 no idle animations, 0x4000000 goes on during a fight, 0x8000000 is not alarmed by a fight. For 0x100000 two pages disagree: the head does not turn to others on one, no armour on the other. Both are kept.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/PACK.html
- method: read 2026-12-25; also read https://geckwiki.com/index.php?title=GetPackageFlag&oldid=31605 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person who walks on his way in a task with 0x2000.

### C16

- claim: Six marks lock (0x8, 0x10, 0x20) and unlock (0x40, 0x80, 0x100) doors at the start of the task, at its end and at its place. The original does not ask who owns the door, which [engine-bugs-open](../original-faults/engine-bugs-open.md) C12 lists as a fault.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/PACK.html
- method: read 2026-12-25; also read https://geckwiki.com/index.php?title=GetPackageFlag&oldid=31605 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A door that is still open after a person with 0x20 has arrived at it.

### C17

- claim: A second set of 16 marks says how a person deals with others during the task: 0x1 greets the player, 0x2 talks with others now and then, 0x4 comments on fights, 0x10 reacts to what the player does, 0x20 comments on being hit by friends, 0x40 warns by the aggro radius, 0x80 idle talk, 0x100 avoids radiation. The mark 0x1000 of the first set leaves this set out.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/PACK.html
- method: read 2026-12-25; also read https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person in a task without 0x2 who begins to talk with a neighbour by himself.

### C18

- claim: A third set of marks means something else for each kind. For Wander and Sandbox: 0x1 does not eat, 0x2 does not sleep, 0x4 does not talk, 0x8 uses no idle markers, 0x10 uses no furniture, 0x20 does not walk about. For Guard 0x4 stays near the reference, for Ambush 0x1 hides, for Use Item At 0x2 sits down. Two kinds have a distance besides: Follow the one at which the person starts to come after the target, Escort one of its own.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/PACK.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person in a Sandbox with 0x10 who sits down on a chair.

**What the kinds do**

### C19

- claim: In a Travel a person goes to a place, walking, or running or sneaking when told so. A Travel that a script forces on him reaches only what he can walk to without a door into another cell; the page does not say this of a Travel from the list, and [actor-path-door](../observations/actor-path-door.md) tries one that leads through a door.
- tag: documented
- source: https://geckwiki.com/index.php?title=TravelToRef&oldid=16380
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person who does not move in a Travel to a place he can walk to.

### C20

- claim: A task can be done in two ways: it reached what it was for, or it failed, because there was no way, because too few things of the wanted kind were found, or because its duration was over. The marks 0x2 and 0x4 take the failure away. Wander, Sleep and Eat are never done. That somebody finds no way to his target can be asked for each person.
- tag: documented
- source: https://geckwiki.com/index.php?title=OnPackageDone&oldid=32852
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetTargetUnreachable&oldid=33005 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A Wander that reports that it is done.

### C21

- claim: A Travel is done as soon as the person is inside the radius of its place, and with a radius of 0 when he stands on the point. The choice is made again at that moment. When it gives the same Travel again, he stays standing.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-task-arrival](../observations/actor-task-arrival.md)
- tried: rung 1: the pages speak of done and not of the distance at which it is. The page Travel Package is not saved.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person who walks on to the middle of a place with a radius of 500.

### C22

- claim: A person in a Wander picks a point of the ground inside the radius of the place at random, walks there, stands for some seconds and picks the next. With a radius of 0 he stands.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-task-wander](../observations/actor-task-wander.md)
- tried: rung 1: an example sets a Wander with a radius of 50 around the place in the editor, and does not say how he moves. The page Wander Package is not saved.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person whose stops lie outside of the radius, or who never stands.

### C23

- claim: In a Sandbox a person walks about in the area of the task and uses furniture and idle markers within 512 units of where he is at that moment. With nothing to use he walks about or stands. A piece of furniture is entered from marked sides, and there has to be ground for paths at that side.
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_NPC_population&oldid=34424
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html (read 2026-12-25); 512 is called the default there; the REFR page has the mark that keeps a reference out of this
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person who goes to a chair 1,000 units away while he stands in a Sandbox with the default distance.

### C24

- claim: A Patrol follows markers that are linked one to the next. The person may be linked to any of them. When he appears in the world he begins at the marker nearest to him; the point where he stood is none of the points.
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_NPC_population&oldid=34424
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person linked to the third marker who walks to it first although the first is nearer.

### C25

- claim: At a marker he waits for the idle time of the marker in seconds, turned the way the marker points, and then goes on. Without an idle time he goes through without a stop. A marker of the kind idle marker gives him animations for the time that he waits.
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_NPC_population&oldid=34424
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html (read 2026-12-25)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A wait of another length than the idle time at a marker without an animation.

### C26

- claim: When the last marker links to none, he goes back through the same markers in the other order, and so on from end to end. When the last one links to the first, he goes round. This goes on until a fight or another command interrupts it. The record of a task has a mark for a patrol that repeats; the tutorial does not speak of it, so what a patrol without it does at the last marker is open.
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_NPC_population&oldid=34424
- method: read; page saved 2026-11-21; the mark stands on the record page of PACK, https://tes5edit.github.io/fopdoc/FalloutNV/Records/PACK.html (read 2026-12-25)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person who stops for good at the last marker of an open chain in a patrol that repeats.

### C27

- claim: An idle marker holds a list of animations, a time in seconds between them, and two marks: 0x1 plays them in their order, 0x4 plays them once. A task can hold such a list of its own.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/IDLM.html
- method: read 2026-12-25; also read https://geckwiki.com/index.php?title=GetIdleMarkerTraitNumeric&oldid=30546 (saved 2026-11-21), https://tes5edit.github.io/fopdoc/FalloutNV/Records/PACK.html (read 2026-12-25)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An idle marker with 0x1 whose animations come in another order.

**Speed, and people far away**

### C28

- claim: The speed of a person is a base speed times his Speed Mult ([actor-values](actor-values.md)), with settings that multiply it when he runs, when he sneaks, when he has no weapon in hand, and with one or two crippled legs. The names are known and the values are not on any saved page.
- tag: documented
- source: https://geckwiki.com/index.php?title=Settings&oldid=34339
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Stats_List&oldid=35783 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetRunSpeed&oldid=21309 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A running person whose measured speed does not change with fMoveRunMult.

### C29

- claim: People are worked on at four levels: 0 those in the loaded cells round the player, 1 those in cells he left a short time ago and that are still in memory, 2 those in interiors behind the doors of the loaded cells, 3 all others, which are by far the most.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorsByProcessingLevel&oldid=35517
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person in the cell of the player who is not at level 0.

### C30

- claim: A person who is not at level 0 is not walked. When his cell is loaded he is at the place at which his schedule has him at that hour, and a patrol starts again from the nearest marker.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-task-unloaded](../observations/actor-task-unloaded.md)
- tried: rung 1: no page says it. [engine-bugs-open](../original-faults/engine-bugs-open.md) C11 lists as a fault that Sleep, Find, Patrol and Eat do not put a person at their place unless the player is in the cell, comes through a door or travels fast, so it holds at most for the other kinds.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person who is met half way between two places, at the point that his speed and the time give.

### C31

- claim: A task whose place is a piece of furniture, as the reference that it names or as the linked one of the person, and whose radius is 0, has the person on that piece. He takes a mark of it that nobody else has. When his cell is loaded in the hours of the task he is there already.
- tag: hypothesis
- source: none
- method: in the plugins of [furniture-marks](../observations/furniture-marks.md) people whose only task is of this kind are put 46 to 81 units beside poles, which nobody walks onto. Where they are in the original is part of the request [actor-task-unloaded](../observations/actor-task-unloaded.md)
- tried: rung 1, 2
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Such a person of the original who stands beside his chair in the first frame, or two of them on one mark.

### C32

- claim: A task of the kinds Eat, Sleep and Use Item At whose place is a piece of furniture — the reference that it names, or the linked reference of the person — has the person on a free mark of it, turned as the mark says, one person to each mark, in the use that the piece has. The radius of the place does not make an area around the piece for these kinds: one whose task names a bed with a radius of 200 is on the bed. When his cell is loaded in the hours of the task he is on the mark at once, and when the task ends, by its hours or because its conditions no longer hold, he gets up and the mark is free. A piece that is switched off is left alone: the task is not taken while it is off, and somebody on it gets up when the tasks are asked again.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-task-sleep-eat](../observations/actor-task-sleep-eat.md). The pages Sleep Package, Eat Package and Use Item At Package of the GECK Wiki were tried on 2027-01-02 and did not open: the site refuses automated reads, and no saved copy could be read either. Nothing was taken from them or from memory.
- tried: rung 1 (the pages did not open)
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Such a person of the original who stands beside his bed while his task names it, one who is not on the mark in the first frame of his cell, or two of them on one mark.

### C33

- claim: A task of the kinds Eat, Sleep and Use Item At whose place is not a piece of furniture is left out by a first version, and the person stays where he is, as with a task that nobody can do yet. A Sleep that looks for a bed by itself within its radius, and an Eat that looks for a seat and food, have a place of the kind 4 or 5; which one of several things he takes is not known, and what he does at a place that is no piece of furniture is not known either.
- tag: hypothesis
- source: none
- method: not measured yet; how a person chooses among the things near him is asked in [actor-task-wander](../observations/actor-task-wander.md), and what these kinds do at such a place in [actor-task-sleep-eat](../observations/actor-task-sleep-eat.md). The pages of the three kinds did not open, as C32 says.
- tried: rung 1 (the pages did not open)
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person of the original who takes a task of these kinds at a place that is no piece of furniture and does something there that can be named, or who takes one of two beds within the radius by a rule that can be stated.

## Open questions

- In which order the list is searched, and how often (C3, C4, C5). This decides how the whole system is built. Request: [actor-task-choice](../observations/actor-task-choice.md).
- What the hour and the duration count, which number means any, and what a task does that runs past midnight (C8, C9). Request: [actor-task-schedule](../observations/actor-task-schedule.md).
- At which distance a Travel is done, what a person does then, and how fast he walks and runs (C21, C28). Request: [actor-task-arrival](../observations/actor-task-arrival.md).
- What a person does at the end of a patrol that does not repeat, and where he goes on after a fight (C24, C26). Request: [actor-task-patrol](../observations/actor-task-patrol.md).
- How far and how often a person in a Wander moves, and how a Sandbox chooses among the things near him (C22, C23). Request: [actor-task-wander](../observations/actor-task-wander.md).
- What happens to the people whose cell is not loaded (C30), and what somebody does whose chair is taken (C31). The first version leaves him where he is. Request: [actor-task-unloaded](../observations/actor-task-unloaded.md).
- What a task of the kinds Eat, Sleep and Use Item At does at a piece of furniture whose radius is above 0, and what somebody does when the hours of such a task are over (C32). Request: [actor-task-sleep-eat](../observations/actor-task-sleep-eat.md).
- Which bed a Sleep takes when several are within its radius, and what these kinds do at a place that is no piece of furniture (C33). Requests: [actor-task-wander](../observations/actor-task-wander.md) and [actor-task-sleep-eat](../observations/actor-task-sleep-eat.md).
- What the mark 0x100000 is (C15). It concerns looks alone, so it has no request.
- Whether a task that was interrupted starts from its beginning or goes on. The page on the change says that it is replaced only for a time. For a patrol it is part of [actor-task-patrol](../observations/actor-task-patrol.md).
- What the hours of the meals and of sleep in a Sandbox are: the settings for breakfast, lunch, dinner and sleep are known by name (GECK Wiki, Settings), their values are not.
- Wanted pages of the GECK Wiki, none of them saved: AI Package, Category:Packages with its flags, AI Packages Tab, the pages Travel, Patrol, Wander, Sandbox, Guard, Follow, Escort, Find, Eat, Sleep, Ambush, Use Item At and Dialogue Package, EvaluatePackage, ResetAI, AddScriptPackage, GetCurrentAIProcedure, Movement Settings and ISandBoxPreventRepeatedActionTime. The record page of UESP and the wikis of the later editors refused to open. On 2027-01-02 the pages Sleep Package, Eat Package and Use Item At Package were tried again: the site refused automated reads and no saved copy of them could be read either, so nothing was taken from them.
