// SPDX-License-Identifier: GPL-3.0-only

//! What readers outside the simulation get of the clock.

use nvdata_resolve::FormId;
use nvsim_core::{Forms, Projection, StoreKey};

use crate::stores::clock::CLOCK;
use crate::{Clock, Date};

/// The time, for whoever shows it or draws the sky. There is one row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClockRow {
    /// The date.
    pub date: Date,
    /// The hour of the day with its fraction, from 0 and less than 24.
    pub hour: f32,
    /// How many minutes of the game pass in one real minute.
    pub scale: f32,
}

impl Projection for ClockRow {
    type Value = Clock;
    type Row = Self;
    const STORE: StoreKey<Clock> = CLOCK;

    fn row(_: FormId, clock: &Clock, _: Forms<'_>) -> Self {
        Self {
            date: clock.now().date(),
            hour: clock.now().hour(),
            scale: clock.scale().get(),
        }
    }
}
