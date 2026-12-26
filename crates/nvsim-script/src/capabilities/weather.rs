// SPDX-License-Identifier: GPL-3.0-only

//! The capability `weather`: the weather that is on, and what weathers, climates and regions say.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;

use crate::{CallError, Value};

/// A value of a form that says something about the weather. The numbers are those of the script functions, and one that
/// the functions do not have is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum WeatherField {
    /// A number of a weather.
    Number(i64),
    /// A colour of a weather, as one number.
    Color {
        /// What it is for.
        kind: i64,
        /// The time of the day.
        time: i64,
        /// The layer of clouds, when the script names one.
        layer: Option<i64>,
    },
    /// The modifier of the image space of a weather at a time of the day.
    Screen(i64),
    /// The path of the picture of a layer of clouds.
    Picture(i64),
    /// The path of the model of what falls.
    Falls,
    /// A number of a climate.
    ClimateNumber(i64),
    /// The path of the model of the night sky of a climate.
    NightSky,
    /// The path of the picture of the sun of a climate.
    Sun,
    /// The path of the picture of its glare.
    Glare,
    /// The priority of the weathers of a region.
    Priority,
    /// Whether the weathers of a region override.
    Overrides,
    /// The climate of a worldspace or a cell.
    Climate,
}

/// A weather in the list of a climate or a region.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListedWeather {
    /// The weather.
    pub weather: FormId,
    /// Its chance.
    pub chance: i64,
    /// The global that can switch it off.
    pub global: Option<FormId>,
}

/// Which script asks. With several players there are several weathers, and this says which one it means.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Asker {
    /// The reference on which it runs.
    pub on: Option<FormId>,
    /// The player for whom it runs.
    pub acting: Option<FormId>,
}

/// The weather where a script asks.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Sky {
    /// The weather that is on, or that comes.
    pub weather: Option<FormId>,
    /// The weather that goes, while a change goes on.
    pub outgoing: Option<FormId>,
    /// The climate.
    pub climate: Option<FormId>,
    /// Where the wind blows to, in degrees.
    pub wind: f64,
}

/// What a script wants of the weather where it asks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SkyOrder {
    /// This weather comes.
    Weather(FormId),
    /// This climate counts, or without one that of the place again.
    Climate(Option<FormId>),
    /// The wind blows to there, in degrees.
    Wind(f64),
    /// The weather is what the climate gives, and at once.
    Refresh,
    /// One flash of lightning, when it rains.
    Lightning,
}

/// Asks and changes the weather, for a script.
///
/// It exists so that a script changes the weather with the functions that a command uses: the domain of the weather
/// implements it.
///
/// Every function returns [`CallError::Failed`] with the reason when there is no such form or value. Nothing is changed
/// then.
#[allow(clippy::missing_errors_doc)]
pub trait Weather {
    /// A value of a form.
    fn field(&self, form: FormId, field: WeatherField) -> Result<Value, CallError>;

    /// Changes a value of a form.
    fn set_field(
        &mut self,
        form: FormId,
        field: WeatherField,
        value: Value,
    ) -> Result<(), CallError>;

    /// The weathers of a climate or a region, in their order.
    fn weathers(&self, form: FormId) -> Result<Vec<ListedWeather>, CallError>;

    /// Gives other weathers to a climate or a region.
    fn set_weathers(&mut self, form: FormId, all: Vec<ListedWeather>) -> Result<(), CallError>;

    /// What is on where a script asks. Nothing when nobody plays.
    fn sky(&self, asker: Asker) -> Option<Sky>;

    /// Changes what is on where a script asks. When nobody plays there is nothing to change.
    fn order(&mut self, asker: Asker, order: SkyOrder) -> Result<(), CallError>;

    /// Sets how many real seconds every change takes. With 0 each weather says it itself.
    fn set_change_time(&mut self, seconds: i64);

    /// Whether it is night by the times of a climate.
    fn is_night(&self, climate: FormId) -> Result<bool, CallError>;

    /// The phase of the moon in a climate, from 0 to 7.
    fn moon_phase(&self, climate: FormId) -> Result<i64, CallError>;
}

/// The weather of a game without weather: there is no form of it, and nothing is on.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct NullWeather;

impl NullWeather {
    fn none<T>() -> Result<T, CallError> {
        Err(CallError::Failed("this game has no weather".to_owned()))
    }
}

impl Weather for NullWeather {
    fn field(&self, _: FormId, _: WeatherField) -> Result<Value, CallError> {
        Self::none()
    }

    fn set_field(&mut self, _: FormId, _: WeatherField, _: Value) -> Result<(), CallError> {
        Self::none()
    }

    fn weathers(&self, _: FormId) -> Result<Vec<ListedWeather>, CallError> {
        Self::none()
    }

    fn set_weathers(&mut self, _: FormId, _: Vec<ListedWeather>) -> Result<(), CallError> {
        Self::none()
    }

    fn sky(&self, _: Asker) -> Option<Sky> {
        None
    }

    fn order(&mut self, _: Asker, _: SkyOrder) -> Result<(), CallError> {
        Self::none()
    }

    fn set_change_time(&mut self, _: i64) {}

    fn is_night(&self, _: FormId) -> Result<bool, CallError> {
        Self::none()
    }

    fn moon_phase(&self, _: FormId) -> Result<i64, CallError> {
        Self::none()
    }
}

/// Keeps what it was told and gives it back when it is asked. It is never night, and the moon is full.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct RecordingWeather {
    /// The values that were set.
    pub fields: BTreeMap<(FormId, WeatherField), Value>,
    /// The weathers that climates and regions were given.
    pub lists: BTreeMap<FormId, Vec<ListedWeather>>,
    /// What is on. The test says so.
    pub sky: Option<Sky>,
    /// What was wanted of the weather, in its order.
    pub orders: Vec<(Asker, SkyOrder)>,
    /// How long every change takes.
    pub change_time: i64,
}

impl Weather for RecordingWeather {
    fn field(&self, form: FormId, field: WeatherField) -> Result<Value, CallError> {
        let value = self.fields.get(&(form, field)).cloned();
        value.map_or_else(NullWeather::none, Ok)
    }

    fn set_field(
        &mut self,
        form: FormId,
        field: WeatherField,
        value: Value,
    ) -> Result<(), CallError> {
        self.fields.insert((form, field), value);
        Ok(())
    }

    fn weathers(&self, form: FormId) -> Result<Vec<ListedWeather>, CallError> {
        Ok(self.lists.get(&form).cloned().unwrap_or_default())
    }

    fn set_weathers(&mut self, form: FormId, all: Vec<ListedWeather>) -> Result<(), CallError> {
        self.lists.insert(form, all);
        Ok(())
    }

    fn sky(&self, _: Asker) -> Option<Sky> {
        self.sky
    }

    fn order(&mut self, asker: Asker, order: SkyOrder) -> Result<(), CallError> {
        self.orders.push((asker, order));
        Ok(())
    }

    fn set_change_time(&mut self, seconds: i64) {
        self.change_time = seconds;
    }

    fn is_night(&self, _: FormId) -> Result<bool, CallError> {
        Ok(false)
    }

    fn moon_phase(&self, _: FormId) -> Result<i64, CallError> {
        Ok(0)
    }
}
