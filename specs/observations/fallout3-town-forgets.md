---
id: fallout3-town-forgets
spec: fallout3/crime-and-owners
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

# Observation: how long a town of Fallout 3 stays angry

## Question

After how many hours away does a town of Fallout 3 that attacked the player let him in again, and does it need that the cells were reset?

## Hypothesis

The anger ends for some towns after about three days away, together with the reset of the cells, and for others never.

## Tried above

- rung 1: the manual says that some towns forget after a few days and names neither the towns nor the days.

## Inputs

The unchanged Fallout 3 of the player, all add-ons off unless a step says otherwise. Values are set and read with the console. Three towns, chosen by the form ids of their factions. A saved game before each.

1. Hit one person until the town attacks. Leave the place.
2. Wait in a far cell for 24, 48, 72, 96, 168 and 240 hours, each from the same saved game, and come back. Does anybody attack within one minute?
3. The same with one person killed.
4. After a theft that was seen: does a person ask for a payment, take the thing back, or attack?
5. Put the weapon away during the fight of step 1: how many stop?

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| town | id | none | The form id of its faction |
| cause | enum | none | Attack, killing or theft |
| hours_away | int | hours | Time away |
| attacked | bool | none | Whether somebody attacks |
| accepted_yield | count | persons | Step 5 |
| asked_payment | bool | none | Step 4 |

## Expected

No attack after 96 hours in at least one town, and an attack after 240 hours in another.

## Proved wrong by

Every town attacks after 240 hours, or every town is calm after 24.

## Result

Not run yet.
