// SPDX-License-Identifier: GPL-3.0-only

//! [`Schedule`]: at which hours a task holds.

use nvsim_time::{Date, Moment};

const HOURS: i64 = 24;
const DAYS_IN_A_WEEK: i64 = 7;
const DAYS_IN_A_YEAR: i64 = 365;

/// When a task may begin and how long it lasts: the five numbers of the record, claims C8 and C9 of
/// `specs/actors/tasks-of-a-person.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Schedule {
    /// The month, from 0 as the clock of the game counts them.
    pub month: i8,
    /// The day of the week: 0 to 6 for Sunday to Saturday, 7 for the weekdays, 8 for the weekend, 9 for Monday, Wednesday
    /// and Friday, and 10 for Tuesday and Thursday.
    pub weekday: i8,
    /// The day of the month, from 1.
    pub date: i8,
    /// The hour of the day at which it begins, from 0 to 23.
    pub hour: i8,
    /// How many hours it lasts.
    pub hours: u32,
}

impl Schedule {
    /// On every day, at every hour.
    pub const ALWAYS: Self = Self {
        month: -1,
        weekday: -1,
        date: 0,
        hour: -1,
        hours: 0,
    };

    /// Whether a person does the task at this moment, as far as the clock counts.
    ///
    /// It holds from the full hour at which the task begins until its hours are over, also past midnight into a day on which
    /// it may not begin. A task for any hour begins at every hour of its days, so it holds the whole day; with 0 hours it
    /// ends with the day. One that begins at a given hour and lasts 0 hours never holds. All of that is a `[hypothesis]`:
    /// claim C9, with the request `actor-task-schedule`. That a task for any time with 0 hours always holds is
    /// `[documented]` (claim C8).
    #[must_use]
    pub fn holds(self, now: Moment) -> bool {
        let hour_now = i64::try_from(now.whole_hours()).unwrap_or(i64::MAX);
        let today = hour_now / HOURS;
        let given = given(self.hour, 0..=23);
        if given.is_none() && self.begins_on(today) {
            return true;
        }
        // The last hour at which it can begin on a day.
        let begins = given.unwrap_or(HOURS - 1);
        let hours = i64::from(self.hours);
        // After a year the days repeat, so no earlier one is worth a look.
        let days = (hours / HOURS + 1).min(DAYS_IN_A_YEAR);
        (today - days..=today).any(|day| {
            let begins = day * HOURS + begins;
            begins <= hour_now && hour_now - begins < hours && self.begins_on(day)
        })
    }

    /// Whether it can begin on a day, counted from the first day of the game.
    fn begins_on(self, day: i64) -> bool {
        let Date {
            month, day: date, ..
        } = date(day);
        let is = |number: Option<i64>, now: u8| number.is_none_or(|it| it == i64::from(now));
        is(given(self.month, 0..=11), month)
            && is(given(self.date, 1..=31), date)
            && given(self.weekday, 0..=10).is_none_or(|days| is_among(days, weekday(day)))
    }
}

/// The number of a schedule when it is one, and nothing when it stands for any. The page does not say which numbers stand
/// for any month, any date and any time. Here every number does that is none of the calendar: -1 for all of them, and 0
/// too for a date. That is a `[hypothesis]`: claim C8, with the request `actor-task-schedule`.
fn given(number: i8, of_the_calendar: std::ops::RangeInclusive<i8>) -> Option<i64> {
    of_the_calendar.contains(&number).then_some(number.into())
}

/// Whether a day of the week from 0 for Sunday is among the days for which this number stands: `[documented]`, claim C8.
const fn is_among(days: i64, weekday: i64) -> bool {
    match days {
        7 => matches!(weekday, 1..=5),
        8 => matches!(weekday, 0 | 6),
        9 => matches!(weekday, 1 | 3 | 5),
        10 => matches!(weekday, 2 | 4),
        one => weekday == one,
    }
}

/// The day of the week, from 0 for Sunday. The game begins on 13 October 2281, which is a Thursday in the usual calendar.
/// That the clock of the game counts from there, and never leaves a day out, is a `[hypothesis]`: no page says on which
/// day of the week a game begins. The request is `actor-task-schedule`.
const fn weekday(day: i64) -> i64 {
    const FIRST: i64 = 4;
    (FIRST + day).rem_euclid(DAYS_IN_A_WEEK)
}

