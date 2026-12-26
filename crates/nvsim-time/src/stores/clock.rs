// SPDX-License-Identifier: GPL-3.0-only

//! The clock in play, and everything that changes it but the tick itself.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Refusal, Start, Store, StoreKey, Stores, Tick};

use crate::events::{jumped, scaled};
use crate::forms::global::first_clock;
use crate::{Clock, FirstDay, Moment, Scale, TimeEvent};

/// The clock. It belongs to no form, so the store has one value, under [`HOME`].
pub const CLOCK: StoreKey<Clock> = StoreKey::new("time.clock");

/// The id under which the one value stands. No form has it.
pub const HOME: FormId = FormId::MAX;

/// Adds the store of this file. The build calls it.
///
/// A game starts on its first day, at the hour that the globals of its plugins name. Which day that is says
/// [`begin_on`].
pub fn register(start: &mut Start<'_>) {
    let clock = first_clock(start.forms());
    start.store(CLOCK, [(HOME, clock)]);
}

/// Says on which day the game begins. Whoever starts one calls it before the first tick, and again before the section of
/// a save is read into new stores: a save has a day of its own, and only one from an older program has none.
///
/// # Panics
///
/// Panics like [`clock`], and when these stores were changed in a tick already.
pub fn begin_on(stores: &mut Stores, first_day: FirstDay) {
    let clock = clock_in(stores);
    let mut store = stores.get_mut(CLOCK).at(Tick(0), &Start::ORIGIN);
    store.insert(HOME, Clock { first_day, ..clock });
}

/// The clock, as a system or a function in a tick sees it.
///
/// # Panics
///
/// Panics when [`register`] did not fill these stores, which is a fault in the code, and like [`Change::read`].
#[must_use]
pub fn clock<E>(change: &Change<'_, E>) -> Clock {
    of(change.read(CLOCK))
}

/// The same from outside a tick.
///
/// # Panics
///
/// Panics like [`clock`].
#[must_use]
pub fn clock_in(stores: &Stores) -> Clock {
    of(stores.get(CLOCK))
}

fn of(store: &Store<Clock>) -> Clock {
    *store.get(HOME).expect("a game starts with a clock")
}

/// Lets hours of the game pass at once, as waiting, sleeping and a journey do. It works also when the clock stands
/// still: `[documented]` for a game that an extension has frozen, claim C5 of `specs/world/time-and-cell-reset.md`.
///
/// Nothing else happens in those hours. Whatever needs the time reads the clock.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when the number is negative or no number, or leads past the last day.
/// Nothing is changed then.
pub fn pass<E: From<TimeEvent>>(change: &mut Change<'_, E>, hours: f32) -> Result<(), Refusal> {
    let now = clock(change).now;
    let to = now.after_hours(hours);
    let to = to.ok_or_else(|| impossible(format!("{hours} hours cannot pass now")))?;
    jump(change, to);
    Ok(())
}

/// Sets the hour of the present day. An hour above 24 moves the date with it, so 104 is 8 o'clock four days later:
/// `[documented]`, claim C4 of `specs/world/time-and-cell-reset.md`. Exactly 24 is the next midnight, and a number below
/// 0 is refused; the page says nothing of the two, so both are a `[hypothesis]`.
///
/// An hour before the present one sets the clock back.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason like [`pass`]. Nothing is changed then.
pub fn set_hour<E: From<TimeEvent>>(change: &mut Change<'_, E>, hour: f32) -> Result<(), Refusal> {
    let to = clock(change).now.midnight().after_hours(hour);
    let to = to.ok_or_else(|| impossible(format!("{hour} is not an hour that can be set")))?;
    jump(change, to);
    Ok(())
}

fn jump<E: From<TimeEvent>>(change: &mut Change<'_, E>, to: Moment) {
    let before = clock(change);
    if before.now != to {
        change
            .write(CLOCK)
            .insert(HOME, Clock { now: to, ..before });
        let from = before.now;
        change.emit(TimeEvent::from(jumped::Event { from, to }).into());
    }
}

/// Sets the time scale. What it was before does not matter, and the present moment stays.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when the number is no [`Scale`]. Nothing is changed then.
pub fn set_scale<E: From<TimeEvent>>(
    change: &mut Change<'_, E>,
    number: f32,
) -> Result<(), Refusal> {
    let scale = Scale::new(number).map_err(|error| impossible(error.to_string()))?;
    let before = clock(change);
    if before.scale != scale {
        change.write(CLOCK).insert(HOME, Clock { scale, ..before });
        change.emit(TimeEvent::from(scaled::Event { scale }).into());
    }
    Ok(())
}

pub(super) fn impossible(reason: String) -> Refusal {
    Refusal::Impossible { reason }
}

