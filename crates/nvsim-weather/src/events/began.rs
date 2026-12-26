// SPDX-License-Identifier: GPL-3.0-only

//! The weather begins to change.

use nvdata_resolve::FormId;

/// The weather of a player begins to change. The original of this event is that of an extender: claim C20 of
/// `specs/weather/weather-climate-and-day.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    /// The reference of the player's body.
    pub player: FormId,
    /// The weather that comes. Nothing when none can.
    pub weather: Option<FormId>,
    /// The weather that goes.
    pub from: Option<FormId>,
}
