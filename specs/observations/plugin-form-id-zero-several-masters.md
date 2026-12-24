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

The original with the script extender and the capture plugin of this project, and no other extender plugin. Four plugins made by this project. The base master is not in the master lists of T and T2, so that 00 can name a plugin whose content is known; their forms need nothing from it. All forms are miscellaneous items, told apart by their weight.

| Plugin | Masters, in order | Items: id in the file, weight |
| --- | --- | --- |
| A | none | 00000800, 10; 00000801, 11 |
| B | none | 00000800, 20; 00000801, 21 |
| T | A, B | 00000800, 30; control 01000801, 31 |
| T2 | B, A | 00000800, 40; control 01000801, 41 |

A and B define the same two object indexes. So the control changes an item that can be read whether the top byte counts in the list of the plugin or in the load order.

Find a form with three functions of the extender itself, which are no part of JIP LN: [GetModIndex](https://geckwiki.com/index.php?title=GetModIndex&oldid=29906) gives the place of a plugin, [BuildRef](https://geckwiki.com/index.php?title=BuildRef&oldid=28829) makes a form from a place and an object index, and [IsFormValid](https://geckwiki.com/index.php?title=IsFormValid&oldid=38932) tells whether a form is there. Ask IsFormValid before anything else is done with the form, since a wrong one can end the game. Read the weight with GetWeight. The calibration comes first: with A and B alone, the weights at the places of A and B are those of the table, and nothing is found under the two object indexes at place 00, the base master. If something is, take two other indexes for all four plugins.

Run four setups, each from a fresh start: T with A loaded before B, T with B before A, and the same two with T2. In each, record the weights of 000800 and 000801 at the places of A and of B, and look for a form 000800 at the place of T or T2 and at place 00. A setup in which the control changes neither of the two items says nothing about 00: the plugin was not read as this request expects.

If the game refuses plugins without the base master, use the other form and say so in the result. It tells the order of the list and the load order apart in one half only, since the base master always loads first.

- A has the base master as its master. X and Y are the object indexes of two miscellaneous items of the base master. A has two items of its own with the same indexes: X with the weight 12 and Y with the weight 13.
- T has the masters base master and A: a record with the top byte 00, the index X and the weight 30, and the control with the top byte 01, the index Y and the weight 31.
- T2 has the masters A and base master: a record with the top byte 00, the index X and the weight 40, and the control with the top byte 01, the index Y and the weight 41.

In T the first master of the list is also the first in the load order; in T2 it is not, so T2 decides. If the game refuses T2, or its control changes neither Y, the question stays open. A result of T alone is then no support for the hypothesis.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| setup | enum | none | Which of the four setups, or the other form |
| weight_a_800 | float | none | Weight of the item 000800 of A |
| weight_b_800 | float | none | Weight of the item 000800 of B |
| weight_a_801 | float | none | Weight of the item 000801 of A |
| weight_b_801 | float | none | Weight of the item 000801 of B |
| form_at_t_800 | bool | none | Whether a form 000800, or X, exists at the place of T or T2 |
| form_at_00_800 | bool | none | Whether a form 000800 exists at place 00 |
| weight_base_x | float | none | Other form only: weight of the item X of the base master |
| weight_base_y | float | none | Other form only: weight of the item Y of the base master |
| weight_a_x | float | none | Other form only: weight of the item X of A |
| weight_a_y | float | none | Other form only: weight of the item Y of A |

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
