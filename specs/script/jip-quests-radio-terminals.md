---
topic: jip-quests-radio-terminals
system: script
status: draft
---

# JIP LN NVSE script functions: quests and objectives, radio references, terminals and single names

## Scope

The functions of the JIP LN plugin that the register files first under the families Quest, Radio, Savebaked, Terminal, Time, Troll and VATS, and the one name without a family. 34 names.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetActiveQuest | https://geckwiki.com/index.php?title=GetActiveQuest | 2026-11-21 |
| GECK Wiki, ClearActiveQuest | https://geckwiki.com/index.php?title=ClearActiveQuest | 2026-11-21 |
| GECK Wiki, GetQuests | https://geckwiki.com/index.php?title=GetQuests | 2026-11-21 |
| GECK Wiki, FailQuest | https://geckwiki.com/index.php?title=FailQuest | 2026-11-21 |
| GECK Wiki, GetQuestFlag | https://geckwiki.com/index.php?title=GetQuestFlag | 2026-11-21 |
| GECK Wiki, SetQuestFlag | https://geckwiki.com/index.php?title=SetQuestFlag | 2026-11-21 |
| GECK Wiki, SetStageAlt | https://geckwiki.com/index.php?title=SetStageAlt | 2026-11-21 |
| GECK Wiki, GetQuestObjectives | https://geckwiki.com/index.php?title=GetQuestObjectives | 2026-11-21 |
| GECK Wiki, GetActiveObjectives | https://geckwiki.com/index.php?title=GetActiveObjectives | 2026-11-21 |
| GECK Wiki, GetObjectiveText | https://geckwiki.com/index.php?title=GetObjectiveText | 2026-11-21 |
| GECK Wiki, SetObjectiveText | https://geckwiki.com/index.php?title=SetObjectiveText | 2026-11-21 |
| GECK Wiki, GetObjectiveTargets | https://geckwiki.com/index.php?title=GetObjectiveTargets | 2026-11-21 |
| GECK Wiki, GetObjectiveHasTarget | https://geckwiki.com/index.php?title=GetObjectiveHasTarget | 2026-11-21 |
| GECK Wiki, AddObjectiveTarget | https://geckwiki.com/index.php?title=AddObjectiveTarget | 2026-11-21 |
| GECK Wiki, RemoveObjectiveTarget | https://geckwiki.com/index.php?title=RemoveObjectiveTarget | 2026-11-21 |
| GECK Wiki, SetObjectiveNthTarget | https://geckwiki.com/index.php?title=SetObjectiveNthTarget | 2026-11-21 |
| GECK Wiki, IsRadioRef | https://geckwiki.com/index.php?title=IsRadioRef | 2026-11-21 |
| GECK Wiki, GetRadioBroadcastType | https://geckwiki.com/index.php?title=GetRadioBroadcastType | 2026-11-21 |
| GECK Wiki, SetRadioBroadcastType | https://geckwiki.com/index.php?title=SetRadioBroadcastType | 2026-11-21 |
| GECK Wiki, GetRadioRadius | https://geckwiki.com/index.php?title=GetRadioRadius | 2026-11-21 |
| GECK Wiki, SetRadioRadius | https://geckwiki.com/index.php?title=SetRadioRadius | 2026-11-21 |
| GECK Wiki, GetRadioStatic | https://geckwiki.com/index.php?title=GetRadioStatic | 2026-11-21 |
| GECK Wiki, SetRadioStatic | https://geckwiki.com/index.php?title=SetRadioStatic | 2026-11-21 |
| GECK Wiki, GetRadioPosRef | https://geckwiki.com/index.php?title=GetRadioPosRef | 2026-11-21 |
| GECK Wiki, SetRadioPosRef | https://geckwiki.com/index.php?title=SetRadioPosRef | 2026-11-21 |
| GECK Wiki, GetTerminalLock | https://geckwiki.com/index.php?title=GetTerminalLock | 2026-11-21 |
| GECK Wiki, GetPasswordNote | https://geckwiki.com/index.php?title=GetPasswordNote | 2026-11-21 |
| GECK Wiki, SetPasswordNote | https://geckwiki.com/index.php?title=SetPasswordNote | 2026-11-21 |
| GECK Wiki, AddNoteNS | https://geckwiki.com/index.php?title=AddNoteNS | 2026-11-21 |
| GECK Wiki, AttachAshPileEx | https://geckwiki.com/index.php?title=AttachAshPileEx | 2026-11-21 |
| GECK Wiki, GetSessionTime | https://geckwiki.com/index.php?title=GetSessionTime | 2026-11-21 |
| GECK Wiki, GetVATSTargets | https://geckwiki.com/index.php?title=GetVATSTargets | 2026-11-21 |
| GECK Wiki, PickFromList | https://geckwiki.com/index.php?title=PickFromList | 2026-11-21 |
| GECK Wiki, FreePlayer | https://geckwiki.com/index.php?title=FreePlayer | 2026-11-21 |

