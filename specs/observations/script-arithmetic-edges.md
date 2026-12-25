---
id: script-arithmetic-edges
spec: script/language-expressions-and-calls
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

# Observation: what calculations of a script give at their edges

## Question

What does a script of the original store for calculations whose result no page states: with a zero, with a fraction where a whole number is expected, below zero, and with a form?

## Hypothesis

The original calculates in single precision and rounds down, to the lower number, wherever it stores a whole one. A division of whole numbers keeps its fraction until it is stored. The remainder is one of whole numbers and has the sign of the left side. A division by zero ends the run of the script. Both sides of a logical operator are worked out.

## Tried above

- rung 1: the page for beginners names the operators (language-expressions-and-calls C8 to C10) and shows no such case. The page on int rounds positive numbers only (language-variables-and-values C6). The page on globals says that a global mostly has a fraction after a division and not of which type it is (C16). The page of SetOptionalPatch says that the original calculates in single precision and that its patch keeps a division by zero from causing an error or a crash (jip-utility C21), and not what follows without the patch. The page of Fmod says that the operator for the remainder works on whole numbers (xnvse-math C7), which is about the extender.
- rung 2: the data files hold the compiled expressions and not their results.

## Inputs

The original with the script extender and the capture plugin of this project, and no other extender plugin, because JIP LN changes the arithmetic of scripts. A test plugin with one object script on a persistent activator in the cell of the player, with a float global, a short global, a float variable, an int variable and a ref variable, compiled by the editor without the extender.

Each case runs in a frame of its own, in an `if` on a counter that is raised first, so that a script that ends in the middle shows at the next case. The result goes into the float variable unless the case says otherwise, and the capture plugin reads the variables and the globals after the frame.

1. Whole numbers: 7 / 2, and -7 / 2 with the 7 in the int variable; both also stored in the int variable and in the short global.
2. Rounding: -0.5, -3.0 and -3.1, and 2.5, stored in the int variable and in the short global.
3. Remainder: 7 % 5, -7 % 5, 7 % -5, 17.9 % 5.2, -7.5 % 5.
4. Zero: 1 / 0, 0 / 0, 7 % 0, 7 % 0.5. After each, a global is raised by 1 in the next statement.
5. Precision: 16777216 + 1, 16777216 == 16777217, 0.1 + 0.2 == 0.3, with the numbers in variables and as they are.
6. Size: a number of 38 digits times itself.
7. Both sides: a comparison that is false, and a comparison with a call that raises a counter of the capture plugin; the same with a true one and an or.
8. Forms: a ref variable that holds the activator, compared with 1 and with 0; stored in the int variable; plus 1.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| case | int | none | The number of the case |
| stored_float | float | none | What the float variable holds after the frame |
| stored_int | float | none | What the int variable holds after the frame |
| stored_short_global | float | none | What the short global holds after the frame |
| went_on | bool | none | Whether the statement behind the case ran |
| ran_again | bool | none | Whether the script ran in the next frame |
| calls | count | calls | How often the counting function was called |

## Expected

7 / 2 gives 3.5 in the float and 3 in the int variable and in the short global; -7 / 2 gives -3.5 and -4. -0.5 and -3.1 give -1 and -4 where a whole number is stored. The remainders are 2, -2, 2, 2 and -3. After a division by zero, and after a number that is too large, the statement behind it does not run and the script runs again in the next frame. 16777216 + 1 gives 16777216, and the comparison with 16777217 holds. The counting function is called once in each case. The form is not equal to 1 or to 0. A form plus 1, and a form in the int variable, end the run.

## Proved wrong by

Any stored value that differs from the ones above, a script that goes on after a division by zero, or a counting function that is not called. Every case is judged on its own, and each belongs to one function of `crates/nvsim-script/src/vm/rules.rs`.

## Result

Not run yet.
