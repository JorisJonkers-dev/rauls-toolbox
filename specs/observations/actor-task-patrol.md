---
id: actor-task-patrol
spec: actors/tasks-of-a-person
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

# Observation: the ends of a patrol, its waits and its start after an interruption

## Question

What does a person do at the end of a patrol without the mark for repeating, how long does he wait at a marker, and at which marker does he go on after a fight or a conversation?

## Hypothesis

Without the mark the task is done at the last marker. He waits exactly the idle time after he has turned. After an interruption he goes on to the marker he was walking to.

## Tried above

- rung 1: the tutorial describes the open and the closed chain of a patrol that goes on and says that it starts at the nearest marker; the record page names the mark.

## Inputs

The original game with xNVSE and a person with one Patrol over four markers in a line, 1,000 units apart, idle times 0, 3, 3 and 10 seconds. With and without the mark; with an open and a closed chain; linked to the first and to the third marker, and placed next to the second. Note the time of each arrival and departure for 5 minutes. Then talk to him half way between two markers and note the marker he goes to next.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| repeats | bool | none | Whether the mark is set |
| closed | bool | none | Whether the last marker links to the first |
| first_marker | count | none | Number of the first marker he reaches |
| wait | duration | seconds | From arrival to departure |
| order | order | none | Markers in the order in which he reaches them |
| after_talk | count | none | Marker he goes to after the interruption |

## Expected

With the mark the order is 1, 2, 3, 4, 3, 2, 1 for the open chain. Without it he stops at 4.

## Proved wrong by

A person without the mark who turns round, or who goes back to the nearest marker after a conversation.

## Result

Not run yet.
