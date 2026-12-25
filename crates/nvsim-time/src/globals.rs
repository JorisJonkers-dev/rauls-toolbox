// SPDX-License-Identifier: GPL-3.0-only

//! The globals of the game that show the time.

use nvsim_core::{Change, Refusal};

use crate::stores::clock::{set_hour, set_scale};
use crate::{Clock, TimeEvent};

/// A global of the game that shows a part of the clock. `[documented]`, claims C1 and C2 of
/// `specs/world/time-and-cell-reset.md`.
///
/// The clock is the state and the globals follow it. Whoever joins the domains finds them with
/// [`shown`](crate::forms::global::shown), sets them in every tick to [`TimeGlobal::of`], and hands what a script wrote
/// into one to [`TimeGlobal::set`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeGlobal {
    /// The hour of the day, with its fraction.
    Hour,
    /// The day of the month, from 1.
    Day,
    /// The month, from 0.
    Month,
    /// The year.
    Year,
    /// How many days the game has lasted, with the fraction.
    DaysPassed,
    /// The time scale.
    Scale,
}

impl TimeGlobal {
    /// All of them.
    pub const ALL: [Self; 6] = [
        Self::Hour,
        Self::Day,
        Self::Month,
        Self::Year,
        Self::DaysPassed,
        Self::Scale,
    ];

    /// The name of the global in the plugins.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Hour => "GameHour",
            Self::Day => "GameDay",
            Self::Month => "GameMonth",
            Self::Year => "GameYear",
            Self::DaysPassed => "GameDaysPassed",
            Self::Scale => "TimeScale",
        }
    }

    /// The one with this name. A name of a plugin can be written with capitals or without: a choice of this engine.
    pub(crate) fn called(name: &str) -> Option<Self> {
        let mut all = Self::ALL.into_iter();
        all.find(|global| global.name().eq_ignore_ascii_case(name))
    }

    /// What it shows of this clock.
    #[must_use]
    pub fn of(self, clock: &Clock) -> f32 {
        let (now, date) = (clock.now(), clock.now().date());
        match self {
            Self::Hour => now.hour(),
            Self::Day => date.day.into(),
            Self::Month => date.month.into(),
            // A year has four digits, which an `f32` holds.
            #[allow(clippy::cast_precision_loss)]
            Self::Year => date.year as f32,
            Self::DaysPassed => now.days_passed(),
            Self::Scale => clock.scale().get(),
        }
    }

    /// Does to the clock what a script wants that writes this number into the global.
    ///
    /// The hour and the scale can be written. What the game does when a script writes the date is not known: a page
    /// warns of it (claim C4 of the same file). So the clock keeps its date.
    ///
    /// # Errors
    ///
    /// Returns [`Refusal::Impossible`] with the reason for the four that hold the date, and for a number that is no hour
    /// or no scale. Nothing is changed then.
    pub fn set<E: From<TimeEvent>>(
        self,
        change: &mut Change<'_, E>,
        number: f32,
    ) -> Result<(), Refusal> {
        match self {
            Self::Hour => set_hour(change, number),
            Self::Scale => set_scale(change, number),
            Self::Day | Self::Month | Self::Year | Self::DaysPassed => Err(Refusal::Impossible {
                reason: format!("{} follows the clock and cannot be set", self.name()),
            }),
        }
    }
}
