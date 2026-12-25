---
topic: stages-and-objectives
system: quests
status: draft
---

# Quests: running, stages and objectives

## Scope

When a quest runs, stops, is completed or failed, what setting a stage does, and how objectives are shown and finished. How often a script of any kind runs, and what a result script is, is in [language-script-types-and-blocks](../script/language-script-types-and-blocks.md). The lines of dialogue that belong to a quest, and the conditions of a quest, are in [conditions-and-topics](../dialogue/conditions-and-topics.md). Rewards and the pages of the Pip-Boy are not here.

## Sources

Pages read for this file. Each is cited by its live address; the saved copies of the wiki pages are in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetQuestFlag | https://geckwiki.com/index.php?title=GetQuestFlag&oldid=38689 | 2026-11-21 |
| GECK Wiki, Quest and Dialogue Tutorial | https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382 | 2026-11-21 |
| fopdoc, QUST | https://tes5edit.github.io/fopdoc/FalloutNV/Records/QUST.html | read 2026-12-24 |
| GECK Wiki, SetQuestFlag | https://geckwiki.com/index.php?title=SetQuestFlag&oldid=38688 | 2026-11-21 |
| GECK Wiki, Quest scripts | https://geckwiki.com/index.php?title=Quest_scripts&oldid=31536 | 2026-11-21 |
| GECK Wiki, GetQuestCompletedAlt | https://geckwiki.com/index.php?title=GetQuestCompletedAlt&oldid=33270 | 2026-11-21 |
| GECK Wiki, GetQuests | https://geckwiki.com/index.php?title=GetQuests&oldid=33253 | 2026-11-21 |
| GECK Wiki, SetQuestDelay | https://geckwiki.com/index.php?title=SetQuestDelay&oldid=39437 | 2026-11-21 |
| GECK Wiki, Bethsoft Tutorial Basic Quest | https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Basic_Quest&oldid=35638 | 2026-11-21 |
| GECK Wiki, SetOnQuestStageEventHandler | https://geckwiki.com/index.php?title=SetOnQuestStageEventHandler&oldid=23746 | 2026-11-21 |
| GECK Wiki, SetStageAlt | https://geckwiki.com/index.php?title=SetStageAlt&oldid=32203 | 2026-11-21 |
| GECK Wiki, GetQuestObjectives | https://geckwiki.com/index.php?title=GetQuestObjectives&oldid=31228 | 2026-11-21 |
| GECK Wiki, ClearActiveQuest | https://geckwiki.com/index.php?title=ClearActiveQuest&oldid=34078 | 2026-11-21 |
| GECK Wiki, GetActiveQuest | https://geckwiki.com/index.php?title=GetActiveQuest&oldid=40600 | 2026-11-21 |
| GECK Wiki, AddObjectiveTarget | https://geckwiki.com/index.php?title=AddObjectiveTarget&oldid=40734 | 2026-11-21 |
| GECK Wiki, RemoveObjectiveTarget | https://geckwiki.com/index.php?title=RemoveObjectiveTarget&oldid=40733 | 2026-11-21 |

## Claims

**The states of a quest**

### C1

- claim: A quest has these states, each with a mark of its own: it is running (0), it is completed (1), its conversation topics may be repeated (2), its stages may be repeated (3), it is set running when the game is reset (4), it is shown in the Pip-Boy (5), and it has failed (6). The number is the one the script functions use.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetQuestFlag&oldid=38689
- method: read; page saved 2026-11-21; the page also names a flag 7 and calls it unknown
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A quest that is completed and for which the state of running is off without anybody stopping it.

### C2

- claim: Start Game Enabled in the editor means the states 0 and 4 together: the quest runs from the start of a new game, and also in a saved game that did not hold the quest before.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetQuestFlag&oldid=38689
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A quest with this mark in a new plugin that does not run after an old save is loaded.

### C3

- claim: The record of a quest holds the marks, a priority from 0 to 255, a delay for its script in seconds, conditions, stages and objectives. The marks in the record are Start Game Enabled, Allow Repeated Conversation Topics and Allow Repeated Stages; the public description of the record calls two more bits unknown. As bits, the three stand at the places 0, 2 and 3, and the unknown two at 1 and 4. The places 2 and 3 are the numbers of the same two states in C1, and place 0 is that of running. For the number of place 4 C1 has the state set running at a reset; the record page does not say that the bit means the same. The record page has no mark for completed, shown and failed.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/QUST.html
- method: read 2026-12-24; the places are the powers of two in the values that the page gives
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A bit of the marks in the data files other than the five lowest that is set in a quest.

### C4

