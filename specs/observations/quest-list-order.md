---
id: quest-list-order
spec: menus/wrist-computer
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2027-01-02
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

# Observation: the order of the quests within the two groups of the list

## Question

In which order do the quests stand within the running ones and within the ones that are done or have failed, in the list on the page of the quests of the wrist computer?

## Hypothesis

Within each of the two groups the quests stand in the order of their form ids, and the order is the same every time the page is opened, also after a save and a load.

## Tried above

- rung 1: the manual page says that the running quests stand first and the done or failed ones after them (wrist-computer C28); it says nothing about the order within the two groups.
- rung 2: the data files hold the quests and not the order in which the menu lists them.

## Inputs

The original game, with a test plugin of this project's own that has eight quests, each with one objective, whose form ids are not in the order in which they are started or finished. Start four of them from the console in an order that is not the order of their ids, finish two of those and fail one, so that both groups hold several quests. Open the page of the quests, read the order of the names in each group, close the page and open it again. Save, load, and read the order again. Repeat the whole probe at least three times.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| open | count | times | How often the page was opened in one probe |
| running_order | order | none | The ids of the running quests, in the order in which they stand |
| done_order | order | none | The ids of the done or failed quests, in the order in which they stand |
| same_after_load | bool | none | Whether both orders are the same after a save and a load |

## Expected

Both orders are the order of the form ids, in every opening of the page, and the same after a load.

## Proved wrong by

An order within a group that is not the order of the form ids, an order that changes between openings of the page, or one that changes after a load.

## Result

Not run yet.
