// SPDX-License-Identifier: GPL-3.0-only

//! What a save keeps of this domain.

use std::collections::BTreeMap;

use nvsim_core::{DomainSection, Start, Stores, Tick};
use nvsim_save::{
    SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys, StableKey,
    Upgrade,
};

use crate::forms::cell::is_cell;
use crate::stores::cells::{CELLS, Visit};
use crate::stores::clock::{CLOCK, HOME, clock_in};
use crate::stores::pause::{PAUSE, is_paused};
use crate::stores::rate::{RATE, Rate, rate_in};
use crate::{Clock, Moment, Scale};

/// The section `time`: the clock, whether the player has stopped it, and the cells that somebody was in.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TimeSection {
    /// The clock. Every game has one; it is missing only in what sleeps.
    clock: Option<Clock>,
    /// The rate at which it counts now. The one of the next load is in the section of the loop.
    rate: Rate,
    paused: bool,
    cells: BTreeMap<StableKey, Visit>,
}

impl DomainSection for TimeSection {
    fn of(stores: &Stores, keys: &SessionKeys<'_>, asleep: Self) -> Result<Self, SaveError> {
        let mut section = asleep;
        section.clock = Some(clock_in(stores));
        section.rate = rate_in(stores);
        section.paused = is_paused(stores.get(PAUSE));
        for (cell, visit) in stores.get(CELLS).iter() {
            section.cells.insert(keys.to_stable(cell)?, *visit);
        }
        Ok(section)
    }

    /// A cell that no plugin has sleeps.
    ///
    /// # Panics
    ///
    /// Panics when these stores were changed in a tick already.
    fn restore(mut self, stores: &mut Stores, keys: &SessionKeys<'_>) -> Self {
        if let Some(clock) = self.clock.take() {
            let mut store = stores.get_mut(CLOCK).at(Tick(0), &Start::ORIGIN);
            store.insert(HOME, clock);
            let mut rates = stores.get_mut(RATE).at(Tick(0), &Start::ORIGIN);
            rates.insert(HOME, self.rate);
            let mut pause = stores.get_mut(PAUSE).at(Tick(0), &Start::ORIGIN);
            pause.insert(HOME, self.paused);
        }
        self.cells.retain(|key, visit| {
            let cell = keys.from_stable(key);
            let Some(cell) = cell.filter(|cell| is_cell(stores.forms(), *cell)) else {
                return true;
            };
            let mut cells = stores.get_mut(CELLS).at(Tick(0), &Start::ORIGIN);
            cells.insert(cell, *visit);
            false
        });
        self
    }
}

/// Version 2 is the rate as `u32` and whether the game is paused. Then follows what version 1 was: whether there is a
/// clock, and then the moment as `u64`, what is less than one unit of it as `u32`, and the time scale as `f32`; and the
/// list of the cells: each with the number of players in it as `u32`, the hours
/// at which the last one left as `u64`, whether it is marked, and the tick of its last reset as `u64`. Whether there are
/// such hours and such a tick is written before each of the two.
impl SaveSection for TimeSection {
    type State = Self;
    const ID: SectionId = SectionId::new("time");
    const VERSION: u32 = 2;
    const UPGRADES: &'static [Upgrade] = &[at_the_first_rate];
    // Without it a game would begin at its first day again, while everything else is as it was.
    const CAN_START_EMPTY: bool = false;

    fn write(
        state: &Self,
        _keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.u32(state.rate.per_second().get());
        out.bool(state.paused);
        out.bool(state.clock.is_some());
        if let Some(clock) = state.clock {
            out.u64(clock.now.units());
            out.u32(clock.rest);
            out.f32(clock.scale.get());
        }
        out.list(&state.cells, |out, (cell, visit)| {
            out.form(cell)?;
            out.u32(visit.inside);
            write_number(visit.left, out);
            out.bool(visit.marked);
            write_number(visit.reset_in.map(|tick| tick.0), out);
            Ok(())
        })
    }