#[cfg(test)]
mod tests {
    use crate::commands::{pass, set_hour, set_scale};
    use crate::events::{jumped, scaled};
    use crate::rows::clock::ClockRow;
    use crate::testing::Game;
    use crate::{Date, FirstDay, TimeEvent, TimeGlobal};
    use nvsim_core::EventSeq;

    /// What was said since the game started.
    fn said(game: &Game) -> Vec<TimeEvent> {
        let events = game.sim.world().events().since(EventSeq(0)).unwrap();
        events.map(|record| record.event.clone()).collect()
    }

    #[test]
    fn hours_pass_at_once_and_one_event_says_so() {
        let mut game = Game::new();
        assert_eq!(game.refusal(set_scale::Command { scale: 0.0 }), None);
        // The clock stands still, and somebody sleeps.
        assert_eq!(game.refusal(pass::Command { hours: 30.5 }), None);
        let now = game.clock().now();
        assert_eq!((now.hour(), game.clock().date().day), (6.5, 2));
        assert_eq!(game.refusal(pass::Command { hours: 0.0 }), None);
        let events = said(&game);
        assert_eq!(events.len(), 2, "{events:?}");
        let scale = game.clock().scale();
        assert_eq!(events[0], scaled::Event { scale }.into());
        let from = crate::Moment::default();
        assert_eq!(events[1], jumped::Event { from, to: now }.into());
    }

    #[test]
    fn the_hour_moves_the_date_with_it_and_can_go_back() {
        let mut game = Game::new();
        game.send(set_scale::Command { scale: 0.0 });
        for (hour, day, shows) in [
            (104.0, 5, 8.0),
            (2.25, 5, 2.25),
            (24.0, 6, 0.0),
            (0.0, 6, 0.0),
        ] {
            assert_eq!(game.refusal(set_hour::Command { hour }), None);
            let clock = game.clock();
            assert_eq!((clock.date().day, clock.now().hour()), (day, shows));
        }
    }

    #[test]
    fn a_number_that_is_no_time_is_refused_and_the_clock_only_ticks() {
        let mut game = Game::new();
        let hours = -1.0;
        let cases = [
            (
                game.refusal(pass::Command { hours }),
                "-1 hours cannot pass now",
            ),
            (
                game.refusal(pass::Command { hours: f32::MAX }),
                "hours cannot pass now",
            ),
            (
                game.refusal(set_hour::Command { hour: -0.5 }),
                "-0.5 is not an hour that can be set",
            ),
            (
                game.refusal(set_scale::Command { scale: f32::NAN }),
                "NaN is no time scale",
            ),
        ];
        for (refusal, told) in cases {
            let refusal = refusal.unwrap();
            assert!(refusal.contains(told), "{refusal}");
        }
        let mut other = Game::new();
        other.run(4);
        assert_eq!(game.clock(), other.clock());
        assert_eq!(said(&game), []);
    }

    #[test]
    fn a_reader_gets_the_time_and_nothing_while_the_clock_stands() {
        let mut game = Game::beginning(FirstDay::new(2150, 10, 13).unwrap());
        let (mut reader, first) = game.sim.world().subscribe::<ClockRow>();
        let row = ClockRow {
            date: Date {
                year: 2150,
                month: 9,
                day: 13,
            },
            hour: 0.0,
            scale: 30.0,
        };
        assert_eq!(first.added[0].1, row);
        game.run(2);
        let next = game.sim.world().project(&mut reader);
        assert_eq!(next.changed[0].1.hour, 1.0 / 3600.0);
        game.refusal(set_scale::Command { scale: 0.0 });
        game.sim.world().project(&mut reader);
        game.run(3);
        assert_eq!(game.sim.world().project(&mut reader).changed, []);
    }

    #[test]
    fn the_globals_show_the_clock_and_two_of_them_can_be_written() {
        let mut game = Game::beginning(FirstDay::new(2150, 10, 13).unwrap());
        game.send(pass::Command { hours: 24.0 * 80.5 });
        game.send(set_scale::Command { scale: 0.0 });
        game.run(1);
        let shown = TimeGlobal::ALL.map(|global| (global.name(), global.of(&game.clock())));
        assert_eq!(
            shown,
            [
                ("GameHour", 12.0),
                ("GameDay", 1.0),
                ("GameMonth", 0.0),
                ("GameYear", 2151.0),
                ("GameDaysPassed", 80.5),
                ("TimeScale", 0.0)
            ]
        );
        game.write(TimeGlobal::Hour, 13.0).unwrap();
        game.write(TimeGlobal::Scale, 5.0).unwrap();
        let refusal = game.write(TimeGlobal::Year, 3.0).unwrap_err().to_string();
        assert_eq!(refusal, "GameYear follows the clock and cannot be set");
    }
}
