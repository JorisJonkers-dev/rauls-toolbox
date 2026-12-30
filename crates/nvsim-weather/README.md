# nvsim-weather

The weather of the game: weathers, climates and regions, which weather is on where, how it changes, the wind, day and night and the moon.

Role: `domain`. No file, no clock, no process. The rules are in [weather-climate-and-day](../../specs/weather/weather-climate-and-day.md), and the code names the claim that it follows. The decisions are P32, P33 and P39 of [original-places](../../docs/design/original-places.md).

It says which weather is on. What that looks and sounds like is the work of the engine, which reads the forms and the row. The sun, the moon and the stars of a date on Earth are [`nvsim-almanac`](../nvsim-almanac/README.md); this crate does not use it, because in the game a climate says when it is day.

| File or folder | Holds |
| --- | --- |
| `src/forms/` | What plugins say: `Weather`, `Climate`, `Region`, and the parts of a cell and of a worldspace that are about weather. A script can change the first three. |
| `src/draw.rs` | Which weather a climate or a region gives in a stretch of time, as a pure function |
| `src/weathers.rs` | The system `weather.change`: finds the weather of each player and lets one go over into the next. `Around` asks for the seed of the game. |
| `src/day.rs` | Day and night by a climate, and the phase of the moon, as pure functions of the date |
| `src/stores/` | `shown`: what each player has. `held`: what scripts hold in a worldspace. `given`: the climates that scripts gave to worldspaces and cells. `change_time`: how long every change takes, when a script says so. |
| `src/commands/`, `src/events/`, `src/rows/` | One file for each command, event and row |
| `src/section.rs` | The section `weather` of a save |
| `src/functions/`, `src/bridge.rs`, `src/fields.rs` | The bodies of the script functions about the weather, `ScriptWeather`, through which they reach this domain, and the values of the forms by the numbers that scripts use |

## Rules of this domain

- **A draw is a pure function** of the seed of the game, the climate or the region, and the number of the stretch of time. A stretch lasts from 1 to 24 whole hours, by the volatility of the climate.
- **Nothing is kept of a world in which nobody is**, and nothing is caught up with. Whoever comes there finds the weather that everybody else would have had, and it is on at once.
- **The first of these that has a weather gives it**: a script, the regions of the cell by their priority, the climate of the cell, the climate of the worldspace. A region none of whose weathers can come now is passed over. When nothing gives one, there is none.
- **A change is completed before the next one begins.** It takes the time that the weather that comes states, in real seconds of the simulation, and whoever walks from one region into another sees it. Whoever comes to a player with the same weather sees the change that goes on there.
- **A global of 0 takes a weather away at once**, and so does a script that changes a list. The plugins of the game tell the weathers of the day from those of the night in this way.
- **In a room the weather of the last place outside goes on.** A script hears of it there, and `Shown::is_outside` says that nobody is under it. A room with the mark that it behaves like the outside has the weather of its own climate. A game that begins in a room has the weather of that room's climate, or none.

## Several players

| What | For whom |
| --- | --- |
| The weather that a climate or a region gives | Each player has that of the place where they are. Two in the same region have the same one. |
| A weather, a climate or a wind that a script sets | Everybody in the worldspace in which the script asks, also in its other regions, until a script lets it go |
| What a script changes of a weather, a climate or a region, and the time of a change | Everybody |
| The night and the moon | Each player by the climate of their place |

A script asks where its reference is, when a player is in that space too, and else where the player is for whom it runs. `shown_for` in `src/bridge.rs` has the order, and conditions follow it too.

**Whoever goes into another worldspace leaves behind what a script set**, also when they play alone. In the original a forced climate stays with the player (C24).

**While nobody plays** there is no weather. A script that asks then gets no form and 0, and one that sets a weather sets nothing.

## Script functions

52 functions have their rows in `vanilla_weather.toml`, `jip_weather.toml`, `johnnyguitar_weather.toml`, `showoff_weather.toml` and `climate_control.toml` of [`nvdata-script`](../nvdata-script/catalogue/) and their bodies here. A body asks the capability `weather` of `nvsim-script`, and `ScriptWeather` answers with the functions of `src/stores/`, which commands call as well.

- **What is not there stops the script at the call**, with the reason: a form of another kind, or a number that the page of the function does not have. Nothing is changed. That the original does so is a guess.
- **`SetWeather` shows in the next run of the system**, so in the same tick a script still reads the weather of before. Whether the original does so is not known.
- **`RefreshCurrentClimate` lets go** of a weather (C22) and a wind that a script set. `ForceClimate` without a climate lets go of a climate (C24).
- **`SetCurrentClimate` does what `ForceClimate` does.** Its page lists as a fault that the climate of before is back after some seven seconds, and this engine does not have that fault (C9 of [jip-challenge-class-climate](../../specs/script/jip-challenge-class-climate.md)).

## Saving

A save has the weather of each player with the change that goes on, what scripts hold and gave, and the time of a change. A game that is saved in the middle of a change goes on with the same hash after every tick. What scripts changed of a weather, a climate or a region is in the section `overrides`, like every other changed form.

- **What a script holds sleeps** as a whole when the worldspace, the weather or the climate has no plugin now, and it is back with the plugin. A script cannot let go of what sleeps.
- **When the weather that was on has no plugin now**, the next tick finds what is on, without a change.
- **A save from before this domain** goes on with the weather that a new game has at that hour.

## What a tick costs

A tick of four players in three places takes 4 µs on a Ryzen 7 5800X3D, with an hour of the game passing in every tenth tick. That is the whole tick, with the command that lets the hour pass. An ignored test of `src/weathers/tests.rs` measures it: `cargo nextest run -p nvsim-weather what_a_tick_costs --run-ignored all --no-capture`.

## What is a guess

Each stands in one place, so a measurement changes one line.

| Guess | Where | Waits for |
| --- | --- | --- |
| Chances are weights, and the volatility stands for 24 hours to 1 hour (C15, C16) | `src/draw.rs`, `Climate::hours_of_a_weather` | The request `weather-choice` |
| Of two regions with one priority the mark counts, and then the lower id (C12) | `wanted` in `src/weathers.rs` | The same |
| A change takes 30 seconds divided by the byte of the weather that comes (C19), and 30 when none comes | `Weather::ticks_to_come` | The request `weather-choice` |
| A weather, a climate or a wind of a script stays until it is let go (C23, C25, C29) | `src/stores/held.rs` | The same |
| With several players it is for the whole worldspace (C26) | `src/bridge.rs` | A choice: the original has one player |
| What counts at noon and at midnight where a weather has four times of the day (C2) | `src/forms/weather.rs` | The request `light-of-a-weather` |
| A time of a climate counts ten minutes (C8), and the bits of the moons (C9) | `src/forms/climate.rs` | The request `climate-timing-unit` |
| The edges of the night (C31), and when a phase of the moon begins (C33) | `src/day.rs` | The request `moon-phase-rule` |
| A direction of the wind is drawn with the weather (C29), and the unit of its speed (C5) | `src/draw.rs`, `src/fields.rs` | The request `wind-direction-rule` |

## What is missing

- `GetWindSpeed` and `GetCurrentWeatherPercent`: no saved page says in which unit they are, so no condition and no script function answers them.
- The hooks `weather.pick` and `weather.change-seconds` of the plan, by which a code mod draws another weather.
- The sounds of a weather and of a region are in the forms, and nothing plays them yet.
- `GetRegionWeathers` gives a list, and `GetCurrentSkyColor` writes into variables of the script. A body can do neither yet.
