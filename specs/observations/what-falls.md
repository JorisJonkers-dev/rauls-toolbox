---
id: what-falls
spec: weather/weather-climate-and-day
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-28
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

# Observation: when it rains and flashes, and what a flash lights

## Question

Does a weather of the class rainy or snow show anything that falls when it names no model? How does what falls come and go while the weather changes? How many flashes come with each number for lightning, how long does one last, how bright is it, and what does it light?

## Hypothesis

Nothing falls without a model, because the rain of one addon is switched on by a script ([what-falls-counted](what-falls-counted.md)). With a model it begins at the first byte as a part of 255 of the change and is whole at its end, and it goes evenly up to the second byte. Lightning comes only in a weather of the class rainy, at moments by chance, and lights the land and the clouds in its colour.

## Tried above

- rung 1: the pages of the record and of GetWeatherTraitNumeric name the numbers and give no unit, and that of TriggerLightningFX says that it works only outside and while it rains.
- rung 2: the files say which weathers have which numbers, and not what the numbers do.

## Inputs

The original game, New Vegas and then Fallout 3, each with its script extender. A plugin of this project's own, made by code, with a flat empty worldspace, a grey card on the ground, and weathers whose sky, fog and light are grey and stay so. The model of what falls is made by code too: a white square that falls slowly.

1. A weather of each class without the model, and the same with it. Ten seconds of pictures of each.
2. From a pleasant weather to a rainy one with the model and back, with 0, 64, 128 and 255 for each of the two bytes and a change of 60 seconds. A picture every second.
3. A rainy weather with 0, 15, 50, 138 and 255 for how often lightning comes, a red one and a white one. Ten minutes of each at 60 pictures a second, with the camera on the card and on the sky.
4. The same with 255 in a weather of the class cloudy.
5. TriggerLightningFX every ten seconds in a rainy weather whose number for lightning is 0.

All pictures stay private.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| percent | float | none | GetCurrentWeatherPercent |
| squares | int | none | How many squares are in the picture |
| at | float | s | When a flash begins |
| card | int | of 255 | The red, the green and the blue number of the card |
| sky | int | of 255 | The same of the sky straight up |

## Expected

1: squares with the model and a class of 4 or 8 only. 2: the first square comes at the first byte and the last one goes at the second. 3: about 70 flashes in ten minutes with 138, each shorter than half a second, on the card and on the sky. 4: none. 5: one for each call.

## Proved wrong by

Squares without the model or in a weather of another class, flashes at even times, or a flash that is seen on the sky alone.

## Result

Not run yet.
