// SPDX-License-Identifier: GPL-3.0-only

//! A script wants to see lightning.

use nvdata_resolve::FormId;

/// One flash of lightning with its sound, for everybody who is outside in this worldspace: claim C27 of
/// `specs/weather/weather-climate-and-day.md`. The lightning of a weather itself is no event, because it changes nothing:
/// each machine draws it for itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    /// The worldspace, or the room that behaves like the outside.
    pub space: FormId,
}
