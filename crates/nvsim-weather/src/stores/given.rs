// SPDX-License-Identifier: GPL-3.0-only

//! The climates that scripts gave to worldspaces and cells.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Forms, Refusal, Start, Store, StoreKey};

use super::held::missing;
use crate::forms::cell::CellWeather;
use crate::forms::climate::Climate;
use crate::forms::worldspace::WorldWeather;

/// The climate of a worldspace or of a cell to which a script gave another one than its plugin says. It is here and not a
/// changed form, because one type of record has room for one form that play changes, and cells and worldspaces have more
/// than their weather.
pub const GIVEN: StoreKey<FormId> = StoreKey::new("weather.given");

/// Adds the store of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(GIVEN, []);
}

/// The climate of this worldspace or cell itself: what a script gave it, or else what its plugin says.
pub(crate) fn climate_of(
    given: &Store<FormId>,
    of_plugin: Option<FormId>,
    place: FormId,
) -> Option<FormId> {
    given.get(place).copied().or(of_plugin)
}

/// Whether this is a worldspace or a cell.
pub(crate) fn has_a_climate(forms: Forms<'_>, place: FormId) -> bool {
    forms.get::<WorldWeather>(place).is_some() || forms.get::<CellWeather>(place).is_some()
}

/// Gives a climate to a worldspace or a cell: claims C8 and C9 of `specs/script/jip-challenge-class-climate.md`.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] when there is no such climate, or neither a worldspace nor a cell with the other id.
/// Nothing is changed then.
pub fn give_climate<E>(
    change: &mut Change<'_, E>,
    place: FormId,
    climate: FormId,
) -> Result<(), Refusal> {
    let forms = change.forms();
    if forms.get::<Climate>(climate).is_none() {
        return Err(missing("climate", climate));
    }
    if !has_a_climate(forms, place) {
        return Err(missing("worldspace and no cell", place));
    }
    if change.read(GIVEN).get(place) != Some(&climate) {
        change.write(GIVEN).insert(place, climate);
    }
    Ok(())
}
