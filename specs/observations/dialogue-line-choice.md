---
id: dialogue-line-choice
spec: dialogue/conditions-and-topics
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-24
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

# Observation: which line of a topic is said

## Question

When several lines of the greeting pass their conditions, which one is said?

## Hypothesis

The line of the running quest with the highest priority; within the quest, the first one in the order of the record that passes; among Random lines, one by chance. A quest whose own conditions fail, or that does not run, takes no part. That a line was said is remembered for the line and not for the speaker, and it stays in the saved game. A choice is in the list of the player only when one of its lines would be said.

## Tried above

- rung 1: the tutorial says that a priority should be high enough for the greeting to come up. No page gives the rule.

## Inputs

The original game with xNVSE and JIP LN, a new game, and a plugin of this project's own with one person. Three quests: P with the priority 40, Q and R with 60. Each has three greeting lines that carry only a condition on the person, with numbers 11 to 13, 21 to 23 and 31 to 33. The begin script of each line writes its number to a global. All other quests of the game with a greeting are stopped by a script first. Load the same save before each case, talk to the person and read the global. Case 1: all three run. Case 2: Q is stopped. Case 3: Q runs and a condition of the quest R fails. Case 4: Q is stopped, and the first line of R is marked Say Once; talk twice. Case 5: Q is stopped, and the lines of R are marked Random, the last one also Random End; talk twenty times. Case 6: as case 4, with a second person for whom the lines pass as well: talk to the first, then to the second, save, load, and talk to the first again. Case 7: Q is stopped, and the first line of R names three choices: a topic whose only line passes, one whose only line fails, and one without a line. Talk once and look at the list.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| case | order | none | Number of the case, 1 to 7 |
| talk | order | none | Number of the conversation in the case |
| line | id | none | The number that the begin script wrote |
| choices | int | none | The numbers of the choices in the list, written as digits; 0 for none |

## Expected

Case 1 gives 21 or 31, always the same. Case 2 gives 31. Case 3 gives 21. Case 4 gives 31 and then 32. Case 5 gives 31, 32 and 33, each several times. Case 6 gives 31, 32 and 32. Case 7 shows the first choice alone.

## Proved wrong by

A line of the quest with 40 while one with 60 passes, or a line other than the first that passes. Case 1 answers how a tie is decided. A number of none of the lines means that another greeting of the game passed, and the run does not count.

## Result

Not run yet.
