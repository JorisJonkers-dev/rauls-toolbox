---
id: weather-choice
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

# Observation: which weather comes, when, and how fast

## Question

When does the game draw a new weather, from which list, by which rule, and how long does the change take?

## Hypothesis

A draw every so many whole hours, fewer with a higher volatility. The chances are weights, and a weather whose global is 0 does not count. The region with the highest priority gives the list, and else the climate. A change takes 30 real seconds divided by the number that the weather states.

## Tried above

- rung 1: the pages of the functions for climates, regions and weathers in the archive name the values. None says what the game does with them. The pages Climate, Region and Weather are not in the archive.

## Inputs

The original game with xNVSE, JIP LN and JohnnyGuitar NVSE, a new game, and a plugin of this project's own with a small worldspace. Its climate has two weathers with the chances 10 and 30. Every step begins with a fresh load.

1. With the volatility 0 let thirty days pass with a time scale of 3600 and read GetCurrentWeather every hour of the game. The same with 128 and with 255.
2. Give both weathers a global. Set one to 0 in the middle of an hour and read the weather every second for two minutes. The same with 50 and 100 in the two globals for thirty days.
3. Put the player into a cell with two regions of other weathers, with the priorities 10 and 20, with and without the mark for overriding on each of them, and let ten days pass for each of the four cases. The same with equal priorities.
4. Give the weather that comes the numbers 1, 10, 100 and 255 for its change and call SetWeather. Read GetCurrentWeather and GetOutgoingWeather in every frame until the change is over.
5. Call SetWeather with a weather that no list has and let three days pass.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| case | order | none | The step and its part |
| hour | float | h | The hours of the game since the step began |
| weather | id | none | What GetCurrentWeather gave |
| outgoing | id | none | What GetOutgoingWeather gave |
| priority | int | none | What GetRegionWeatherPriority gave for the region |
| change_time | duration | s | How long a change took |
| times | count | none | How often each weather was on |

## Expected

1: the weather changes only at whole hours, at most once in a day with the volatility 0, and three times as often to the one as to the other. 2: a weather goes at once when its global is 0; 50 and 100 change nothing. 3: only the region with the priority 20 gives weathers; with equal priorities the one with the mark. 4: 30, 3, 0.3 and 0.12 seconds. 5: the weather stays.

## Proved wrong by

A change between two whole hours without a global, equal shares of the two weathers, a weather of the region with the lower priority, a change that takes longer with a higher number, or a weather that was set and goes by itself.

## Result

Not run yet.
