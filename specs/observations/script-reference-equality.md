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

The original with the script extender xNVSE and no other extender plugin; no capture plugin takes part. JIP LN is left out because its patch for double precision changes the comparisons this request is about. What runs is written by `observe write script-reference-equality --out <folder>`, the `observe` command of `crates/nvdev-lab`: three starts of the game, the test plugin at the places 01, 08 and 40, with empty plugins made by code before it (none, 7 and 63). Each start has the plugin `ObserveRefEquality.esp` (no masters; an activator `ObserveRefBase` with the object index 000A00, and one interior cell `ObserveRefCell`, 000400, with eleven persistent placed references of it, with the object indexes 000800, 000801, 000802, 000803, 000804, 000808, 000810, 000840, 000880, 0008C0 and 000900), the script text `nvse/user_defined_functions/script-reference-equality/probe.txt`, the load order and a numbered START-HERE page. The plugins are made by code with the writer of `crates/nvdata-testkit` from the record layouts of `crates/nvdata-records/layouts/fnv/`.

The script is a text file and not compiled bytes in the plugin: no crate of this project encodes a program back to compiled bytes, and the opcodes of the extender's functions are not known (the observation `xnvse-function-opcodes` is open). xNVSE compiles it at run time with `CompileScript` (specs/script/xnvse-scripts-and-variables.md C20 to C23; the geckwiki page of CompileScript, saved 2026-11-21).

The step between two neighbouring single-precision numbers grows with the size of the id. The three places are 01, where the step is 2, 08, where it is 16, and 40, where it is 128. Places from 80 on are left out: there the top bit of the id is set, and the result would also depend on whether the id is read as a signed number.

The person installs the folder as a mod (with a mod manager or by copying it into the Data folder), activates the plugins of one start in the order of its `load-order.txt`, starts the game, types `coc ObserveRefCell` in the console (the console works at the main menu), so that the references of the cell are loaded, and types the console line of the start, for place 01:

`Call (CompileScript "script-reference-equality/probe.txt") "observe32-place01.txt" "place-01"`

No script text names a form of the plugins by its editor id: an editor id of a plugin is not known to a text compiled at run time, and a text that names a form that is not loaded may not compile at all, so nothing would be printed exactly in the cases that should refute the hypothesis. Every form is built from the place of the plugin and its object index with `GetModIndex` and `BuildRef` and tested with `IsFormValid` before anything else is done with it (specs/script/xnvse-identity-and-load-order.md C24 to C26, specs/script/xnvse-debugging.md C18). The script prints the `cal` rows first, whether each of the eleven references and the base form is there and its id as it is in play: `observe script-reference-equality cal place=<p> idx=<n> found=<0|1> id=<id>`, with `idx` 0 to 10 for the references and 11 for the base form, and `id` 00000000 when the form is not there. The calibration does not use the operator or GetIsReference: these ids must be the object indexes of the list with the prefix of the place, all different; otherwise the pairs are not those of the table below, and when any of the twelve forms is missing the probe prints the end marker and ends the game. Then the `pair` rows, for every pair of the references, each also paired with itself, in three forms: `observe script-reference-equality pair place=<p> first=<id> second=<id> form=<0|1|2> equal_operator=<0|1> unequal_operator=<0|1> get_is_reference=<0|1>`, and in form 2 also `base=<id>`. The forms are: 0, two ref variables out of the array of the built references, tested with the equal operator in an if, with the not-equal operator and with GetIsReference; 1, a ref variable out of the array against a form built with BuildRef in the pair's own assignment; 2, a ref variable out of the array against the base form built with BuildRef, with `base` the id of that base form as it is in play. The comparisons stand in plain if statements in the text xNVSE compiled at run time; whether that is the original operator is [hypothesis] and part of what the first run shows. Then the script prints `done script-reference-equality start=<name>`, which names the start, and ends the game with `Con_QuitGame` (specs/script/xnvse-debugging.md C30).

Row 00 of the table Expected (three references of the base game) is not covered by this run: which references of the base game stand next to each other is not known to this project without the game's data, and the run must not guess; that row stays open.

