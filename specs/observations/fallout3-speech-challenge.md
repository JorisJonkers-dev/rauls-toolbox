---
id: fallout3-speech-challenge
spec: fallout3/speech-challenge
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

# Observation: how the chance of an answer with Speech is worked out

## Question

Which chance does Fallout 3 show for each step of difficulty, given the skill, Charisma and earlier failures, and is the result a real chance?

## Hypothesis

The number depends on Speech, Charisma and the step of the line, is a real chance, and falls after a failure with the same person.

## Tried above

- rung 1: the pages with the settings for it on the copy of the editor's wiki refuse automated readers; two formulas of pages for players contradict each other.

## Inputs

The unchanged Fallout 3 of the player, all add-ons off unless a step says otherwise. Values are set and read with the console. Pick from the record INFO one line for each step of difficulty from 1 to 5 (the request fallout3-record-fields counts them), and stand before those persons with a saved game each.

1. For each line read the number that the answer shows for Speech 1, 10, 25, 50, 75, 100 with Charisma 5, and for Charisma 1 and 10 with Speech 50.
2. Take a line whose number is between 40 and 60 and choose it 30 times, each time after loading the same saved game: 15 times as soon as the game is loaded, and 15 times after waiting some seconds more each time. Count the successes of both halves.
3. Let one fail and read the number of another line of the same person. Wait 1 day and 7 days and read again.
4. Read experience before and after a success.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| difficulty_step | int | none | 1 to 5 |
| speech | int | points | The skill |
| charisma | int | points | The attribute |
| shown_chance | int | percent | The number that the answer shows |
| failed_before | bool | none | Whether an answer to the same person failed before |
| days_waited | int | days | Step 3 |
| waited | bool | none | Which half of step 2: at once, or after waiting |
| tries | count | tries | How often step 2 was done |
| successes | count | tries | How often it worked |
| experience_gained | int | points | Step 4 |

## Expected

The numbers rise with the skill and fall with the step, and about half of the tries at 50 percent work, in both halves of step 2.

## Proved wrong by

All tries of one half end alike, or the number does not change with Charisma.

## Result

Not run yet.
