---
id: placed-kinds-and-models
spec: records/what-is-seen
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-27
game: the owner's New Vegas and Fallout 3 data folders with their add-ons, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: none
scenario: none
capture: a program outside the repository that reads the records of the plugins, and one that reads every model with `nvdata-nif`
runs: 2
reproduced-by: none
---

# Observation: what kinds of objects are placed, and which of their models fits the box of the record

## Question

Of which types are the objects that lie in the two games, which parts of their records name a model, and is the box in a record that of the default model or of the one for the world?

## Hypothesis

Everything that can be carried is placed somewhere, and so are groups of objects. No list is. The box of a weapon with two models is that of `MOD4`, and that of an armour is that of `MOD2`.

## Tried above

- rung 1: the pages in [what-is-seen](../records/what-is-seen.md) name the models. The page on the weapon calls the fourth one the effect of the scope, and another page says that a weapon has a model for the world without saying where it is.

## Inputs

All plugins of a game in the order in which it loads them, the last one that has a record winning, and all models in its archives. A reference counts when it is not deleted and has a place. For each object that a reference names, take the type of its record, which of `MODL`, `MOD2`, `MOD3` and `MOD4` it has, and its box in `OBND`. For each model, take the box of all corners that are drawn. A box fits when none of its six numbers is more than 1.5 units away.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| placed | count | references | By the type of the object |
| models of a placed object | count | references | By which of the four parts it has |
| box of a weapon | count | records | Weapons with a box and both models, by which of the two it fits |
| box of an armour | count | records | The same for armour |
| lists | count | references | References that name a list of objects |

## Expected

The box fits `MOD4` and `MOD2` wherever it does not fit both, and no list is placed.

## Proved wrong by

A box that fits the default model of many weapons and not the fourth one, or a reference that names a list.

## Result

Run on 2026-12-27 over ten plugins of New Vegas and six of Fallout 3. 419,639 and 739,837 references place something that is no person or creature.

**The types that nobody showed before:**

| Type | New Vegas | Fallout 3 | Models of those |
| --- | --- | --- | --- |
| ALCH | 5,600 | 6,832 | all `MODL` |
| SCOL | 1,292 | 811 | all `MODL` |
| WEAP | 900 | 1,908 | see below |
| AMMO | 649 | 1,363 | all `MODL` |
| CHIP | 623 | 0 | all `MODL` |
| ARMO, ARMA | 343 | 397 | see below |
| NOTE | 120 | 101 | `MODL`, but for two and one that have none |
| CCRD | 21 | 0 | all `MODL` |

CMNY and IMOD are placed nowhere, and can come into the world when somebody drops one. No reference names an LVLI, LVLC or LVLN.

**Weapons.** Every placed one has `MODL` or `MOD4` but for two references in New Vegas. 14 and 15 references name one that has no `MODL`, and all of these have `MOD4`: weapons for the hand. Of the weapons with a box and both models, 14 in New Vegas and 16 in Fallout 3 fit `MOD4` alone, 8 and 0 fit both because the two are alike, 12 and 6 fit neither, and none fits `MODL` alone. So the box is made from the model for the world, and that one is `MOD4`.

**Armour.** 337 of 343 references in New Vegas and all 395 in Fallout 3 name an armour with `MOD2`. The other 6 have none of the two for the world, and neither have the two ARMA that Fallout 3 places once each. Of the armour with a box and with models that are drawn without bones, 33 and 42 fit `MOD2` alone, 7 in each game fit it and others, 7 and 5 fit none, and none fits another one alone.

A box is made by the editor, so it says which model the editor takes for the world, and not what the game does.
