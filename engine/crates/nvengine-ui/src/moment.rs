// SPDX-License-Identifier: GPL-3.0-only

//! A day and a clock of the game, and the moon of that night, as the simulation says them.

use crate::model::Branch;
use crate::parts;
use crate::texts::{Texts, filled};

/// A minute of the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct When {
    /// The year, such as 2281.
    pub year: u32,
    /// The month, from 1 to 12.
    pub month: u8,
    /// The day of the month, from 1.
    pub day: u8,
    /// The day of the week, from 0 for Sunday. Nothing when nobody says it.
    pub weekday: Option<u8>,
    /// The hour, up to 23.
    pub hour: u8,
    /// The minute, up to 59.
    pub minute: u8,
}

impl When {
    /// The day, in the order of the language.
    #[must_use]
    pub fn date(&self, texts: &Texts) -> String {
        let month = usize::from(self.month.clamp(1, 12)) - 1;
        let words = [
            ("day", self.day.to_string()),
            ("month", texts.months[month].to_owned()),
            ("year", self.year.to_string()),
        ];
        filled(
            texts.date,
            &words.each_ref().map(|(name, word)| (*name, word.as_str())),
        )
    }

    /// The day with its day of the week, when somebody says that.
    #[must_use]
    pub fn day_and_date(&self, texts: &Texts) -> String {
        let date = self.date(texts);
        let weekday = self
            .weekday
            .and_then(|day| texts.weekdays.get(usize::from(day)));
        weekday.map_or_else(
            || date.clone(),
            |weekday| {
                filled(
                    texts.day_and_date,
                    &[("weekday", *weekday), ("date", date.as_str())],
                )
            },
        )
    }

    /// The clock.
    #[must_use]
    pub fn clock(&self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    /// The day and the clock where there is little room: month, day, year, as claim C31 of `specs/menus/wrist-computer.md` has it.
    #[must_use]
    pub fn short(&self, texts: &Texts) -> String {
        let words = [
            ("month", self.month.to_string()),
            ("day", self.day.to_string()),
            ("year", self.year.to_string()),
            ("clock", self.clock()),
        ];
        filled(
            texts.wrist.when,
            &words.each_ref().map(|(name, word)| (*name, word.as_str())),
        )
    }

    /// The day and the clock.
    #[must_use]
    pub fn date_and_clock(&self, texts: &Texts) -> String {
        format!("{}, {}", self.date(texts), self.clock())
    }
}

/// How the moon looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moon {
    /// How much of its disc is lit, in percent.
    pub lit: u8,
    /// Whether it grows. Then its right side is lit, as one sees it from the north.
    pub grows: bool,
}

impl Moon {
    /// It as a part of a menu.
    pub(crate) fn part(self, id: &str, texts: &Texts) -> Branch {
        let lit = self.lit.to_string();
        parts::moon(id, self, &filled(texts.moon, &[("number", &lit)]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::texts::ENGLISH;

    #[test]
    fn a_day_and_a_clock_are_said_as_people_say_them() {
        let when = When {
            year: 2281,
            month: 10,
            day: 19,
            weekday: Some(3),
            hour: 9,
            minute: 5,
        };
        assert_eq!(when.date(&ENGLISH), "19 October 2281");
        assert_eq!(when.day_and_date(&ENGLISH), "Wednesday 19 October 2281");
        assert_eq!(when.date_and_clock(&ENGLISH), "19 October 2281, 09:05");
        // Nobody says the day of the week, and a month that is none is the nearest one.
        let other = When {
            weekday: None,
            month: 0,
            ..when
        };
        assert_eq!(other.day_and_date(&ENGLISH), "19 January 2281");
        let none = When {
            weekday: Some(9),
            ..when
        };
        assert_eq!(none.day_and_date(&ENGLISH), "19 October 2281");
    }
}