    fn read(input: &mut SectionReader<'_>, _keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let rate = input.u32()?;
        let rate = Rate::new(rate)
            .ok_or_else(|| input.wrong(format!("a second cannot have {rate} ticks")))?;
        let paused = input.bool()?;
        let clock = if input.bool()? {
            Some(read_clock(input, rate)?)
        } else {
            None
        };
        let mut cells = BTreeMap::new();
        input.list(|input| {
            let cell = input.form()?;
            let visit = Visit {
                inside: input.u32()?,
                left: read_number(input)?,
                marked: input.bool()?,
                reset_in: read_number(input)?.map(Tick),
            };
            if visit.inside > 0 && visit.left.is_some() {
                return Err(input.wrong(format!("{cell} was left and has somebody in it")));
            }
            if cells.contains_key(&cell) {
                return Err(input.wrong(format!("{cell} is there twice")));
            }
            cells.insert(cell, visit);
            Ok(())
        })?;
        Ok(Self {
            clock,
            rate,
            paused,
            cells,
        })
    }
}

/// From version 1 to 2. Until then every clock counted at the rate with which a game starts, and there was no pause.
fn at_the_first_rate(
    input: &mut SectionReader<'_>,
    _: SessionKeys<'_>,
    out: &mut SectionWriter,
) -> Result<(), SaveError> {
    out.u32(60);
    out.bool(false);
    let has_clock = input.bool()?;
    out.bool(has_clock);
    if has_clock {
        out.u64(input.u64()?);
        out.u32(input.u32()?);
        out.f32(input.f32()?);
    }
    input.list_into(out, |input, out| {
        out.form(&input.form()?)?;
        out.u32(input.u32()?);
        write_number(read_number(input)?, out);
        out.bool(input.bool()?);
        write_number(read_number(input)?, out);
        Ok(())
    })
}

fn write_number(number: Option<u64>, out: &mut SectionWriter) {
    out.bool(number.is_some());
    if let Some(number) = number {
        out.u64(number);
    }
}

fn read_number(input: &mut SectionReader<'_>) -> Result<Option<u64>, SaveError> {
    Ok(if input.bool()? {
        Some(input.u64()?)
    } else {
        None
    })
}