## Claims

**Quests**

### C1

- claim: `GetActiveQuest` takes nothing and returns the player's active quest; the page says it exists only for New Vegas. `ClearActiveQuest` takes nothing, clears the active quest and with it the quest targets on the map and the compass; the page files it among the functions whose effect is kept in the save. `GetQuests` takes ShowCompletedQuests (optional) and returns an array of the active quests, or of the completed quests when the argument is 1; failed quests are not filtered out of the result. `FailQuest` takes QuestID and marks that quest as failed; it came from an older plugin for Fallout 3.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActiveQuest
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ClearActiveQuest (saved 2026-11-21), https://geckwiki.com/index.php?title=GetQuests (saved 2026-11-21), https://geckwiki.com/index.php?title=FailQuest (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetQuests` with no argument returns a quest that is completed.

### C2

- claim: `GetQuestFlag` takes quest and flagID (0 to 7) and returns 1 or 0; `SetQuestFlag` takes the same and newValue (0 or 1). The ids are 0 is running, 1 is completed, 2 allow repeated conversation topics, 3 allow repeated stages, 4 set running on reset, 5 is shown in the Pip-Boy, 6 is failed, 7 unknown. What the editor calls start game enabled is flags 0 and 4 together. The setter's page gives the reason the function exists: a quest's flags are stored in the save the first time the quest is loaded in a game, so a later change in the plugin file does not reach existing saves.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetQuestFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetQuestFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetQuestFlag` with id 1 on a completed quest returns 0.

### C3

- claim: `SetStageAlt` takes quest and stage. It can move a quest backwards: where the base game's `SetStage` leaves the number `GetStage` reports untouched when asked for a lower stage, this one makes `GetStage` report the stage given. In every other respect it is `SetStage`. Its effect is kept in the save.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetStageAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetStageAlt` with stage 20 on a quest at stage 50, `GetStage` returns 50.

**Objectives**

### C4

- claim: `GetQuestObjectives` takes quest and ShowCompletedObjectives and returns an array of the quest's visible objectives: the active ones with 0, the completed ones with 1. `GetActiveObjectives` takes nothing and returns an array of the active objectives. `GetObjectiveText` takes quest and objectiveIndex and returns the objective's display text as a string. `SetObjectiveText` takes quest, objectiveIndex and displayText, a format string followed by up to 20 values for its format specifiers.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetQuestObjectives
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetActiveObjectives (saved 2026-11-21), https://geckwiki.com/index.php?title=GetObjectiveText (saved 2026-11-21), https://geckwiki.com/index.php?title=SetObjectiveText (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetObjectiveText` right after `SetObjectiveText` on the same objective returns the earlier text.

### C5

- claim: The target functions take quest and objectiveIndex first. `GetObjectiveTargets` returns an array of the references that are targets of the objective. `GetObjectiveHasTarget` takes targetRef as third argument and returns 1 when it is one of them, else 0. `AddObjectiveTarget` and `RemoveObjectiveTarget` take targetRef and add or remove it; both pages require the objective to be displayed already, and the adding function is for scripts only. `SetObjectiveNthTarget` takes targetIndex and targetRef and replaces the target at that index.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetObjectiveTargets
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetObjectiveHasTarget (saved 2026-11-21), https://geckwiki.com/index.php?title=AddObjectiveTarget (saved 2026-11-21), https://geckwiki.com/index.php?title=RemoveObjectiveTarget (saved 2026-11-21), https://geckwiki.com/index.php?title=SetObjectiveNthTarget (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `AddObjectiveTarget` on a displayed objective, `GetObjectiveHasTarget` for the same reference returns 0.

**Radio references**

### C6

