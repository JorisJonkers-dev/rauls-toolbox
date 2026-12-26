---
id: moon-phase-rule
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

# Observation: when the phase of the moon changes, and when it is night

## Question

On which day and at which hour does the phase of the moon change, with which phase does a game start, and between which times of a climate is it night?

## Hypothesis

The phase is the number of whole days since the start of the game divided by the days that a phase lasts, counted around in eight from the full moon. It changes at midnight. It is night from the end of the sunset to the beginning of the sunrise.

## Tried above

- rung 1: the page of GetMoonPhase gives the numbers of the eight phases, that of GetClimateTraitNumeric the number of days, and that of IsNight says that the four times of the climate decide. None gives the rule.

## Inputs

The original game with xNVSE, JIP LN, JohnnyGuitar NVSE and ShowOff NVSE, a new game, outside, and a plugin of this project's own with a climate whose sun rises from 6:00 to 8:00 and sets from 18:00 to 20:00 and whose phase lasts 3 days.

1. Read traits 0 to 6 of the climate, and compare 5 and 6 with the byte that the plugin holds. Repeat with four climates: no moon, each of the two alone, and both.
2. Let thirty days pass with a time scale of 600 and read GetMoonPhase, GameDaysPassed and GameHour every ten minutes of the game.
3. In the same run read IsNight.
4. Set the days of a phase to 0 and read GetMoonPhase for three days.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| days_passed | float | days | GameDaysPassed |
| hour | float | h | GameHour |
| phase | int | none | What GetMoonPhase gave |
| is_night | bool | none | What IsNight gave |
| moons | int | none | Trait 5 |
| phase_days | int | days | Trait 6 |
| moon_byte | int | none | The byte of the record |

## Expected

1: trait 5 is the byte divided by 64 without the fraction, and trait 6 what is left. 2: phase 0 on the days 0 to 2, 1 on the days 3 to 5, and so on, and 0 again on day 24. 3: night from 20:00 to 6:00. 4: phase 0.

## Proved wrong by

Another first phase, a change at another hour than midnight, a night that begins or ends at another of the four times, or traits that are not those bits.

## Result

Not run yet.
