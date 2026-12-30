---
id: lights-of-rooms
spec: light/rooms-and-lamps
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-27
game: the owner's New Vegas data folder, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: Tale of Two Wastelands
scenario: none
capture: count-of-lights-2026-12-27
runs: 1
reproduced-by: none
---

# Observation: what the rooms and the placed lamps of both games state

## Question

What does the number for the radius of a placed lamp mean, which way do the two numbers for the directed light point, and how dark are the rooms by their own records?

## Hypothesis

The number of a placed lamp is its radius and takes the place of that of its lamp. The directed light comes from where its two numbers point.

## Tried above

- rung 1: the pages of the records at fopdoc name the fields and give no meaning for either of them.

## Inputs

The plugins of New Vegas, its add-ons and the package Tale of Two Wastelands, which holds Fallout 3 and its add-ons, read as data. The last plugin that has a record counts. For every reference to a lamp take the radius of the lamp, XRDS of the reference, and in which kind of place it is. For every room take its ten values, with those that its marks take from its template. Write down no text of a record.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| radius | int | units | The radius of the lamp |
| of_the_place | float | units | XRDS of the reference |
| fade | float | none | The fade of the lamp |
| exponent | float | none | The exponent of the lamp |
| around | int | none | The three bytes of the light around |
| directed | int | none | The three bytes of the directed light |
| rotation | int | degrees | The two numbers for its direction |
| fog | float | units | Its near and its far distance, and its power |

## Expected

No number of a placed lamp is below 0. Z of the directed light is between 0 and 90 in most rooms, so that the light comes from above.

## Proved wrong by

Numbers of placed lamps below 0, or a directed light that points down in most rooms.

## Result

Proved wrong in both.

**The radius.** 28,028 references hang a lamp, 26,553 of them in rooms, and 22,927 state the number. It is below 0 in 8,129. The sum with the radius of the lamp is above 0 for all 22,927: the least is 22 units, and the median of those with a number below 0 is 182. The number furthest below 0 is 0.925 times the radius of its lamp. Of the numbers from 0 on more than half are smaller than half of the radius of the lamp. So the number is added. Read as the radius itself it puts out 7,910 lamps in 737 of the 987 rooms that have any, and in 263 of those at least every second one.

**The directed light.** Of 1,100 rooms 572 have one that is not black, and 421 of these have numbers that are not both 0. The sine of Z is below -0.3 in 336 and above 0.3 in 51. The most frequent number is 270, in 189 rooms, and in 27 of the 44 templates with such a light. So the two numbers say where the light goes, as a light from below is rare.

**How dark they are.** The mean of the three bytes of the light around is 36 in the median room and 87 in one of twenty. The fade of a lamp is above 1 in 590 of 975 lamps and at least 2 in 275. The exponent is 1 in 921. Of the 1,019 rooms with a fog it begins at 40 units and ends at 4,000 in the median, and its power is 1 in 581, less in 271 and more in 167.
