// SPDX-License-Identifier: GPL-3.0-only

//! How long a change of the weather takes when a script says so.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Start, StoreKey};

/// How many real seconds every change takes: claim C18 of `specs/weather/weather-climate-and-day.md`. Without a value each
/// weather says it itself. It belongs to no form, so the store has at most one value, under [`HOME`].
pub const CHANGE_TIME: StoreKey<u32> = StoreKey::new("weather.change-time");

/// The id under which the one value stands. No form has it.
pub const HOME: FormId = FormId::MAX;

/// Adds the store of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(CHANGE_TIME, []);
}

/// Sets the time of every change that begins from now on. With 0 each weather says its own again.
pub fn set_change_time<E>(change: &mut Change<'_, E>, seconds: u32) {
    let before = change.read(CHANGE_TIME).get(HOME).copied();
    if seconds == 0 && before.is_some() {
        change.write(CHANGE_TIME).remove(HOME);
    } else if seconds != 0 && before != Some(seconds) {
        change.write(CHANGE_TIME).insert(HOME, seconds);
    }
}
