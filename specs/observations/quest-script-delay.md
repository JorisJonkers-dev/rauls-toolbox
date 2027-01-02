---
id: quest-script-delay
spec: script/language-script-types-and-blocks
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

# Observation: when the runs of a quest script fall, and how its delay goes on

## Question

When exactly does the first run of a quest script fall after the quest starts, is the delay counted in game time or in real time, how does it go on after a stop, after a delay changed in play, and after the world has rested, what does a negative delay do, and in which order do the scripts of several quests run in one tick?

## Hypothesis

The first run falls one whole delay after the quest begins running, not at once. The delay is counted in game time, in whole ticks at the rate of the game, and a fraction of a tick is rounded to the nearest tick, with one tick at least. A quest that is stopped and begun again begins its delay anew. A delay that play sets does not move a run that is scheduled already; the new delay counts from that run on. A delay of 0 or less means the default of 5 seconds, not the delay that the record of the quest names. While the world rests, no run falls, and when it goes on again what was due falls once, with the delay counting from then, so overdue runs do not catch up in a burst. A save in the middle of a delay changes nothing of when the runs fall. When several quests are due in one tick, their scripts run in the order of the ids of the quests.

## Tried above

- rung 1: the page of Quest scripts says that a quest script runs once per its processing delay, that the default is 5 seconds, and that a delay of 0 means the default (language-script-types-and-blocks C16, C17). It does not say when the first run falls, whether the delay is game time or real time, what a stop, a changed delay or a rest does to a run that is scheduled, what a negative delay does, or in which order the scripts of several quests run in one tick.
- rung 2: the data files hold the delay on the quest form and not what the game does with it.

## Inputs

The original game, with a test plugin that has one quest and one script with a GameMode block. The block gives a number to a function of the capture plugin that writes down the number with the time, so that every run is recorded. Start the quest from the console with `StartQuest`, with the delay of the quest set to 1 second, and stand still for 60 seconds of play. Then:

- stop the quest with `StopQuest` halfway between two runs, wait 10 seconds, start it again, and watch when the next run falls;
- set the delay with `SetQuestDelay` to 10 seconds halfway between two runs, and watch whether the run that was scheduled moves;
- set the delay with `SetQuestDelay` to a negative number, and watch when the next run falls;
- start a second quest with the same delay at the same time, and watch in which order the scripts of the two quests run in the tick in which both are due;
- open the pause menu across a time in which a run would fall, hold it for 10 seconds, close it, and watch what falls then;
- save halfway between two runs, load, and watch whether the runs fall at the same times as without the load.

Repeat each step at least three times, on the unmodified game.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| first_run_after_start | duration | seconds | From `StartQuest` to the first run |
| runs_in_60_seconds | count | runs | Runs in 60 seconds of play with a delay of 1 second |
| run_after_restart | duration | seconds | From the second `StartQuest` to the next run |
| run_after_delay_changed | duration | seconds | From `SetQuestDelay` to the next run, against the run that was scheduled |
| run_after_negative_delay | duration | seconds | From `SetQuestDelay` with a negative number to the next run |
| run_order_in_one_tick | order | none | The order of the quests whose scripts ran in one tick, by their ids |
| runs_while_paused | count | runs | Runs while the pause menu was open across a due time |
| run_after_unpause | duration | seconds | From closing the menu to the next run |
| runs_after_load | order | none | The times of the runs after a load, against the same play without one |

## Expected

The first run falls 1 second after `StartQuest`, and 60 runs fall in 60 seconds. After a stop and a start the next run falls 1 second after the second `StartQuest`. A delay set to 10 seconds leaves the scheduled run where it was and counts from it on. A negative delay behaves like 0: the next run falls one default delay of 5 seconds after the run that was scheduled. When two quests are due in one tick, the script of the one with the smaller id runs first. No run falls while the menu is open, and one run falls when it closes, not several. The runs after a load fall at the same times as without one.

## Proved wrong by

A first run that falls at once or later than one delay; a count far from 60; a run that moves when the delay is changed; a negative delay that stops the runs or makes them fall at other times than 0 does; two quests due in one tick whose scripts run in another order than their ids; runs while the menu is open, or a burst of them when it closes; runs that fall at other times after a load.

## Result

Not run yet.
