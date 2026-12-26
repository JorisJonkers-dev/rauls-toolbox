// SPDX-License-Identifier: GPL-3.0-only

//! What a worldspace says about its weather.

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};

use crate::record::form;

/// What a plugin says about the climate of a worldspace: claim C11 of `specs/weather/weather-climate-and-day.md`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WorldWeather {
    /// Its own climate.
    pub climate: Option<FormId>,
    /// The worldspace whose climate it takes, when it takes one from another.
    pub climate_of: Option<FormId>,
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<WorldWeather>();
}

/// The bit of a worldspace that takes the climate of its parent.
const CLIMATE_OF_PARENT: u64 = 0x10;

impl Form for WorldWeather {
    const KIND: FormKind = FormKind::new(*b"WRLD");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let takes = matches!(
            record.value(*b"PNAM")?,
            Some(Value::Flags { value, .. }) if value & CLIMATE_OF_PARENT != 0
        );
        let parent = form(record, *b"WNAM")?;
        Ok(Self {
            climate: form(record, *b"CNAM")?,
            climate_of: parent.filter(|_| takes),
        })
    }
}

/// How many worldspaces are asked for a climate, one the parent of the other. It is a bound of this project and far more
/// than anybody needs: with it two worldspaces that are parents of each other come to an end.
const MOST_PARENTS: usize = 8;

/// The worldspace whose climate counts in `world`: itself, or the parent from which it takes one.
#[must_use]
pub fn has_the_climate(forms: Forms<'_>, world: FormId) -> FormId {
    let parent = |of: &FormId| forms.get::<WorldWeather>(*of)?.climate_of;
    let up = std::iter::successors(Some(world), parent);
    up.take(MOST_PARENTS).last().unwrap_or(world)
}
