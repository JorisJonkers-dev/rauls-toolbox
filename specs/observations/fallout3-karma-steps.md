---
id: fallout3-karma-steps
spec: fallout3/karma-and-reputation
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

# Observation: what a deed costs or gives in karma

## Question

How much karma do a theft, a killing and a trespass cost in Fallout 3, does it matter whether somebody sees it, and where are the ranks and the ends of the scale?

## Hypothesis

Every stolen thing costs the same small number whether or not it is seen; the ranks change at 250 and 750 on both sides; the scale ends at 1,000 on both sides.

## Tried above

- rung 1: the pages on karma of the wikis for players refuse automated readers.

## Inputs

The unchanged Fallout 3 of the player, all add-ons off unless a step says otherwise. Values are set and read with the console. Karma set to 0 before each step, value 23 read after it.

1. Steal one cheap and one dear thing unseen, then both seen by the owner.
2. Pick a pocket unseen; open an owned lock unseen.
3. Kill a peaceful person, an evil one, and an animal.
4. Set karma to 249, 250, 749, 750, -249, -250, -749, -750 at level 2 and at level 15 and write down which rank and which title the page of the state shows, as a number of the list and not as the word.
5. Set 2,000 and -2,000 and read back.
6. Karma 1,000 at level 10, ten days of travel by day; does a group with orders to kill the player come? The same with -1,000.
7. Steps 1 to 3 in New Vegas, with the reputation of the owner's faction before and after.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| game | enum | none | Fallout 3, or New Vegas in step 7 |
| deed | id | none | The step |
| level | int | none | Level of the player |
| item_value | int | caps | Value of the stolen thing, step 1 |
| karma_before | float | points | Value 23 before the deed |
| seen | bool | none | Whether somebody saw it |
| karma_after | float | points | Value 23 |
| rank | order | none | 1 very evil to 5 very good |
| title_number | int | none | A number for each different title |
| days_travelled | int | days | Step 6 |
| hunters_came | bool | none | Step 6 |
| reputation_change | float | points | Step 7 |

## Expected

The thefts of step 1 cost the same for the cheap and the dear thing, seen or not. The rank changes at 250 and 750 at both levels, and only the title is another at level 15.

## Proved wrong by

A theft costs no karma when it is seen, or when it is not, or the dear thing costs more than the cheap one; or the rank changes at another number.

## Result

Not run yet.