- claim: The states are written into the save when the game first meets the quest. From then on a change of the marks in the plugin has no effect on that save. A quest that the save has not met yet takes its marks from the plugin, also when the save is an old one (C2).
- tag: documented
- source: https://geckwiki.com/index.php?title=SetQuestFlag&oldid=38688
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A saved game in which a mark changes after the plugin was changed.

**Starting and stopping**

### C5

- claim: A quest starts when a script starts it, when one of its stages is set, or when one of its objectives is shown.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_scripts&oldid=31536
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A quest that is not running, one of whose stages is set, and that is still not running.

### C6

- claim: While a quest does not run, its script does not run. Its variables keep their values and can still be read and changed from other scripts.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_scripts&oldid=31536
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A variable of a stopped quest that is back at 0 after the quest is started again.

### C7

- claim: Completing and running are two things. A quest that is marked as completed goes on running, and so does its script, until somebody stops it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_scripts&oldid=31536
- method: read; page saved 2026-11-21; it contradicts the next claim; the request [quest-complete-stage](../observations/quest-complete-stage.md) settles it
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A quest whose script stops when the quest is marked as completed.

### C8

- claim: The marks Complete Quest and Fail Quest on a stage stop the quest and take it out of play.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382
- method: read; page saved 2026-11-21; it contradicts C7; the request [quest-complete-stage](../observations/quest-complete-stage.md) settles it
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A quest whose script still runs ten seconds after such a stage was set.

### C9

- claim: A failed quest counts as completed too: a test for success has to ask for completed and not failed. The pages do not say whether failing turns on both marks or whether the test alone reads both.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetQuestCompletedAlt&oldid=33270
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetQuests&oldid=33253 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A failed quest that is missing from the list of completed quests.

### C10

- claim: By default a quest script runs every 5 seconds. The page of the function that changes the delay says that this number is based on an INI setting, without its name, and that a delay of 0 means the default. A delay that a script sets is kept in the saved game. What the delay does is in the file on script types.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetQuestDelay&oldid=39437
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Quest_scripts&oldid=31536 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A delay set by a script that is the old one again after a load.

### C11

- claim: The 5 seconds are seconds of the player's clock, not of the game world.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A quest script that runs more often when the time scale is raised.

**Stages**

### C12

- claim: A stage has a number and a list of items. Each item has its own conditions, a result script, a text, a mark Complete Quest and a mark Fail Quest, and can name a next quest.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/QUST.html
- method: read 2026-12-24; also read https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Basic_Quest&oldid=35638 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A stage in the data files whose result script does not belong to one of its items.

### C13

- claim: Setting a stage runs the result script of the stage.
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Basic_Quest&oldid=35638
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetOnQuestStageEventHandler&oldid=23746 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A stage that is set for the first time, with its conditions true, and whose result script has not run a second later.

### C14

- claim: The stage of a quest, as scripts read it, is the highest stage that was ever set. Setting a lower one does not bring it down.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetStageAlt&oldid=32203
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A quest at stage 50 for which GetStage returns 20 after stage 20 is set.

### C15

- claim: Setting a stage a second time does nothing, unless the quest has the mark Allow Repeated Stages.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetQuestFlag&oldid=38689 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A result script of a stage that runs twice in a quest without the mark.

### C16

- claim: The result script of a stage that is marked Complete Quest does not run.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382
- method: read; page saved 2026-11-21; it contradicts the next claim; the request [quest-complete-stage](../observations/quest-complete-stage.md) settles it
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A result script of such a stage that changes a global.

### C17

- claim: In the quest that another tutorial builds, the result script of the last stage gives the reward, and that stage is marked Complete Quest.
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Basic_Quest&oldid=35638
- method: read; page saved 2026-11-21; it contradicts the claim before this one
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The quest of the tutorial, played to its end, after which the player has no more experience than before.

### C18

- claim: The text of a stage is never shown to the player in Fallout 3 and New Vegas. Only objectives are.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A text of a stage that appears in the Pip-Boy.

### C19

- claim: When a stage is set, each of its items is tested on its own. Every item whose conditions hold runs its script and applies its marks, from the first to the last. The conditions of an item are tested after the script of the item before it has run.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [quest-stage-items](../observations/quest-stage-items.md)
- tried: rung 1: the pages say that a stage has a list of items with conditions; none says how many of them can run
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A stage with two items whose conditions both hold, of which only one runs.

### C20

- claim: A result script of a stage can set another stage. A quest may go through several stages in one step this way.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A stage that is set from a result script and whose own result script never runs.

**Objectives**

### C21

- claim: An objective has a number, a text and a list of targets. It belongs to the quest and not to a stage; the two numbers are often equal, and nothing in the game connects them.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/QUST.html
- method: read 2026-12-24; also read https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An objective that is shown when a stage with its number is set and no script shows it.