fn read_clock(input: &mut SectionReader<'_>, rate: Rate) -> Result<Clock, SaveError> {
    let units = input.u64()?;
    let now = Moment::from_units(units);
    let now = now.ok_or_else(|| input.wrong(format!("no game lasts {units} units")))?;
    let rest = input.u32()?;
    if rest >= rate.per_second().get() {
        return Err(input.wrong(format!("{rest} is more than a rest")));
    }
    let scale = Scale::new(input.f32()?).map_err(|error| input.wrong(error.to_string()))?;
    Ok(Clock { now, rest, scale })
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use super::*;
    use crate::commands::{pass, pause, set_scale};
    use crate::testing::Game;
    use nvsim_save::Section;

    #[test]
    fn a_game_that_was_saved_goes_on_with_the_same_hash_after_every_tick() {
        let mut game = Game::new();
        game.send(set_scale::Command { scale: 7.3 });
        game.run(1);
        for waits in 0..3 {
            // The command waits in the save.
            game.send(pass::Command { hours: 11.7 });
            let mut other = Game::new();
            other.load(&game.save());
            assert_eq!(other.hash(), game.hash(), "{waits}");
            for _ in 0..100 {
                game.run(1);
                other.run(1);
                assert_eq!(other.hash(), game.hash());
            }
        }
        assert!(game.clock().now().days_passed() > 1.4);
    }

    /// The rate is chosen for the next load, so a save can have a clock that counted at another one.
    #[test]
    fn a_real_minute_is_as_long_at_every_rate() {
        for rate in [30, 60, 144] {
            let mut game = Game::new();
            // 7.3 of the 60 parts of a second are left over from some ticks.
            game.send(set_scale::Command { scale: 7.3 });
            game.run(7);
            let rate = NonZeroU32::new(rate).unwrap();
            game.sim.set_rate_from_next_load(rate);
            let mut other = Game::new();
            other.load(&game.save());
            let before = other.clock().now().hour();
            other.run(60 * rate.get());
            let minutes = (other.clock().now().hour() - before) * 60.0;
            assert!((minutes - 7.3).abs() < 0.001, "{minutes} at {rate}");
        }
    }

    #[test]
    fn a_section_from_before_the_rate_and_the_pause_is_read() {
        let game = Game::new();
        let clock = [
            &[1, 5, 0, 0, 0, 0, 0, 0, 0, 59, 0, 0, 0][..],
            &30_f32.to_le_bytes(),
        ];
        let cell = [
            &[0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 1][..],
            &[7; 8],
            &[1, 1],
            &[3; 8],
        ];
        let old = [&clock.concat()[..], &[1, 0, 0, 0], &cell.concat()].concat();
        let mut save = game.save();
        save.insert(Section::new(TimeSection::ID, 1, old));
        let section = save.get::<TimeSection>(&game.keys()).unwrap().unwrap();
        assert_eq!((section.rate, section.paused), (Rate::default(), false));
        assert_eq!(section.clock.unwrap().rest, 59);
        let visit = Visit {
            inside: 0,
            left: Some(u64::from_le_bytes([7; 8])),
            marked: true,
            reset_in: Some(Tick(u64::from_le_bytes([3; 8]))),
        };
        assert_eq!(section.cells.into_values().collect::<Vec<_>>(), [visit]);
    }

    #[test]
    fn a_pause_is_in_the_save() {
        let mut game = Game::new();
        for on in [true, false] {
            game.send(pause::Command { on });
            game.run(1);
            let mut other = Game::new();
            other.load(&game.save());
            assert_eq!(is_paused(other.sim.world().stores().get(PAUSE)), on);
            assert_eq!(other.hash(), game.hash());
        }
    }

    #[test]
    fn a_section_that_cannot_be_true_is_refused() {
        let bytes = |units: u64, rest: u32, scale: f32| {
            let [units, rest, scale] = [
                &units.to_le_bytes()[..],
                &rest.to_le_bytes(),
                &scale.to_le_bytes(),
            ];
            [&[60, 0, 0, 0, 0, 1], units, rest, scale, &[0; 4]].concat()
        };
        let game = Game::new();
        let read = |body: Vec<u8>| {
            let mut save = game.save();
            save.insert(Section::new(TimeSection::ID, 2, body));
            save.get::<TimeSection>(&game.keys()).map(Option::unwrap)
        };
        assert!(read(bytes(5, 59, 30.0)).unwrap().clock.is_some());
        assert_eq!(
            read([&[60][..], &[0; 9]].concat()).unwrap(),
            TimeSection::default()
        );
        // Cells that were made in play, which none is; they need no name of a plugin.
        let cells = |inside: u8, times: u8| {
            let cell = [&[0, 0, 0, 0, 9, 0, 0, 0, inside, 0, 0, 0, 1][..], &[0; 10]].concat();
            [
                &[60, 0, 0, 0, 0, 0, times, 0, 0, 0],
                cell.repeat(times.into()).as_slice(),
            ]
            .concat()
        };
        assert!(read(cells(0, 1)).is_ok());
        let cases = [
            (cells(2, 1), "was left and has somebody in it"),
            (cells(0, 2), "is there twice"),
            (
                bytes(u64::MAX, 0, 30.0),
                "no game lasts 18446744073709551615 units",
            ),
            (bytes(5, 60, 30.0), "60 is more than a rest"),
            (vec![0; 10], "a second cannot have 0 ticks"),
            (
                [&[233, 3][..], &[0; 8]].concat(),
                "a second cannot have 1001 ticks",
            ),
            (bytes(5, 0, f32::NAN), "NaN is no time scale"),
            (bytes(5, 0, -1.0), "-1 is no time scale"),
        ];
        for (body, told) in cases {
            let error = read(body).unwrap_err().to_string();
            assert!(error.contains(told), "{error}");
        }
    }
}