- claim: The radio functions are called on a reference of a talking activator and came from an older plugin for Fallout 3. `IsRadioRef` tells whether the reference is a radio, meaning its base form has the radio station mark; an actor made to broadcast with `SetNPCRadio` or an activator that plays a radio does not count. `GetRadioBroadcastType` returns 0 radius, 1 everywhere, 2 worldspace and linked interiors, 3 linked interiors, 4 current cell; `SetRadioBroadcastType` takes broadcastType.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsRadioRef
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetRadioBroadcastType (saved 2026-11-21), https://geckwiki.com/index.php?title=SetRadioBroadcastType (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `IsRadioRef` returns true for an actor that broadcasts through `SetNPCRadio`.

### C7

- claim: For a radio of the radius type, `GetRadioRadius` returns the radius as a float and `SetRadioRadius` takes radius; `GetRadioStatic` returns the static as a percentage and `SetRadioStatic` takes percent; `GetRadioPosRef` returns the reference that marks the broadcast's position outdoors and `SetRadioPosRef` takes positionReference. A radio placed in an exterior cell may have no such reference and then counts from its own position; in that case `GetRadioPosRef` returns no valid reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRadioRadius
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetRadioRadius (saved 2026-11-21), https://geckwiki.com/index.php?title=GetRadioStatic (saved 2026-11-21), https://geckwiki.com/index.php?title=SetRadioStatic (saved 2026-11-21), https://geckwiki.com/index.php?title=GetRadioPosRef (saved 2026-11-21), https://geckwiki.com/index.php?title=SetRadioPosRef (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetRadioStatic` right after `SetRadioStatic 37.3` returns another number.

**Terminals and notes**

### C8

- claim: `GetTerminalLock` is called on a terminal reference or takes terminal, a base form, and returns the lock level stored in the terminal's base form whether or not the terminal is locked now, in the numbering of `GetLockLevel`. `GetPasswordNote` in the same either-or way returns the note that serves as the terminal's password; `SetPasswordNote` takes note and then terminal. `AddNoteNS` takes note and gives the player the note as the base game's `AddNote` does, without the corner message; it is for scripts only and its effect is kept in the save.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetTerminalLock
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetPasswordNote (saved 2026-11-21), https://geckwiki.com/index.php?title=SetPasswordNote (saved 2026-11-21), https://geckwiki.com/index.php?title=AddNoteNS (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `AddNoteNS` shows a corner message.

**Ash piles**

### C9

- claim: `AttachAshPileEx` is called on an actor and takes activator, a base form. It attaches an ash pile to the actor as the base game's `AttachAshPile` does, built from the given activator, so that mods can use ash piles of their own beside the two the game has. The activator has to be marked as an ash pile with `MarkActivatorAshPile` first. The page files the function among those whose effect is kept in the save.
- tag: documented
- source: https://geckwiki.com/index.php?title=AttachAshPileEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `AttachAshPileEx` with an activator never marked by `MarkActivatorAshPile` gives a working ash pile.

**Single names**

### C10

- claim: `GetSessionTime` takes nothing and returns as a float how many seconds the current game session has lasted. `GetVATSTargets` takes nothing and returns an array of every reference that can be targeted in the VATS mode that is open. `PickFromList` is called on a reference and takes list, SearchStartPos (optional, default 0) and SearchHowMany (optional); it returns the first form of the list that is in the reference's inventory, or 0 when none is. The start position skips that many forms at the head of the list and the count limits how many forms are tried from there.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetSessionTime
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetVATSTargets (saved 2026-11-21), https://geckwiki.com/index.php?title=PickFromList (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `PickFromList` with start position 5 returns a form that sits at index 2 of the list.

### C11

- claim: `FreePlayer`, also `GoodbyeWorldspace`, takes nothing. Its page is a joke entry in a family of one: calling it destroys the player character and so ends the game abnormally, and the page tells authors never to use it.
- tag: documented
- source: https://geckwiki.com/index.php?title=FreePlayer
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The page gives a use for the function in a mod.

## Compatibility notes

This project's remarks, not claims of the pages. `FreePlayer` needs no faithful rebuild: a rebuilt engine can accept the name and end the session cleanly, or refuse it; that is a decision for the owner, not a compatibility need.

## Open questions

- Does `GetQuestObjectives` treat its second argument as optional? The syntax line does not mark it.
- What does "session" mean for `GetSessionTime`: since the program started, or since the save was loaded?
