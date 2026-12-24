---
id: script-int-variable-width
spec: script/language-variables-and-values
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

# Observation: whether an int variable of a script holds whole numbers up to 2 to the power 53 exactly

## Question

Does an int variable give back exactly every whole number of up to 53 bits that is stored in it, in play and after a save and a load, and if not, from which size on does it lose something? Larger numbers are not asked: the extender hands numbers over in double precision, so nothing larger can be told apart.

## Hypothesis

An int variable holds every whole number up to 9007199254740992 (2 to the power 53) exactly, as a double-precision number does, in play and after a load. The limit of 32 flags comes from the bit functions of the extender, which work on 32-bit numbers, and not from the variable.

## Tried above

- rung 1: the page on int says that an int variable is stored as a double-precision number (language-variables-and-values C7). The page on bitmasks says that an int usually has 32 bits (language-expressions-and-calls C25); the pages of LogicalAnd and LeftShift give 32 bits for the numbers these functions take. The page of SetOptionalPatch says that the original compares and calculates in scripts in single precision (jip-utility C21), so a comparison in a script cannot be trusted to read the variable back.
- rung 2: observation:script-variables-and-layout-sets found two type values and no third one for a wider number; the data does not show how a value is held in play.

## Inputs

The original with the script extender and the capture plugin of this project, and no other extender plugin. JIP LN is left out because its patch for double precision changes the arithmetic of scripts. The capture plugin offers two script functions of its own: a source, which returns the number with a given place in a list inside the plugin, and a recorder, which writes down the number it is given. A test plugin has one quest script with an int variable.

The list: 16777216, 16777217, 2147483647, 2147483648, 4294967295, 4294967296, 4294967297, 9007199254740991 and 9007199254740992, the negatives of the first four, and 0.5 as a number that an int should not keep.

**Calibration, without the variable.** For each number of the list, hand the result of the source straight to the recorder in one extender expression. A number that does not come back exactly is beyond the readout: leave it out of the answer and report it as not decided. If 16777217 already fails, the readout is in single precision and the whole request waits for a better one.

**The variable.** For each number that passed:

1. Store the result of the source in the int variable, once with a let statement of the extender and once with a set statement of the original.
2. Hand the variable to the recorder in the same kind of expression as in the calibration.
3. Hand the result of GetVariable for the variable to the recorder. Where this differs from step 2, the loss is in GetVariable and not in the variable.
4. Save the game, load the save, repeat steps 2 and 3.

**The bit functions.** Hand each whole number to LogicalAnd with a mask of one bit, for the bits 0, 23, 24 and 31, once straight from the source and once from the variable, and record what comes back.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| number | float | none | The number in the list of the capture plugin |
| calibration_read | float | none | What the recorder got without the variable |
| stored_by | enum | none | Let statement or set statement |
| variable_read | float | none | What the recorder got from the variable |
| get_variable_read | float | none | What the recorder got from GetVariable |
| after_load | bool | none | Whether it was read after a save and a load |
| bit_from_source | int | none | What LogicalAnd returns for the number itself, per bit |
| bit_from_variable | int | none | What LogicalAnd returns for the variable, per bit |

## Expected

For every whole number that passed the calibration, `variable_read` equals `number` after a let statement, before and after the load. 0.5 does not come back as 0.5. What a set statement stores above 16777216 is not predicted. The bit functions give the same for the number and for the variable.

## Proved wrong by

A whole number that passed the calibration and that the variable gives back changed after a let statement, for instance 16777217 as 16777216, or 4294967296 as 0. If it comes back right in play and changed after the load, the hypothesis is wrong for the saved game only.

## Result

Not run yet.
