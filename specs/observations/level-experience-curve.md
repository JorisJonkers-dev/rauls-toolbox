---
id: level-experience-curve
spec: actors/levels
rung: 3
status: open
requested-by: porter
date: 2027-01-02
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

# Observation: how much experience a level needs, and what the highest level does

## Question

How much experience raises a character from each level to the next in Fallout 3 and in New Vegas, what numbers do the settings iXPBase, iXPBumpBase and iMaxCharacterLevel hold, where does a new character begin, and what becomes of experience given at the highest level? The setting iMaxCharacterLevel alone is not that level: each add-on raises it by a built-in 5 (specs/fallout3/levels-and-perks.md C3, specs/tweaks/settings-misc.md C5), so what the game does with experience given at the level the setting names, with and without the add-ons, is open.

## Hypothesis

The experience from a level to the next is iXPBase plus iXPBumpBase for each level already reached beyond the first. A new character begins at level 1 with no experience. At the highest level no level is taken; whether the experience is counted there is open, because the setting alone is not the highest level.

## Tried above

- rung 1: the page Settings of the GECK wiki names iXPBase and iXPBumpBase and gives no numbers and no rule for how they combine, as specs/fallout3/levels-and-perks.md records; the numbers of Fallout 3 documented there fit the rule with 200 and 150. No page was opened for this request.
- rung 2: the request fallout3-setting-records reads the numbers that the files of both games hold.

## Inputs

The original game, in both games separately, with a plugin of this project's own. A script of the plugin gives experience with the function RewardXP and reads the level with GetLevel and what GetXPForNextLevel returns after each gift (the names of the three functions are as [game-function-numbers](game-function-numbers.md) records). Start a new game with no perk and no trait. Give 100 at a time and read after each gift until two levels are reached. Then give one less than the last step, read, and give one more, read. Repeat near the highest level, with iMaxCharacterLevel as the files hold it: give a large amount once, read, give again, read. Read the three settings once. Write down each reading.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| game | enum | none | Fallout 3 or New Vegas |
| level | int | none | The level before the gift |
| given | int | points | The experience given |
| level_after | int | none | The level after the gift |
| next_level | int | points | What GetXPForNextLevel returns after the gift |
| setting | id | none | iXPBase, iXPBumpBase or iMaxCharacterLevel |
| number | int | none | The number the setting holds |

## Expected

In Fallout 3 the steps are 200, 350, 500 and grow by 150, and the settings hold 200 and 150. A gift that reaches exactly the step raises the level, and one less does not. At the highest level no level is taken; whether experience is counted there is what the request answers.

## Proved wrong by

Steps that do not grow by a constant, settings with other numbers, a gift at the border that raises no level, a new character that begins elsewhere, or a level taken at the highest level.

## Result

Not run yet.