### C22

- claim: A script shows an objective and a script completes it. These are two marks of the objective: an objective can be shown and not completed, or shown and completed.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetQuestObjectives&oldid=31228 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An objective that disappears from the list of the quest when it is completed.

### C23

- claim: In the quest that a tutorial builds, a stage shows the first objective, and from that moment the quest and the objective are in the Pip-Boy.
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Basic_Quest&oldid=35638
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The quest of the tutorial, whose first stage is set and that is missing from the list of quests.

### C24

- claim: A quest is put on the list of the Pip-Boy when its first objective is shown, and not before.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [quest-objective-states](../observations/quest-objective-states.md)
- tried: rung 1: one tutorial shows a quest that appears with its first objective; the page of an event says that a quest first appears at some moment and not at which
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A quest that runs and has a stage set, without an objective, and that is in the list of quests.

### C25

- claim: The number of an objective is from 0 to 255 by a tutorial. The record holds it as a 32-bit number. The number of a stage is a 16-bit number in the record. The pages do not agree on the largest number of an objective.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/QUST.html (read 2026-12-24)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An objective with a number above 255 in the data files of the game.

### C26

- claim: A target is a placed object that lasts, or a placed actor. Each target has its own conditions, and an objective can have several targets. One mark makes the marker on the compass ignore locks.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/QUST.html
- method: read 2026-12-24; also read https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A target in the data files that names something other than a placed object, projectile, creature or person.

### C27

- claim: The targets of the quest that the player has made active are shown on the map and on the compass. The player has at most one active quest.
- tag: documented
- source: https://geckwiki.com/index.php?title=ClearActiveQuest&oldid=34078
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetActiveQuest&oldid=40600 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two quests whose targets are on the compass at the same time.

### C28

- claim: Targets can be added to and taken from an objective by an extender only while the objective is shown.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddObjectiveTarget&oldid=40734
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=RemoveObjectiveTarget&oldid=40733 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A target that is added to an objective that is not shown and is there later.

**What no page says**

### C29

- claim: The conditions of an item of a stage and of a target of an objective run on the player when they name the subject. There is no target of the function.
- tag: hypothesis
- source: none
- method: not measured yet, and the request is not written yet: give an item of a stage a condition on the level of the subject, and raise the level of the player between two runs
- tried: rung 1: the description of the record shows the conditions and not on whom they run; in a conversation the subject is the one who speaks (C7 of [conditions-and-topics](../dialogue/conditions-and-topics.md))
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An item with a condition on the level of the subject that runs whatever the level of the player is.

### C30

- claim: When the result script of an item sets another stage, the items of that stage run after the last item of the first one.
- tag: hypothesis
- source: none
- method: not measured yet, and the request is not written yet: a stage with two items, of which the first sets a second stage; each script writes its number to a list
- tried: rung 1: a script can set another stage (C20); no page says whether its items run before the script goes on
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A script of the second stage that has run before the second item of the first one.

### C31

- claim: An objective that is completed or hidden has no markers any more.
- tag: hypothesis
- source: none
- method: not measured yet, and the request is not written yet: complete an objective of the active quest whose quest goes on, and look at the compass and the map
- tried: rung 1: the targets of the active quest are shown (C27); no page says it for a completed objective
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A marker on the map for the target of a completed objective.

## Open questions

- Whether the result script of a stage with the mark Complete Quest runs (C16 and C17), and whether the quest runs on (C7 and C8). Request: [quest-complete-stage](../observations/quest-complete-stage.md).
- Which items of a stage run, and in which order the marks and the script are applied. Request: [quest-stage-items](../observations/quest-stage-items.md).
- What becomes of an objective that is completed and was never shown, or that is hidden after it was completed. Request: [quest-objective-states](../observations/quest-objective-states.md).
- Whether the result script of a stage has finished when the next line of the script that set the stage runs (C30). No saved page says it.
- Whether setting a stage starts a quest that was stopped when that stage was already set before, and what GetStage returns before any stage was set.
- Whether the targets of an objective that is completed are still shown on the compass (C31).
- The name of the INI setting behind the 5 seconds, and which file holds it. No saved page gives it.
- When the script of a quest runs for the first time after the quest was started, and what becomes of the rest of the delay when it is changed. No saved page says it.
- What the next quest of an item does. The record names it, and no saved page explains it.
- What the reset of a quest puts back: stages, objectives, variables. The page Quest Data Tab and the pages of StartQuest, StopQuest, ResetQuest and CompleteQuest are not saved.
- The order in which the scripts of several quests run in the same frame. No saved page says it.
