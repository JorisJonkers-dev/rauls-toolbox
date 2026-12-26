// SPDX-License-Identifier: GPL-3.0-only

//! What a cell says about its weather.

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};

use crate::record::{form, items};

/// What a plugin says about the weather in a cell: claims C11 and C13 of `specs/weather/weather-climate-and-day.md`.
/// Where the cell is, says the form of `nvsim-world`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CellWeather {
    /// The regions that it is in.
    pub regions: Vec<FormId>,
    /// Its own climate.
    pub climate: Option<FormId>,
    /// Whether a room behaves like the outside.
    pub is_like_outside: bool,
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<CellWeather>();
}

const REGIONS: [u8; 4] = *b"XCLR";
/// The bit of a room that behaves like the outside.
const LIKE_OUTSIDE: u64 = 0x80;

impl Form for CellWeather {
    const KIND: FormKind = FormKind::new(*b"CELL");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let regions = items(record.value(REGIONS)?);
        let regions = regions.iter().map(|one| record.form_id(REGIONS, one));
        let flags = record.value(*b"DATA")?;
        Ok(Self {
            regions: regions
                .filter_map(Result::transpose)
                .collect::<Result<_, _>>()?,
            climate: form(record, *b"XCCM")?,
            is_like_outside: matches!(
                flags,
                Some(Value::Flags { value, .. }) if value & LIKE_OUTSIDE != 0
            ),
        })
    }
}
