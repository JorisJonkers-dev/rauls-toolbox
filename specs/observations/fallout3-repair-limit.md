---
id: fallout3-repair-limit
spec: fallout3/weapons-and-repair
rung: 3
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

# Observation: how far and how much a repair goes

## Question

Which condition does a thing have after a repair in Fallout 3, given the skill and the two conditions, and how far does a trader repair?

## Hypothesis

A repair ends at the skill in percent, and a trader ends at the skill of the trader.

## Tried above

- rung 1: the limit is on a page of the GECK wiki; the page Item Repair Formula of the wiki for Fallout 3 refuses automated readers.

## Inputs

The unchanged Fallout 3 of the player, all add-ons off unless a step says otherwise. Values are set and read with the console. Two weapons of one kind.

1. Repair skill 10, 25, 50, 75, 100; conditions 20 and 20 percent; repair and read the condition after it.
2. Skill 100; conditions 20 and 80, 80 and 20, 50 and 50.
3. Skill 30 and a weapon at 60 percent: is a repair offered?
4. Steps 1 to 3 with an armour.
5. A trader and a companion who repair: read their Repair, give a weapon at 10 percent, and read the condition and the price.
6. Build one weapon at a bench with Repair 25 and 75, with one and with three copies of its plan.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| step | id | none | The step |
| thing | enum | none | Weapon or armour |
| repaired_by | enum | none | The player, a trader or a companion |
| offered | bool | none | Whether a repair is offered, step 3 |
| repair_skill | int | points | Of the one who repairs |
| condition_kept | float | percent | Of the thing that is repaired, before |
| condition_used | float | percent | Of the thing that is used up |
| condition_after | float | percent | Afterwards |
| price | int | caps | Only step 5 |
| plans | count | copies | Only step 6 |

## Expected

With skill 50 no repair goes above 50 percent, and step 3 offers none.

## Proved wrong by

A repair with skill 25 ends above 25 percent.

## Result

Not run yet.