The lines go into the console output file of the start (`observe32-place01.txt`, `observe32-place08.txt`, `observe32-place40.txt`) with `Con_SCOF` (specs/script/xnvse-debugging.md C9). Numbers and ids only: whole numbers in decimal, ids as eight hexadecimal digits [hypothesis: specs/script/xnvse-string-formatting.md C13 does not state how many digits a loaded id gets], flags as 0 or 1. After all three starts have run, one read with all three files prints the recorded values and the verdict: `observe read script-reference-equality <game folder>/observe32-place01.txt <game folder>/observe32-place08.txt <game folder>/observe32-place40.txt`. Each file holds one start: exactly one end marker, which names the start, and only the rows of that start; a start that is missing, named twice, or a row in the file of the wrong start is not decided, with the reason. Every line that begins with the prefix of the tool must belong to one row of the start, with all of the row's keys and a value that parses, in front of the end marker; anything else is not decided, with the line in the reason. The tool never changes the game's own folder; the console output file lands in the game's installation folder and is deleted there by hand. A result comes from the extender, a compatibility layer: class B and provisional until it is cross-checked on the original game alone (ADR 0040).

## Recorded values

The print-out has one line per row, `observe script-reference-equality <step> <key>=<value> …`, with the steps `cal` and `pair`, and ends with `done script-reference-equality start=<name>`, one file per start.

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| place | int | none | The place of the test plugin in the load order (steps `cal`, `pair`) |
| idx | int | none | The place of the reference in the list of eleven, and 11 for the base form (step `cal`) |
| found | bool | none | Whether the form is there (step `cal`) |
| id | id | none | The id of the form as it is in play (step `cal`) |
| first | id | none | FormID of the first reference (step `pair`) |
| second | id | none | FormID of the second reference (step `pair`) |
| form | enum | none | Two variables out of the array (0), a variable against a form built with BuildRef in the pair's own assignment (1), or a variable against the base form built with BuildRef (2) (step `pair`) |
| base | id | none | The id of the base form as it is in play, in form 2 only (step `pair`) |
| equal_operator | bool | none | Whether the equal operator holds (step `pair`) |
| unequal_operator | bool | none | Whether the not-equal operator holds (step `pair`) |
| get_is_reference | bool | none | What GetIsReference returns (step `pair`) |

## Expected

Two references are found equal exactly when both ids round to the same single-precision number (to the nearest one, and halfway to the one whose last bit is 0). How far apart they are does not decide it: two ids one whole step apart that are both exact are different numbers and are found unequal.

| Place | Round to the same number, found equal | Every other pair, found unequal; for example |
| --- | --- | --- |
| 00 | none; every id is exact | any two neighbours |
| 01, step 2 | 800 and 801; 803 and 804 | 801 and 802, 1 apart; 802 and 803, 1 apart; 800 and 802, one step apart |
| 08, step 16 | all pairs among 800, 801, 802, 803, 804 and 808 | 808 and 810, 8 apart; 800 and 810, one step apart |
| 40, step 128 | all pairs among 800, 801, 802, 803, 804, 808, 810 and 840; 8C0 and 900 | 840 and 880, 64 apart; 880 and 8C0, 64 apart; 800 and 880, one step apart |

The row 00 is about the three references of the base game, whatever the place of the test plugin is. The not-equal operator gives the opposite in every row. GetIsReference is right in every row. The test against a form built with BuildRef in the pair's own assignment gives the same as the test of two variables out of the array. The base form 000A00 is exact at all three places and no reference rounds to it, so a reference and its base form are found unequal.

## Proved wrong by

- No pair of different references is found equal at any place: the operator compares the ids exactly or compares something else, and the warning of the beginner's page has another reason.
- A pair that rounds to two different numbers is found equal, or a pair that rounds to the same number is found unequal while others are found equal. If every wrong row is a halfway id (801 and 803 at place 01, 808 at 08, 840 and 8C0 at 40), only the direction of the rounding is wrong.
- GetIsReference finds two different references equal, or a reference different from itself. This part is judged on its own.

## Result

Not run yet.
