---
id: script-quest-functions
spec: script/function-rows
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-25
game: none
oracle-class: none
provisional: no
extender: none
language: none
mods: none
scenario: none
capture: none
runs: 0
reproduced-by: none
---

# Observation: the functions of a quest where the pages say nothing

## Question

What do the functions with which the script of a quest works return and change in the cases that no saved page describes, and does the script go on after them?

## Hypothesis

| Case | The call | What happens |
| --- | --- | --- |
| 1 | `GetStage` of a quest of which no stage was ever set | It returns 0 |
| 2 | `SetStage` with a stage that the quest does not have | Nothing changes, the quest does not start, and the script stops there |
| 3 | `SetObjectiveDisplayed`, `SetObjectiveCompleted`, `GetObjectiveDisplayed` and `GetObjectiveCompleted` with an objective that the quest does not have | The same |
| 4 | `StopQuest` and then `StartQuest` of a quest at stage 20 | The quest runs, `GetStage` still returns 20, and stage 20 cannot be set again |
| 5 | `RemoveItem` with a count of 5 on somebody who holds 3 | All 3 are gone, and the script goes on |
| 6 | `AddItem` and `RemoveItem` with a count of 0, and with a count of -1 | 0 changes nothing and the script goes on; with -1 nothing changes and the script stops there |
| 7 | `AddItem` and `RemoveItem` on the player with 1 as the last number, with 0, and without it | Only 1 shows no message |
| 8 | `GetItemCount` of a form that is no thing, such as a quest | It returns 0 |
| 9 | `GetDistance` between two things that lie in one inner cell, with a way of 200, 300 and 600 units between them, and between two in two inner cells | It returns 700, and 3.402823466e+38 |

## Tried above

- rung 1: the saved pages show these functions in use, and the page of none of them is in the archive. A tutorial compares `GetStage` with a number below the first stage before any stage is set, which leaves 0 and every other small number open: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Basic_Quest. No page says what a wrong number does, or what starting a quest again puts back.
- rung 1: for the last number of `AddItem` there is the page of the extender's twin of it, whose number hides the message: https://geckwiki.com/index.php?title=AddItemAlt. That the plain function has a third number, which is 0 when it is left out, is on https://geckwiki.com/index.php?title=Scripting_for_Beginners, without what it does.
- rung 1: the page of the extender's twin of `GetDistance` gives the largest number when the two are not together, and says that the function of the game can end the game there: https://geckwiki.com/index.php?title=GetDistance3D. When it does not end the game, no page says what it returns.

## Inputs

The original game with xNVSE, a new game, and a plugin of this project's own with one quest: stages 10 and 20, objective 1, no script and no mark, and with one thing of no use. For each case an object with a script whose block runs once. The script writes a number to a global before the call, makes the call, writes what it returned to a second global, and writes another number to the first one after it. Read the globals and the state of the quest from the console a second later.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| case | id | none | The number of the case |
| went_on | bool | none | Whether the line after the call ran |
| returned | float | none | What the call returned |
| running | bool | none | What GetQuestRunning returns after it |
| stage | int | none | What GetStage returns after it |
| held | count | things | What GetItemCount returns after it |
| message | bool | none | Whether the corner of the screen shows a message |

## Expected

Case 1: returned 0, went_on true. Cases 2 and 3: went_on false, running false, stage 0. Case 4: running true, stage 20, and the script of stage 20 has run once. Case 5: held 0, went_on true. Case 6: held as before, went_on true for 0 and false for -1. Case 7: message false for 1 alone. Case 8: returned 0, went_on true. Case 9: returned 700 and 3.402823466e+38.

## Proved wrong by

Any other row. The likeliest one is went_on true in the cases 2 and 3. The script then goes on with 0 as the result, and the bodies have to return that in place of a refusal. For case 5 it is held 3.

## Result

Not run yet.
