---
id: fallout3-record-fields
spec: fallout3/weapons-and-repair
rung: 2
status: open
requested-by: JorisJonkers-dev
date: 2026-12-26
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

# Observation: which numbers the records of Fallout 3 really hold

## Question

How long are the fields of weapons, armour and ammunition in the files of Fallout 3, and which numbers for grips, attacks, skills, difficulty and lengths of effects occur in them?

## Hypothesis

The lengths and the numbers are those of the public pages of the format for Fallout 3, and none that belongs to New Vegas occurs.

## Tried above

- rung 1: the pages of fopdoc give the numbers and not which of them a file uses.

## Inputs

The player's own `Fallout3.esm` and the five add-ons, and beside them `FalloutNV.esm` and its add-ons, read as data with the project's reader of plugins. No text of a record is written down. Count for each game:

1. WEAP: the length of DNAM; each number of the grip, of the animation of the attack, of the animation for reloading and of the kind of weapon; each number of the skill; how many name a list of ammunition and how many one kind.
2. ARMO, ARMA and AMMO: the lengths of DNAM and DAT2.
3. NPC_: the length of DNAM and of DATA; the highest and the lowest number of each skill byte; whether the byte for Throwing is ever other than 0.
4. INFO: lines with the mark for a speech challenge, and each number of the field for the step of difficulty.
5. PERK: how many have the mark for a trait, how many can be played, each number of an entry point.
6. ALCH: food with an effect on health, by the length of that effect in seconds.
7. CTDA: each number of a function, and each number of a value from 41 to 76.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| game | enum | none | Fallout 3 or New Vegas |
| record_and_field | id | none | For example WEAP DNAM grip |
| number | int | none | The number found |
| item | id | none | Which of the seven items above |
| times | count | records | How many records have it |
| length | int | bytes | The length of a field |

## Expected

In Fallout 3: item 1, the grips are 171 to 173 and 255, the attacks for mines and throwing are 97, 103, 109, 115, 121, 127 and 133, and no weapon names a list of ammunition; item 2, DNAM of armour is 4 bytes long and AMMO has no DAT2; item 3, the byte for Throwing is 0 or like the others; item 4, in New Vegas no line has the mark; item 5, no entry point above 36 occurs; item 6, the length is 0 seconds; item 7, no condition names a value above 72.

## Proved wrong by

One of these is found: a weapon of Fallout 3 has a grip of 230 or more or names a list, a condition of Fallout 3 names a value above 72, a food of Fallout 3 has an effect longer than 0 seconds, or a line of New Vegas has the mark for a speech challenge.

## Result

Not run yet.
