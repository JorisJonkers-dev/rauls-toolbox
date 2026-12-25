---
id: script-order-in-a-frame
spec: script/language-script-types-and-blocks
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

# Observation: in which order scripts and their blocks run in a frame, and what ends a run

## Question

In which order do the scripts of several references run within one frame, and does a run that ends early, by a `return` or by a statement that fails, end the block, the script for this frame, or the script for good?

## Hypothesis

The scripts run in the same order in every frame, and that order is the one of the form ids. Two GameMode blocks of one script both run, from the top to the bottom. A `return` ends the script for this frame, with its later blocks. So does a failing statement, and the script runs again from its start in the next frame. An `endif` without an `if` changes nothing.

## Tried above

- rung 1: a script is gone through from the top to the bottom (language-script-types-and-blocks C5). The order of several scripts, two blocks of one type and the word `return` are on no page that was read. A call on an empty variable ends the run without a message (language-variables-and-values C12); the page does not say for how long.
- rung 2: the data files hold the scripts and not what they do.

## Inputs

The original with the script extender and the capture plugin of this project, and no other extender plugin. The capture plugin offers one function that writes down the number it is given, with the number of the frame. A test plugin with nine persistent activators in one interior cell, placed in another order than that of their ids:

- 1 to 4: one script each with one GameMode block that gives its own number to the function;
- 5: two GameMode blocks, which give 5 and 50;
- 6: two GameMode blocks; the first gives 6 and then does `return`, the second gives 60;
- 7: two GameMode blocks; the first gives 7 and then calls a reference function on a ref variable that holds nothing, and gives 70; the second gives 71;
- 8: an `endif` without an `if` between giving 8 and giving 80, if the editor compiles it;
- 9: a second reference of the object of number 1, with a lower id than number 1.

Stand in the cell for 60 frames with no menu open. Leave the cell, come back and repeat. Save, load and repeat.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| frame | count | frames | The number of the frame |
| given | order | none | The numbers of one frame in the order in which they came |

## Expected

In every frame the numbers come in the order of the ids of the references: 5 then 50, 6 without 60, 7 without 70 and 71, 8 then 80. The order is the same after leaving the cell and after the load.

## Proved wrong by

Another order, or one that changes between frames; a missing 50; a 60, 70 or 71; or a 7 that comes in the first frame only.

## Result

Not run yet.