/// The date of a day, which can be before the first day of the game. Every year has the same days (claim C32 of
/// `specs/world/time-and-cell-reset.md`), so the month and the day are those of the first year. The year is not right.
fn date(day: i64) -> Date {
    let hours = u16::try_from(day.rem_euclid(DAYS_IN_A_YEAR) * HOURS).unwrap_or_default();
    let moment = Moment::default().after_hours(hours.into());
    moment.unwrap_or_default().date()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A moment by the day and the hour, from the beginning of 13 October.
    fn at(day: u16, hour: u16) -> Moment {
        let hours = f32::from(day * 24 + hour) + 0.5;
        Moment::default().after_hours(hours).unwrap()
    }

    fn from(hour: i8, hours: u32) -> Schedule {
        Schedule {
            hour,
            hours,
            ..Schedule::ALWAYS
        }
    }

    /// The hours of the first so many days at which it holds.
    fn hours(schedule: Schedule, days: u16) -> Vec<(u16, u16)> {
        let every = (0..days).flat_map(|day| (0..24).map(move |hour| (day, hour)));
        every
            .filter(|&(day, hour)| schedule.holds(at(day, hour)))
            .collect()
    }

    #[test]
    fn a_task_holds_from_its_hour_until_its_hours_are_over() {
        assert_eq!(hours(from(8, 3), 1), [(0, 8), (0, 9), (0, 10)]);
        assert_eq!(hours(Schedule::ALWAYS, 2).len(), 48);
        assert_eq!(hours(from(8, 0), 2), []);
        assert_eq!(hours(from(0, 24), 2).len(), 48);
    }

    #[test]
    fn a_night_goes_on_after_midnight_also_the_one_before_the_game_begins() {
        assert_eq!(hours(from(22, 4), 1), [(0, 0), (0, 1), (0, 22), (0, 23)]);
        // On Fridays only: the second day of the game, and into Saturday.
        let friday = Schedule {
            weekday: 5,
            ..from(22, 4)
        };
        assert_eq!(
            hours(friday, 9),
            [(1, 22), (1, 23), (2, 0), (2, 1), (8, 22), (8, 23)]
        );
        // A task that lasts for days.
        let long = Schedule {
            weekday: 5,
            ..from(22, 50)
        };
        assert_eq!(hours(long, 7).len(), 50);
        assert_eq!(hours(long, 7).last(), Some(&(3, 23)));
    }

    #[test]
    fn a_task_for_any_hour_holds_all_of_its_days_and_the_hours_after_them() {
        let thursday = |hours| Schedule {
            weekday: 4,
            hours,
            ..Schedule::ALWAYS
        };
        let whole: Vec<_> = (0..24).map(|hour| (0, hour)).collect();
        assert_eq!(hours(thursday(0), 7), whole);
        assert_eq!(hours(thursday(3), 7)[24..], [(1, 0), (1, 1)]);
    }

    #[test]
    fn the_names_for_several_days_of_the_week_are_those_days() {
        // The game begins on a Thursday, so the fourth day is a Sunday.
        let days = |weekday| {
            let schedule = Schedule {
                weekday,
                ..Schedule::ALWAYS
            };
            let hours = hours(schedule, 10);
            let mut days: Vec<_> = hours.into_iter().map(|(day, _)| day).collect();
            days.dedup();
            days.into_iter()
                .filter_map(|day| day.checked_sub(3))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            (0..=6).map(days).collect::<Vec<_>>().concat(),
            [0, 1, 2, 3, 4, 5, 6]
        );
        assert_eq!(days(7), [1, 2, 3, 4, 5]);
        assert_eq!(days(8), [0, 6]);
        assert_eq!(days(9), [1, 3, 5]);
        assert_eq!(days(10), [2, 4]);
        assert_eq!((days(-1).len(), days(11).len()), (7, 7));
    }

    #[test]
    fn a_month_and_a_date_are_those_of_the_clock() {
        let on = |month, date| Schedule {
            month,
            date,
            ..Schedule::ALWAYS
        };
        // The nineteenth day of the game is 1 November.
        let days = |schedule: Schedule| (0..60).filter(|day| schedule.holds(at(*day, 9))).count();
        assert!(on(10, 1).holds(at(19, 9)) && !on(9, 1).holds(at(19, 9)));
        assert_eq!(
            [days(on(10, 1)), days(on(10, 0)), days(on(-1, 1))],
            [1, 30, 2]
        );
        assert_eq!(days(on(12, 32)), 60, "no month and no date mean any");
        // A task of 12 October that lasts two days holds on the first day of the game.
        let before = Schedule {
            hour: 12,
            hours: 24,
            ..on(9, 12)
        };
        assert_eq!(hours(before, 2).len(), 12);
    }

    #[test]
    fn a_task_without_an_end_is_counted_in_no_time() {
        let schedule = Schedule {
            month: 1,
            ..from(3, u32::MAX)
        };
        assert!(schedule.holds(at(3, 0)));
        assert!(schedule.holds(Moment::LAST));
    }
}
