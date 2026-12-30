---
id: sun-glare-and-stars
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

# Observation: the glare of a sun that is hidden, and whether the stars turn

## Question

What becomes of the glare when something stands before the sun: a wall, half a wall, a leaf with holes, a cloud? Is it weaker or smaller, and how fast does it change? Does it also hang on how near the sun is to the middle of the screen? Do the stars move in the course of a night, about which axis and how fast?

## Hypothesis

The glare is multiplied with 0.25 and three quarters of the share of the sun that is seen, so it is a quarter when hardly anything is seen. A sun that is hidden as a whole has none. Where the camera looks does not matter. The stars stand still.

## Tried above

- rung 1: no page that can be read says it. The pages about the settings refuse to be read by a program.
- rung 2: both games have the setting `fSunMinimumGlareScale` with the value 0.25. So there is a scale, and nothing says of what or by what: the strength or the width of the glare, by what is seen of the sun or by where the camera looks. No setting in the plugin or in the file with the settings names a movement of the stars. An older game of the same maker has such settings.

## Inputs

The plugin of the request [sky-of-the-files](sky-of-the-files.md) with a black sky, no clouds, a glare of 255 and a picture of the glare that is one grey of 64 to its edges. The sun is black, so only the glare is seen. The time stands still at 9:00, and a grey screen of the size of a house stands on rails before the sun.

1. The screen hides none, a quarter, half, three quarters and all of the disc of the sun, first from the side and then from below. A second time all of the disc, and as much beside it as the glare is wide.
2. The same with a screen that has holes over half of its face, and with a layer of clouds whose alpha is 128.
3. Nothing before the sun, and the camera turned away from it by 0, 10, 20, 30 and 40 degrees.
4. The screen goes away at once, and there is a picture every sixtieth of a second for two seconds.
5. A night without a moon and with a picture of the stars that is a white dot at each of six places. The same view to the north at 45 degrees up at 22:00, 0:00, 2:00 and 4:00, and again on the next night at 22:00.

All pictures stay private.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| hidden | float | none | The share of the disc that the screen hides |
| aside | float | degrees | From the middle of the picture to the sun |
| glare | int | of 255 | The number of the sky 10 degrees beside the sun |
| width | float | degrees | How wide the glare is |
| frame | int | none | The picture after the screen went away |
| dot | int | none | Which of the six dots |
| x, y | int | pixels | Where that dot is |

## Expected

1: 64, 52, 40, 28 and 0, and the same width each time. The screen beside the sun changes nothing. 2: 40 for both. 3: 64 each time. 4: the whole glare at the first picture. 5: each dot at the same place each time.

## Proved wrong by

A glare that is seen around a screen that hides the whole sun, one that gets smaller and not weaker, a number that hangs on where the camera looks, or a dot that moves.

## Result

Not run yet.
