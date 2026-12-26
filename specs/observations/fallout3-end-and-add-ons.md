---
id: fallout3-end-and-add-ons
spec: fallout3/end-of-main-quest
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-26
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

# Observation: what happens at the beginning and the end of the main quest

## Question

What does the calendar show in the first scenes of a new game, and what does the game do after the last step of the main quest, with and without the add-on Broken Steel, and what does it do in New Vegas?

## Hypothesis

The calendar stands in 2277 from the first scene on. Without the add-on the game shows its end, the names, and the first screen, and no saved game is made after it; with it the player goes on two weeks later. New Vegas always ends.

## Tried above

- rung 1: an article names the change by the add-on; no page says what the program does at the end.

## Inputs

The unchanged Fallout 3 of the player, all add-ons off unless a step says otherwise. Values are set and read with the console. For steps 1 to 5 a saved game before the last step.

1. Finish without the add-on: which of these follow, in which order: film, names, first screen? Is there a new saved game?
2. The same with the add-on: how many days later does the clock stand?
3. Load the saved game of step 1, made without the add-on, with the add-on on, and finish.
4. With the add-on on and the main quest not finished: does the player reach level 21?
5. Finish New Vegas with and without add-ons.
6. Start a new game of Fallout 3. Read GameYear, GameMonth, GameDay, GameHour and GameDaysPassed at the start of each of these scenes, and the date on the screen for sleeping or the wrist computer where there is one: the birth, the first steps, the tenth birthday, the test at sixteen, the morning of the way out, and the first step outside. Wait one hour between two scenes where the game allows it, to see whether the clock runs.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| step | id | none | The step |
| after_end | order | none | 1 film, 2 names, 3 first screen, in the order seen |
| new_save | bool | none | Whether a saved game was made |
| days_later | int | days | Change of the clock |
| level_reached | int | none | Step 4 |
| can_go_on | bool | none | Whether the player can walk on |
| scene | order | none | Step 6: 1 the birth to 6 the first step outside |
| year | int | none | GameYear |
| month | int | none | GameMonth, which counts from 0 |
| day | int | none | GameDay |
| hour | float | hours | GameHour |
| days_passed | float | days | GameDaysPassed |
| date_shown | bool | none | Whether the screen shows the same date |

## Expected

Step 1 ends at the first screen; step 2 goes on 14 days later; step 4 reaches 21; in step 6 the year is 2277 in all six scenes.

## Proved wrong by

The player walks on after step 1, or New Vegas goes on after its last battle, or one of the first five scenes has another year than 2277.

## Result

Not run yet.
