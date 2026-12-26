// SPDX-License-Identifier: GPL-3.0-only

//! [`Chance`]: a weather in the list of a climate or a region.

use nvdata_resolve::FormId;
use nvsim_core::{FormError, FormRecord};

use crate::record::{Name, form_in, items, whole};
use crate::walk::{Walker, list, maybe_form};

/// A weather in the list of a climate or a region: claims C6 and C10 of `specs/weather/weather-climate-and-day.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chance {
    /// The weather.
    pub weather: FormId,
    /// How often it comes beside the others. A weather with 0 never comes.
    pub chance: u32,
    /// While this global holds 0 it does not come. `[hypothesis]`: claim C15 there.
    pub global: Option<FormId>,
}

impl Default for Chance {
    fn default() -> Self {
        Self {
            weather: FormId::MAX,
            chance: 0,
            global: None,
        }
    }
}

impl Chance {
    /// The list in this subrecord. An entry that names no weather is left out, and a chance below 0 counts as 0.
    pub(crate) fn list_of(record: &FormRecord<'_>, name: Name) -> Result<Vec<Self>, FormError> {
        let mut all = Vec::new();
        for value in items(record.value(name)?) {
            let Some(weather) = form_in(record, name, &value, "weather")? else {
                continue;
            };
            all.push(Self {
                weather,
                chance: u32::try_from(whole(name, &value, "chance")?).unwrap_or(0),
                global: form_in(record, name, &value, "global")?,
            });
        }
        Ok(all)
    }

    pub(crate) fn walk(by: &mut dyn Walker, all: &mut Vec<Self>) {
        list(by, all, |by, one| {
            by.form(&mut one.weather);
            by.number(&mut one.chance);
            maybe_form(by, &mut one.global);
        });
    }
}
