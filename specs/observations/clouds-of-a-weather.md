---
id: clouds-of-a-weather
spec: weather/weather-climate-and-day
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-27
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

# Observation: how the clouds of a weather move and which colours they have

## Question

How fast and to which side does each layer of clouds move, by the speed in the record and by the wind? Which colour does a layer show, by its picture, its colour in the record and how thick the picture is? How does one weather's clouds become those of the next one, and are they in front of the sun and the stars? Is a shadow under thick clouds as dark as under a clear sky?

## Hypothesis

A picture moves along its width by the speed divided by 2550 as a part of that width in each second of real time, always to the same side. The number of the picture is multiplied by the number of the colour for the time of the day. While a weather changes both have their clouds, each with its share. The clouds are in front of the sun, the moons and the stars. They change no shadow: how dark one is follows from the light around and the sunlight of the weather alone.

## Tried above

- rung 1: the page of the record names the pictures, the speeds and the colours, and divides the speed by 2550. It gives no unit, no side and no way of mixing.
- rung 2: the models and the pictures say which layer is on which shape ([shapes-of-the-sky](shapes-of-the-sky.md)), and nothing of how it moves.

## Inputs

The original game, New Vegas and then Fallout 3, each with its script extender. A plugin of this project's own, made by code, with a flat empty worldspace, a climate without a rising or a setting sun near noon, and weathers without fog whose image space changes nothing. The pictures of clouds are made by code too: black numbers from 0 to 15 on a grey of 128, thick in the upper and half as thick in the lower half. In each weather one of the four layers has such a picture and the others have none. Look straight up for the first and the last layer and level to the south for the second and the third. Make a picture every second for a minute with the speeds 0, 51, 128 and 255, with a wind of 0 and of 255. Then stand still at speed 0 and give the layer the colours white, a grey of 128, red, and black. Then let a weather with a red layer go over into one with a blue layer with the slowest and the fastest change. Then look at the sun at noon and at the stars at midnight through each half of a picture. At last put a post on white ground and look at its shadow at noon, in two weathers with the same colours, one without clouds and one with four thick layers, and each of them with the class pleasant and with the class rainy. All pictures stay private.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| layer | int | none | The number of the layer, from 0 |
| speed | int | none | The byte in the record |
| moved | float | parts of a width | How far the numbers moved |
| seconds | float | seconds | In which real time |
| heading | float | degrees | To which side they moved |
| shown | int | of 255 | The red, the green and the blue number of a thick place in the picture of the game, one after the other |
| behind | int | of 255 | The same three of the sky beside it |
| share | float | none | How far the change of the weather is |
| shadow | int | of 255 | The number of the ground in the shadow of the post and beside it, by weather |
| sun_is_seen | bool | none | Whether the sun or a star is seen through a thick place |

## Expected

At 255 the numbers move a tenth of the width in a second, and the wind changes nothing. A grey of 128 with a colour of 128 shows 64. Half of the way between two weathers a layer is purple. Neither the sun nor a star is seen through a thick place. The shadow of the post is the same in all four weathers.

## Proved wrong by

Another way than a tenth of the width at 255, a layer that moves with the wind, a colour that is no product, a moment of the change in which more of the sky is seen than before and after it, a sun in front of the clouds, or a shadow that is another one under clouds.

## Result

Not run yet.
