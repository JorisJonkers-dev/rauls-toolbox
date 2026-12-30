---
id: what-falls-counted
spec: weather/weather-climate-and-day
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-28
game: the owner's New Vegas and Fallout 3 data folders, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: Tale of Two Wastelands
scenario: none
capture: what-falls-2026-12-27
runs: 1
reproduced-by: none
---

# Observation: which weathers bring rain, snow and lightning

## Question

Which weathers of both games name a model of what falls, which have the class rainy or snow, and which numbers do they have for what falls and for lightning?

## Hypothesis

Every weather of the class rainy or snow names a model.

## Tried above

- rung 1: the page of the record names the fields and not what the weathers of the games have in them.

## Inputs

The weathers in the plugins of both games in one, read as data with the project's readers. Of each take the class, whether it has a model of what falls, the two bytes of what falls, the three bytes of lightning and its colour. Then the things and the emitters of both games whose model has a system of particles that is rain or snow by its name, and how often each is placed. Write down no name and no path.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| class | int | none | The class of the weather |
| has_model | bool | none | Whether it names a model of what falls |
| falls | int | of 255 | The two bytes of what falls |
| flashes | int | of 255 | The two bytes of lightning, and how often it comes |
| placed | int | none | How many of a thing that rains or snows stand in the worlds |

## Expected

A model for each weather of the class rainy or snow.

## Proved wrong by

A weather of one of the two classes without a model.

## Result

Proved wrong.

- **Models.** None of the 109 weathers names one.
- **Classes.** Two are rainy and one is snow. 77 are pleasant and 8 have no class. The others are cloudy.
- **Numbers.** The two rainy ones have 52 and 128 for what falls, 128 and 128 for lightning, 138 for how often it comes, and white. 17 cloudy ones have 0 and 255 for what falls, and 20 have 0 and 255 for lightning with 50 or 15 for how often it comes. Two of the others have such numbers too.
- **Things that rain.** The rain of one addon is four things with particles. Each stands once, all in one cell, and all are off at the beginning, so a script has to switch them on. Two more things that rain are in other addons. The snow of another addon is placed by hand like any other thing.
