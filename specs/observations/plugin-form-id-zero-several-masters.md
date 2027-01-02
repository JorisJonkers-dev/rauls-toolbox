---
id: plugin-form-id-zero-several-masters
spec: esm/form-ids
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

# Observation: which master the game takes for the top byte 00 when a plugin has several

## Question

In a plugin with two masters that both define the same object index, which of the two objects does a record with the top byte 00 change?

## Hypothesis

The object of the first master in the list of the plugin, whatever the load order of the masters is.

## Tried above

- rung 1: the xEdit manual gives 00 to the first master for a tool that reads the file (specs/esm/form-ids.md C20). One sentence of the Oblivion page on form ids can be read as 00 for any master. No page tells what the game does.
- rung 2: the plugins of the game roots have 0 or 1 master (observation:plugin-form-id-top-byte). The request plugin-form-id-several-masters counts plugins of mods, which shows what tools wrote and not what the game does.

## Inputs

The original with the script extender xNVSE and no other extender plugin; no capture plugin takes part. Four plugins made by this project with the writer of `crates/nvdata-testkit`, from the record layouts of `crates/nvdata-records/layouts/fnv/`. The base master is not in the master lists of T and T2, so that 00 can name a plugin whose content is known; their forms need nothing from it. All forms are miscellaneous items, told apart by their weight.

| Plugin | Masters, in order | Items: id in the file, weight |
| --- | --- | --- |
| A | none | 00000800, 10; 00000801, 11 |
| B | none | 00000800, 20; 00000801, 21 |
| T | A, B | 00000800, 30; control 01000801, 31 |
| T2 | B, A | 00000800, 40; control 01000801, 41 |

A and B define the same two object indexes. So the control changes an item that can be read whether the top byte counts in the list of the plugin or in the load order.

What runs is written by `observe write plugin-form-id-zero-several-masters --out <folder>`, the `observe` command of `crates/nvdev-lab`: five starts, each from a fresh start of the game — `cal-a-b` (A and B alone, the calibration), `t-a-b` (T with A loaded before B), `t-b-a` (T with B before A), `t2-a-b` and `t2-b-a` (the same two with T2). All forms are base forms, so every start runs at the main menu; no world is needed. Each start has the script text `nvse/user_defined_functions/plugin-form-id-zero-several-masters/probe.txt`, the load order and a numbered START-HERE page. The script is a text file and not compiled bytes in the plugin: no crate of this project encodes a program back to compiled bytes, and the opcodes of the extender's functions are not known (the observation `xnvse-function-opcodes` is open). xNVSE compiles it at run time with `CompileScript` (specs/script/xnvse-scripts-and-variables.md C20 to C23; the geckwiki page of CompileScript, saved 2026-11-21).

