// SPDX-License-Identifier: GPL-3.0-only

//! Day and night by a climate, and the phase of the moon.
//!
//! Both follow from the clock and the climate alone. This is what a script hears, whatever the sky shows (P33 of
//! `docs/design/original-places.md`).

use nvsim_time::Moment;

use crate::forms::climate::Climate;

/// A part of the day by the four times of a climate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartOfDay {
    /// The sun rises.
    Morning,
    /// The sun has risen.
    Day,
    /// The sun sets.
    Evening,
    /// The sun has set.
    Night,
}

/// How many phases the moon has: claim C32 of `specs/weather/weather-climate-and-day.md`.
const PHASES: u64 = 8;

impl Climate {
    /// The part of the day at this moment. A climate whose times are not in their order has a night where nothing else is.
    #[must_use]
    pub fn part_of_day(&self, now: Moment) -> PartOfDay {
        #[allow(clippy::cast_precision_loss, reason = "a day has few minutes")]
        let [rises, has_risen, sets, has_set] = self.sun_times.map(|minutes| minutes as f32);
        let minute = now.hour() * 60.0;
        if (rises..has_risen).contains(&minute) {
            PartOfDay::Morning
        } else if (has_risen..sets).contains(&minute) {
            PartOfDay::Day
        } else if (sets..has_set).contains(&minute) {
            PartOfDay::Evening
        } else {
            PartOfDay::Night
        }
    }

    /// Whether a script hears that it is night: between the setting of the sun and its rising. `[hypothesis]`: claim C31
    /// there.
    #[must_use]
    pub fn is_night(&self, now: Moment) -> bool {
        self.part_of_day(now) == PartOfDay::Night
    }

    /// The phase of the moon from 0 to 7, where 0 is full and 4 is new. The numbers are `[documented]` and when they
    /// change is a `[hypothesis]`: claims C32 and C33 there.
    #[must_use]
    pub fn moon_phase(&self, now: Moment) -> u8 {
        let days = now.whole_days();
        let phases = days.checked_div(self.days_of_a_phase.into());
        let phase = phases.unwrap_or_default() % PHASES;
        u8::try_from(phase).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(day: u16, hour: f32) -> Moment {
        let hours = f32::from(day) * 24.0 + hour;
        Moment::default().after_hours(hours).unwrap()
    }

    #[test]
    fn the_four_times_of_a_climate_part_the_day() {
        let climate = Climate {
            sun_times: [360, 480, 1080, 1200],
            ..Climate::default()
        };
        let part = |hour| climate.part_of_day(at(3, hour));
        for (from, to, is) in [
            (0.0, 5.75, PartOfDay::Night),
            (6.0, 7.75, PartOfDay::Morning),
            (8.0, 17.75, PartOfDay::Day),
            (18.0, 19.75, PartOfDay::Evening),
            (20.0, 23.75, PartOfDay::Night),
        ] {
            assert_eq!([part(from), part(to)], [is; 2], "{from} to {to}");
        }
        assert!(climate.is_night(at(0, 20.0)) && !climate.is_night(at(0, 19.5)));
        // Times that say nothing give a night and no error.
        let none = Climate::default();
        assert!(none.is_night(at(0, 12.0)));
    }

    #[test]
    fn a_phase_lasts_the_days_of_the_climate_and_changes_at_midnight() {
        let climate = Climate {
            days_of_a_phase: 3,
            ..Climate::default()
        };
        let phase = |day, hour| climate.moon_phase(at(day, hour));
        assert_eq!([phase(0, 0.0), phase(2, 23.75), phase(3, 0.0)], [0, 0, 1]);
        assert_eq!([phase(12, 9.0), phase(23, 9.0), phase(24, 9.0)], [4, 7, 0]);
        // Without a length the moon stays full.
        let always = Climate::default();
        assert_eq!(always.moon_phase(at(100, 0.0)), 0);
    }
}
