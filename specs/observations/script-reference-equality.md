---
id: script-reference-equality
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

# Observation: what the equal operator compares for two references

## Question

Does the equal operator of the original find two ref variables equal exactly when they hold the same reference, or can it find two different references equal?

## Hypothesis

The operator compares the two form ids as single-precision numbers. Two different references are found equal when their ids round to the same number of that kind, which is possible only from 01000000 upwards. GetIsReference compares the ids exactly.

## Tried above

- rung 1: the page on ref variables compares references with the equal operator. The beginner's page says that GetIsReference should be used and not the operator, without saying what goes wrong. The page of SetOptionalPatch says that the original compares in scripts in single precision and that this goes wrong for high values (jip-utility C21). That a reference takes part in a comparison as the number of its form id is an inference of this project, stated on no page.
- rung 2: the data files hold the compiled comparison, not its result.

## Inputs

The original with the script extender and the capture plugin of this project, and no other extender plugin. JIP LN is left out because its patch for double precision changes the comparisons this request is about. A test plugin made by this project with persistent activators in one interior cell, with these object indexes: 000800, 000801, 000802, 000803, 000804, 000808, 000810, 000840, 000880, 0008C0 and 000900. These are the ids of the placed references. All of them have the same base form, an activator with the object index 000A00.

The step between two neighbouring single-precision numbers grows with the size of the id. Run the plugin at three places of the load order, with empty plugins made by this project before it: 01, where the step is 2, 08, where it is 16, and 40, where it is 128. Places from 80 on are left out: there the top bit of the id is set, and the result would also depend on whether the id is read as a signed number. Record each id as it is in play.

At each place, for every pair of the activators, each also paired with itself, and for all pairs of three references of the base game (prefix 00) whose ids are next to each other or close:

1. Set two ref variables, one to each.
2. Test them with the equal operator in an if, and with the not-equal operator.
3. Test them with GetIsReference.
4. Test a ref variable against the editor id of the other reference written in the script.
5. Test a ref variable that holds a reference against one that holds the base form of that reference.

The calibration does not use the operator or GetIsReference: the capture plugin records the id of each reference, and these must be the object indexes of the list with the prefix of the place, all different. Otherwise the pairs are not those of the table below.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| load_place | int | none | The place of the test plugin in the load order |
| id_first | id | none | FormID of the first reference |
| id_second | id | none | FormID of the second reference |
| equal_operator | bool | none | Whether the equal operator holds |
| unequal_operator | bool | none | Whether the not-equal operator holds |
| get_is_reference | bool | none | What GetIsReference returns |
| form_of_test | enum | none | Two variables, variable and editor id, or reference and base form |

## Expected

Two references are found equal exactly when both ids round to the same single-precision number (to the nearest one, and halfway to the one whose last bit is 0). How far apart they are does not decide it: two ids one whole step apart that are both exact are different numbers and are found unequal.

| Place | Round to the same number, found equal | Every other pair, found unequal; for example |
| --- | --- | --- |
| 00 | none; every id is exact | any two neighbours |
| 01, step 2 | 800 and 801; 803 and 804 | 801 and 802, 1 apart; 802 and 803, 1 apart; 800 and 802, one step apart |
| 08, step 16 | all pairs among 800, 801, 802, 803, 804 and 808 | 808 and 810, 8 apart; 800 and 810, one step apart |
| 40, step 128 | all pairs among 800, 801, 802, 803, 804, 808, 810 and 840; 8C0 and 900 | 840 and 880, 64 apart; 880 and 8C0, 64 apart; 800 and 880, one step apart |

The row 00 is about the three references of the base game, whatever the place of the test plugin is. The not-equal operator gives the opposite in every row. GetIsReference is right in every row. The test against an editor id gives the same as the test of two variables. The base form 000A00 is exact at all three places and no reference rounds to it, so a reference and its base form are found unequal.

## Proved wrong by

- No pair of different references is found equal at any place: the operator compares the ids exactly or compares something else, and the warning of the beginner's page has another reason.
- A pair that rounds to two different numbers is found equal, or a pair that rounds to the same number is found unequal while others are found equal. If every wrong row is a halfway id (801 and 803 at place 01, 808 at 08, 840 and 8C0 at 40), only the direction of the rounding is wrong.
- GetIsReference finds two different references equal, or a reference different from itself. This part is judged on its own.

## Result

Not run yet.