Find a form with three functions of the extender itself, which are no part of JIP LN: [GetModIndex](https://geckwiki.com/index.php?title=GetModIndex&oldid=29906) gives the place of a plugin, [BuildRef](https://geckwiki.com/index.php?title=BuildRef&oldid=28829) makes a form from a place and an object index, the index in decimal, and [IsFormValid](https://geckwiki.com/index.php?title=IsFormValid&oldid=38932) tells whether a form is there. Ask IsFormValid before anything else is done with the form, since a wrong one can end the game. Read the weight with GetWeight.

The person installs the folder as a mod (with a mod manager or by copying it into the Data folder), activates the plugins of one start in the order of its `load-order.txt`, starts the game, and types the console line of the start, for `t-a-b`:

`Call (CompileScript "plugin-form-id-zero-several-masters/probe.txt") "observe34-t-a-b.txt" "t-a-b"`

The calibration comes first, in the start `cal-a-b`: with A and B alone, the weights at the places of A and B are those of the table, and nothing is found under the two object indexes at place 00, the base master. The script prints an `item` row per look: `observe plugin-form-id-zero-several-masters item setup=0 asked=<0|1|2> idx=<n> found=<0|1> weight=<f>`, with `asked` 0 = A, 1 = B, 2 = place 00, and `idx` in decimal (2048 = 000800, 2049 = 000801). If something is found at place 00, take two other indexes for all four plugins.

In each of the four setups the script records the weights of 000800 and 000801 at the places of A and of B, and looks for a form 000800 at the place of T or T2 and at place 00, and prints one `setup` row: `observe plugin-form-id-zero-several-masters setup setup=<1-4> weight_a_800=<f> weight_b_800=<f> weight_a_801=<f> weight_b_801=<f> form_at_t_800=<0|1> form_at_00_800=<0|1> control_changed=<0|1> found_all=<0|1>`, with `setup` 1 = T with A before B, 2 = T with B before A, 3 = T2 with A before B, 4 = T2 with B before A. A setup in which the control changes neither of the two items (`control_changed` = 0) says nothing about 00: the plugin was not read as this request expects.

Then the script prints `done plugin-form-id-zero-several-masters start=<name>`, which names the start, and ends the game with `Con_QuitGame` (specs/script/xnvse-debugging.md C30). The lines go into the console output file of the start (`observe34-cal-a-b.txt`, `observe34-t-a-b.txt`, and so on) with `Con_SCOF` (specs/script/xnvse-debugging.md C9). Numbers and ids only: whole numbers in decimal, ids as eight hexadecimal digits [hypothesis: specs/script/xnvse-string-formatting.md C13 does not state how many digits a loaded id gets], floats as the script prints them, flags as 0 or 1. After all five starts have run, one read with all five files prints the recorded values and the verdict: `observe read plugin-form-id-zero-several-masters <game folder>/observe34-cal-a-b.txt <game folder>/observe34-t-a-b.txt <game folder>/observe34-t-b-a.txt <game folder>/observe34-t2-a-b.txt <game folder>/observe34-t2-b-a.txt`. Each file holds one start: exactly one end marker, which names the start, and only the rows of that start; a start that is missing, named twice, or a row in the file of the wrong start is not decided, with the reason. Every line that begins with the prefix of the tool must belong to one row of the start, with all of the row's keys and a value that parses, in front of the end marker; anything else is not decided, with the line in the reason. The tool never changes the game's own folder; the console output file lands in the game's installation folder and is deleted there by hand. A result comes from the extender, a compatibility layer: class B and provisional until it is cross-checked on the original game alone (ADR 0040).

If the game refuses plugins without the base master, use the other form and say so in the result. It tells the order of the list and the load order apart in one half only, since the base master always loads first. This form is not written by `observe write`: X and Y must be chosen from the game's data, and the plugins and the script text for it are left to the person who runs it.

- A has the base master as its master. X and Y are the object indexes of two miscellaneous items of the base master. A has two items of its own with the same indexes: X with the weight 12 and Y with the weight 13.
- T has the masters base master and A: a record with the top byte 00, the index X and the weight 30, and the control with the top byte 01, the index Y and the weight 31.
- T2 has the masters A and base master: a record with the top byte 00, the index X and the weight 40, and the control with the top byte 01, the index Y and the weight 41.

In T the first master of the list is also the first in the load order; in T2 it is not, so T2 decides. If the game refuses T2, or its control changes neither Y, the question stays open. A result of T alone is then no support for the hypothesis.

## Recorded values

The print-out has one line per row, `observe plugin-form-id-zero-several-masters <step> <key>=<value> …`, with the steps `item` and `setup`, and ends with `done plugin-form-id-zero-several-masters start=<name>`, one file per start.

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| setup | enum | none | The start: 0 = A and B alone (the calibration), 1 = T with A before B, 2 = T with B before A, 3 = T2 with A before B, 4 = T2 with B before A (all steps) |
| asked | enum | none | The place asked about: 0 = A, 1 = B, 2 = place 00 (step `item`) |
| idx | int | none | The object index in decimal: 2048 = 000800, 2049 = 000801 (step `item`) |
| found | bool | none | Whether a form stands under that place (step `item`) |
| weight | float | none | Weight of the item, which tells whose record is in force (step `item`) |
| weight_a_800 | float | none | Weight of the item 000800 of A (step `setup`) |
| weight_b_800 | float | none | Weight of the item 000800 of B (step `setup`) |
| weight_a_801 | float | none | Weight of the item 000801 of A (step `setup`) |
| weight_b_801 | float | none | Weight of the item 000801 of B (step `setup`) |
| form_at_t_800 | bool | none | Whether a form 000800 exists at the place of T or T2 (step `setup`) |
| form_at_00_800 | bool | none | Whether a form 000800 exists at place 00 (step `setup`) |
| control_changed | bool | none | Whether the control changed an item (step `setup`) |
| found_all | bool | none | Whether all four weights were read (step `setup`) |

The other form of this request, with the indexes X and Y of the base master, is not written by the tool and prints no rows of it; its keys are left to the person who runs it.

## Expected

| Setup | 000800 of A | 000800 of B | 000801 of A | 000801 of B |
| --- | --- | --- | --- | --- |
| T, both load orders | 30 | 20 | 11 | 31 |
| T2, both load orders | 10 | 40 | 41 | 21 |

No form 000800 exists at the place of T or T2, nor at place 00.

In the other form, with T: X of the base master weighs 30, X of A stays 12, Y of A weighs 31, and Y of the base master keeps its weight. With T2: X of A weighs 40, X of the base master keeps its weight, Y of the base master weighs 41, and Y of A stays 13.

## Proved wrong by

In setups whose control changes an item, any pattern but the first. Read it over all setups:

| The item changed by the record with 00 | What 00 means |
| --- | --- |
| Always that of the first master in the list | The hypothesis holds. |
| Always that of the last master in the list | The last master. |
| Always that of the master loaded first, or always that of the one loaded last | A place in the load order, not in the list. |
| Those of both masters | Any master, as the sentence of the Oblivion page can be read. |
| None, and a form exists at the place of T | The plugin itself. |
| None, and a form exists at place 00 | The id is taken as it stands, as a form of the base master. |
| None, and no new form exists | The game drops the record. |
| Anything else | A rule that is not known yet. Write a new request. |

The control says the same for the top byte 01: the item of the second master in the list, or that of the master loaded second. Where it follows the load order, the claims about every top byte below the number of masters are wrong, and not only those about 00.

## Result

Not run yet.
