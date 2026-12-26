---
id: wind-direction-rule
spec: weather/weather-climate-and-day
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

# Observation: where the direction of the wind comes from

## Question

When does the direction of the wind change, which directions occur, and what does the number for its speed mean?

## Hypothesis

The direction is drawn anew with every weather that is drawn, any whole degree as often as another, and stays until the next one. One that a script sets stays. The speed is the byte of the weather as its share of 255.

## Tried above

- rung 1: the pages of GetWindDirection and SetWindDirection say that the number is in degrees and where it points. The page of GetWeatherTraitNumeric names the speed and no unit.

## Inputs

The original game with xNVSE and JIP LN, a new game, outside, and a plugin of this project's own with a climate of three weathers whose speeds of the wind are 0, 100 and 255. Let thirty days pass with a time scale of 3600. Read GetWindDirection, GetCurrentWeather and trait 4 of that weather every ten minutes of the game. Then call SetWindDirection with 45, let two weathers come and read again. Then save, load and read.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| hour | float | h | The hours of the game since the start |
| weather | id | none | What GetCurrentWeather gave |
| direction | float | degrees | What GetWindDirection gave |
| speed | float | none | What trait 4 of the weather gave |
| set_by_script | bool | none | Whether the script had set the direction |

## Expected

The direction changes only when a weather is drawn. All directions occur. The speeds are 0, 0.39 and 1. The 45 is there after the next two weathers and after the load.

## Proved wrong by

A direction that turns while one weather is on, one direction for each weather every time it comes, a 45 that is gone after the next weather, or a speed above 1.

## Result

Not run yet.
