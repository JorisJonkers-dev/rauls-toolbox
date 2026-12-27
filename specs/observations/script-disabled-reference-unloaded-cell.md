---
id: script-disabled-reference-unloaded-cell
spec: script/language-script-types-and-blocks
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

# Observation: whether the script of a disabled reference runs in a cell that is not loaded

## Question

Does the GameMode block of an object script run on a disabled reference while the cell of the reference is not loaded?

And, because the same scene answers it: does a variable of such a script keep its value while the cell is not loaded?

## Hypothesis

The block runs only on references in a loaded cell. Whether the reference is enabled or disabled makes no difference, and neither does the flag that makes it persistent.

A variable of the script has the same value when the cell is loaded again as when the block last ran.

## Tried above

- rung 1: the page on object scripts says that they run on disabled references, without naming the cell. The beginner's page says that they run in the frames in which the object is loaded, without naming disabled references. The page of DisableAlt repeats the first. No page speaks of both conditions together. No page that was read for the first question says what becomes of the variables.
- rung 2: the data files show which references are disabled at the start, not when their scripts run.

## Inputs

The original with the script extender and the capture plugin of this project, and no other extender plugin. A test plugin made by this project with:

- two interior cells, A and B, joined by a door, and no other way in or out;
- in cell B four activators, one for each combination of enabled or disabled at the start and persistent or not;
- the same four in cell A as the control;
- on each object a script whose GameMode block adds 1 to its own counter, one global per object;
- in the same block, after that, 1 is added to a variable of the script, and the result is written to a second global of the object. While the block does not run, this global stays as it is, so it shows the variable as it was in the last run.

The capture plugin counts the frames. The calibration is the enabled object in the cell the player is in: its counter must rise once per frame, or the count of frames is not the right measure.

Steps:

1. Start a new game and move the player to cell A with the console. Cell B has never been loaded.
2. Let 600 frames pass with no menu open. Record every counter.
3. Walk through the door to B, let 600 frames pass, record.
4. Go back to A and let 600 frames pass, record. Cell B may still be held in memory; the steps do not ask, since the function that tells it belongs to JIP LN, which is left out.
5. Clear the buffered cells with the console command of the game for it, let 600 frames pass, record.
6. Walk through the door to B once more, let 600 frames pass, record.

Do it all three times, and once more after saving and loading in step 4.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| object | id | none | The FormID of the object in the test plugin |
| enabled | bool | none | Whether the reference is enabled |
| persistent | bool | none | Whether the reference is persistent |
| cell_state | enum | none | Never loaded, loaded, left, or cleared |
| frames | count | frames | Rise of the frame counter in the step |
| block_runs | count | runs | Rise of the counter of the object in the step |
| variable_rise | count | runs | Rise of the second global of the object in the step |

## Expected

`block_runs` equals `frames` for every object in the cell the player is in, disabled ones included, and 0 for every object in a cell that was never loaded. In a cell that was cleared 0 is likely, but the steps cannot show that the game let go of the cell, so a rise there is recorded and proves nothing. The cell the player has just left is not predicted either.

`variable_rise` equals `block_runs` for every object in every step. In step 6 that says that the variable went on from the number that it had. A variable that began again at 0 would make the second global fall below the first.

## Proved wrong by

A rise above 0 for any object in a cell that was never loaded, a disabled object in the loaded cell whose counter stays at 0, or a persistent and a non-persistent object in the same state whose counters differ in one of these two cells.

For the variables: a `variable_rise` in step 6 that is less than `block_runs` for any object.

## Result

Not run yet.
