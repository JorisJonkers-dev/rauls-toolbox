---
id: fallout3-rest-and-healing
spec: fallout3/rest-radiation-healing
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

# Observation: what an hour of rest, food and drugs do

## Question

How much health does an hour of sleep, an hour of waiting and one food give in Fallout 3, and what does sleep in an own bed add?

## Hypothesis

One hour in any bed heals all health and all limbs, waiting heals nothing, food heals at once, and sleep in an own bed gives a tenth more experience for some hours.

## Tried above

- rung 1: the manual says that a bed heals and gives no number; the effect after sleep is only in the results of a search.

## Inputs

The unchanged Fallout 3 of the player, all add-ons off unless a step says otherwise. Values are set and read with the console. Endurance 5, level 1, health set to 50 of 200, one leg crippled.

1. Sleep 1 hour in a bed that belongs to nobody. Read health and the leg.
2. Wait 1 hour and 24 hours. Read the same.
3. Eat one food that heals; read the health after 0, 1, 5 and 20 seconds.
4. Use one stimpak with Medicine 10 and 90.
5. Sleep 1 and 8 hours in the player's own bed and in a paid one; is there a new effect, after how many hours of the game is it gone, and how much experience does one kill give before and after?
6. Radiation 450, sleep 8 hours, read radiation and Endurance.
7. Make the player depend on one drug, wait 7 and 30 days: is it still there?

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| step | id | none | The step |
| bed | enum | none | Nobody's, paid, the player's own, or none |
| hours | int | hours | Time slept or waited |
| medicine | int | points | The skill Medicine in step 4 |
| health_before | float | points | Health |
| health_after | float | points | Health |
| leg_condition | float | percent | Condition of the leg |
| seconds | duration | seconds | Time after eating |
| experience_gained | int | points | For the same kill |
| effect_present | bool | none | Steps 5 and 7 |
| effect_length | float | hours | How long the effect of step 5 lasts |
| days_waited | int | days | Step 7 |
| radiation | float | points | Step 6 |
| endurance | int | points | Step 6 |

## Expected

Step 1 ends at 200 health and a whole leg; step 2 at 50; step 3 at its highest after 0 seconds. In step 5 only the own bed gives an effect; it gives a tenth more experience.

## Proved wrong by

Waiting heals, one hour of sleep heals only a part, food still heals after 1 second, or the effect of the own bed is absent or adds something other than a tenth.

## Result

Not run yet.
