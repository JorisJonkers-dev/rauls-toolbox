# nvsim-time

What time it is in the game: the moment, the date that it falls on, and how fast the clock goes. It also knows when a cell is reset.

Role: `domain`. No file, no clock of the machine, no process. The rules are in [time-and-cell-reset](../../specs/world/time-and-cell-reset.md), and the code names the claim that it follows.

| File or folder | Holds |
| --- | --- |
| `src/moment.rs` | `Moment`: a whole number of parts of a second since the first hour of the game |
| `src/calendar.rs` | `FirstDay`: the day on which a game begins, and the `Date` and the day of the week so many days later. The one table of the months |
| `src/clock.rs` | `Clock`: the first day, the moment and the `Scale`, and how one tick moves it |
| `src/advance.rs` | The system `time.advance`, which does that in every tick |
| `src/stores/clock.rs` | The clock in play, with `begin_on`, `pass`, `set_hour` and `set_scale` |
| `src/stores/rules.rs` | The rules that come from the settings of the game, with `hand_in` |
| `src/stores/cells.rs` | The cells that somebody was in, with `enter_cell`, `leave_cell`, `only_in` and `expire_cell` |
| `src/forms/cell.rs` | What a cell and its encounter zone say about the reset |
| `src/forms/global.rs` | Which globals of the plugins show the time, and the clock with which a game starts |
| `src/globals.rs` | `TimeGlobal`: which global of the game shows what |
| `src/commands/`, `src/events/`, `src/rows/` | One file for each command, event and kind of row |
| `src/section.rs` | The section `time` of a save |

## The clock

- **One value.** The hour, the date and the days passed are worked out from the moment and the first day, so they change at the same midnight. In the game they can be a few frames apart (C3).
- **Whole numbers only.** A tick adds a whole number and keeps what is left over, so no tick is lost and every machine shows the same. A scale counts in steps of 1/65,536: at 7.3 a day is less than a fifth of a second short.
- **A jump is one step.** `pass` lets a night or a week go by in one tick. What depends on the time reads the clock when it is asked, so nothing has to be made up for the hours between.
- **A clock that stands still changes nothing.** With a scale of 0 no reader is told anything.
- **The last moment** is one million days after the first. The clock stops there.

## The reset of a cell

A cell expires so many whole hours after the last player has left it as the setting `iHoursToRespawnCell` says (C7, C8), or when somebody marks it (C12). Whoever starts a game reads the setting and hands it in as `TimeRules`. When nobody knows its number, a cell expires by a mark alone. Nothing happens then. When a player enters it the next time it is reset, in that tick (C13): an event says so, and `Visit::reset_in` names the tick. Every other domain resets what is its own by that. A cell that nobody was in cannot expire (C10), and neither can one whose encounter zone never resets (C11).

- **Whoever knows where the players are calls `only_in` in every tick**, with every cell that has one near it. [`nvsim-game`](../nvsim-game/README.md) does. It compares that with the store, so nobody enters again after a load, and somebody whose cell was missing for a while has left it. The commands `enter` and `leave` say the same of one cell, for a test or a tool.
- **A year costs nothing here.** Only a cell that somebody was in has an entry, and it is looked at when somebody enters it.
- **The zone of a worldspace is not read**, so such a cell is reset although it should not be. Nothing says yet in which worldspace a cell is.

## The globals of the game

A script reads the time from globals such as `GameHour`. The clock is the state, and the globals follow it. This crate knows which globals those are, by their names (`forms::global::shown`), and [`nvsim-game`](../nvsim-game/README.md) keeps the two the same: at the end of every tick it hands what somebody wrote into such a global to `TimeGlobal::set`, and then sets each of them to `TimeGlobal::of`. The hour and the scale can be written. The day, the month, the year and the days passed cannot, because no page says what the game does then, so they show the clock again after the tick.

A new game starts at the hour and with the time scale that these globals have in the plugins, and on the first day that `begin_on` is told. What the globals of the date say in the plugins is not read yet: whether they hold the first day of a game is asked by the request `fallout3-setting-records`.

## The first day

Each game begins on its own day, and this crate knows none of them. The table of the games is in [`nvplay-contract`](../nvplay-contract/README.md), which `nvsim` must not link. So whoever starts a game hands its day over, and from then on it is part of the state: it is in the hash and in every save.

- **A save goes on from the day on which its game began**, also when the table was put right since. So its dates never jump.
- **A machine that joins** gets the day of the host with the copy of the state.
- **A save from before section version 3** has no day. It goes on from the day of the game that loads it. For New Vegas that is the one from which every clock counted until then, so its date stays.
- **A made-up world** to which nobody gave a day begins on 1 January 2000, in which no game is set.
- **The day of the week** is the usual one for the first day, and none is left out after it `[hypothesis]`. The request is `actor-task-schedule`.

## What is a guess

Each stands in one place, so a measurement changes one line.

| Guess | Where | Waits for |
| --- | --- | --- |
| The months are the usual ones, without a leap year (C32) | `MONTHS` in `src/calendar.rs` | An observation, not requested yet |
| The days passed count from the first hour of the first day (C33) | `Moment::days_passed` | The same |
| The hours of a cell run from the moment of leaving and not of entering: the pages say both (C8, C9) | `leave_cell` in `src/stores/cells.rs` | The request `cell-expiry-start` |
| Setting the hour to exactly 24 gives the next midnight, and an hour below 0 is refused (C4 is silent) | `set_hour` in `src/stores/clock.rs` | The same |

The clock counts at the rate of the save. The loop keeps that rate and tells no system, so the store `time.rate` has it too: whoever loads a save for a player calls `stores::rate::take_rate`, and a system that counts in seconds reads `stores::rate::rate`. A game starts with 60 ticks in a second.

`pause` keeps in the state whether the pause menu is open, because a choice in it can need a tick. This crate does nothing with it: whoever joins the domains knows whether the player is alone, and lets the world rest.
