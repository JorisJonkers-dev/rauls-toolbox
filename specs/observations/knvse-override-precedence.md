---
id: knvse-override-precedence
spec: knvse/animation-folders
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-14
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

# Observation: which override wins when several match one actor and anim group

## Question

When a form folder, a plugin-wide folder, a JSON entry for the form, a global JSON entry and a script override all give a file for the same anim group of the same weapon, in what order are they preferred?

## Hypothesis

The order is: script override, then form folder or JSON entry for the form, then plugin-wide folder, then global JSON entry; and a conditional entry whose condition is false is skipped in favour of the next.

## Tried above

- rung 1: the mod's pages state only that a form folder wins over the plugin-wide folder, that script overrides stack, and that conditions are tried as a stack since version 12; the full order is not given.

## Inputs

The original game with the script extender and kNVSE. A test plugin with one weapon and five synthetic animation files for one attack anim group, each of a different length, placed as the five kinds of override. Equip the weapon on the player, call GetAnimationsByAnimGroup for the group, then attack once and read the playing sequence's end time with GetAnimationAttributes. Remove the winning override and repeat until none is left.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| winner | enum | none | Which of the five kinds supplied the sequence that played |
| listed_order | order | none | The order of the five kinds in the returned array |
| end_key_time | float | seconds | The end time of the played sequence, which identifies the file |

## Expected

The winner follows the hypothesised order in every round, and the array lists the kinds in the same order.

## Proved wrong by

Any round in which a kind lower in the hypothesised order plays while a higher one is present and unconditional.

## Result

Not run yet.
