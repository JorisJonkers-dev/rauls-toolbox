// SPDX-License-Identifier: GPL-3.0-only

//! What a save keeps of this domain.

use nvsim_core::{DomainSection, Start, Stores, Tick};
use nvsim_save::{SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys};

use crate::clock::ticks_per_second;
use crate::stores::clock::{CLOCK, HOME, clock_in};
use crate::{Clock, Moment, Scale};

/// The section `time`: the clock.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TimeSection {
    /// The clock. Every game has one; it is missing only in what sleeps.
    clock: Option<Clock>,
}

impl DomainSection for TimeSection {
    fn of(stores: &Stores, _keys: &SessionKeys<'_>, asleep: Self) -> Result<Self, SaveError> {
        let mut section = asleep;
        section.clock = Some(clock_in(stores));
        Ok(section)
    }

    /// # Panics
    ///
    /// Panics when these stores were changed in a tick already.
    fn restore(mut self, stores: &mut Stores, _keys: &SessionKeys<'_>) -> Self {
        if let Some(clock) = self.clock.take() {
            let mut store = stores.get_mut(CLOCK).at(Tick(0), &Start::ORIGIN);
            store.insert(HOME, clock);
        }
        self
    }
}

/// Version 1 is whether there is a clock, and then the moment as `u64`, what is less than one unit of it as `u32`, and
/// the time scale as `f32`.
impl SaveSection for TimeSection {
    type State = Self;
    const ID: SectionId = SectionId::new("time");
    const VERSION: u32 = 1;
    // Without it a game would begin at its first day again, while everything else is as it was.
    const CAN_START_EMPTY: bool = false;

    fn write(
        state: &Self,
        _keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.bool(state.clock.is_some());
        if let Some(clock) = state.clock {
            out.u64(clock.now.units());
            out.u32(clock.rest);
            out.f32(clock.scale.get());
        }
        Ok(())
    }

    fn read(input: &mut SectionReader<'_>, _keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let clock = if input.bool()? {
            Some(read_clock(input)?)
        } else {
            None
        };
        Ok(Self { clock })
    }
}

fn read_clock(input: &mut SectionReader<'_>) -> Result<Clock, SaveError> {
    let units = input.u64()?;
    let now = Moment::from_units(units);
    let now = now.ok_or_else(|| input.wrong(format!("no game lasts {units} units")))?;
    let rest = input.u32()?;
    if rest >= ticks_per_second() {
        return Err(input.wrong(format!("{rest} is more than a rest")));
    }
    let scale = Scale::new(input.f32()?).map_err(|error| input.wrong(error.to_string()))?;
    Ok(Clock { now, rest, scale })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{pass, set_scale};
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

    #[test]
    fn a_section_that_cannot_be_true_is_refused() {
        let bytes = |units: u64, rest: u32, scale: f32| {
            let [units, rest, scale] = [
                &units.to_le_bytes()[..],
                &rest.to_le_bytes(),
                &scale.to_le_bytes(),
            ];
            [&[1], units, rest, scale].concat()
        };
        let game = Game::new();
        let read = |body: Vec<u8>| {
            let mut save = game.save();
            save.insert(Section::new(TimeSection::ID, 1, body));
            save.get::<TimeSection>(&game.keys()).map(Option::unwrap)
        };
        assert!(read(bytes(5, 59, 30.0)).unwrap().clock.is_some());
        assert_eq!(read(vec![0]).unwrap(), TimeSection::default());
        let cases = [
            (
                bytes(u64::MAX, 0, 30.0),
                "no game lasts 18446744073709551615 units",
            ),
            (bytes(5, 60, 30.0), "60 is more than a rest"),
            (bytes(5, 0, f32::NAN), "NaN is no time scale"),
            (bytes(5, 0, -1.0), "-1 is no time scale"),
        ];
        for (body, told) in cases {
            let error = read(body).unwrap_err().to_string();
            assert!(error.contains(told), "{error}");
        }
    }
}
