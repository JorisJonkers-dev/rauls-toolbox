// SPDX-License-Identifier: GPL-3.0-only

//! The values of the forms by the numbers of the script functions.
//!
//! The numbers and what each stands for are `[documented]`: claims C6 to C8 of
//! `specs/script/jip-textures-water-weather-worldspace.md` and C8 of `specs/script/jip-challenge-class-climate.md`. In
//! which unit a number is that the record holds as one byte is claim C5 of `specs/weather/weather-climate-and-day.md`.

use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_script::Value;
use nvsim_script::capabilities::WeatherField;

use crate::forms::climate::Climate;
use crate::forms::region::Region;
use crate::forms::weather::{Color, ColorKind, Weather};

/// Why a value is not read or set.
pub(crate) type Refused = String;

/// A form with values that a script reads and sets.
pub(crate) trait Fields {
    /// The value of this field.
    fn get(&self, field: WeatherField) -> Result<Value, Refused>;

    /// Changes it. A number that the field cannot hold becomes the nearest one that it can.
    fn set(&mut self, field: WeatherField, value: &Value) -> Result<(), Refused>;
}

/// The whole of a number that the record holds as one byte.
const WHOLE: f64 = 255.0;
/// What the page of the record divides the speed of a layer of clouds by.
const CLOUDS: f64 = 2550.0;

/// One number of a weather.
enum Number<'w> {
    /// A byte, and what a script sees it as a part of.
    Part(&'w mut u8, f64),
    /// A byte that is a number of its own.
    Plain(&'w mut u8),
    Color(&'w mut Color),
    Fraction(&'w mut f32),
}

impl Weather {
    fn number(&mut self, number: i64) -> Result<Number<'_>, Refused> {
        let (day, night) = (&mut self.fog_by_day, &mut self.fog_by_night);
        Ok(match number {
            0..=3 => {
                let layer = usize::try_from(number).unwrap_or_default();
                Number::Part(&mut self.clouds[layer].speed, CLOUDS)
            }
            4 => Number::Part(&mut self.wind, WHOLE),
            5 => Number::Part(&mut self.change, WHOLE),
            6 => Number::Part(&mut self.sun_glare, WHOLE),
            7 => Number::Part(&mut self.sun_harm, WHOLE),
            8 => Number::Part(&mut self.falling.begins, WHOLE),
            9 => Number::Part(&mut self.falling.ends, WHOLE),
            10 => Number::Part(&mut self.lightning.begins, WHOLE),
            11 => Number::Part(&mut self.lightning.ends, WHOLE),
            12 => Number::Part(&mut self.lightning_often, WHOLE),
            13 => Number::Plain(&mut self.class),
            14 => Number::Color(&mut self.lightning_color),
            15 => Number::Fraction(&mut day.near),
            16 => Number::Fraction(&mut day.far),
            17 => Number::Fraction(&mut night.near),
            18 => Number::Fraction(&mut night.far),
            19 => Number::Fraction(&mut day.power),
            20 => Number::Fraction(&mut night.power),
            _ => return Err(format!("a weather has no number {number}")),
        })
    }

    /// The colour of a kind at a time. With a layer the two kinds that a page calls clouds are the colours of that layer.
    /// `[hypothesis]`: the page does not say for which kinds the layer counts.
    fn color(&mut self, kind: i64, time: i64, layer: Option<i64>) -> Result<&mut Color, Refused> {
        let is_cloud =
            kind == ColorKind::CloudsBelow as i64 || kind == ColorKind::CloudsAbove as i64;
        let row = match layer.filter(|_| is_cloud) {
            Some(layer) => {
                let layer = at(&mut self.clouds, layer, "layer of clouds")?;
                &mut layer.colors
            }
            None => at(&mut self.colors, kind, "kind of colour")?,
        };
        at(row, time, "time of the day")
    }
}

/// The thing with this number, or that there is none.
fn at<'t, T>(all: &'t mut [T], number: i64, what: &str) -> Result<&'t mut T, Refused> {
    let place = usize::try_from(number).ok();
    let found = place.and_then(|place| all.get_mut(place));
    found.ok_or_else(|| format!("there is no {what} {number}"))
}

/// A colour as one number: red times a million, green times a thousand, and blue.
fn packed([red, green, blue]: Color) -> i64 {
    i64::from(red) * 1_000_000 + i64::from(green) * 1000 + i64::from(blue)
}

fn unpacked(number: i64) -> Color {
    [number / 1_000_000, number / 1000 % 1000, number % 1000].map(byte)
}

/// The nearest byte.
fn byte(number: i64) -> u8 {
    u8::try_from(number.clamp(0, 255)).unwrap_or_default()
}

/// The nearest whole number.
fn whole(value: &Value) -> i64 {
    match value {
        Value::Int(number) => *number,
        #[allow(clippy::cast_possible_truncation, reason = "the nearest one is meant")]
        Value::Float(number) => (number + 0.5).floor() as i64,
        _ => 0,
    }
}

fn fraction(value: &Value) -> f64 {
    match value {
        #[allow(clippy::cast_precision_loss, reason = "a script has no wider number")]
        Value::Int(number) => *number as f64,
        Value::Float(number) => *number,
        _ => 0.0,
    }
}

fn path(value: &Value) -> Option<Arc<str>> {
    match value {
        Value::Text(path) if !path.is_empty() => Some(path.as_str().into()),
        _ => None,
    }
}

fn text(path: Option<&Arc<str>>) -> Value {
    Value::Text(path.map_or_default(ToString::to_string))
}

pub(crate) fn form(value: &Value) -> Option<FormId> {
    match value {
        Value::Form(form) => *form,
        _ => None,
    }
}

fn not_here(field: WeatherField) -> Refused {
    format!("it has no {field:?}")
}

impl Fields for Weather {
    fn get(&self, field: WeatherField) -> Result<Value, Refused> {
        // One list of the fields serves reading and changing, so what is read is a copy.
        let mut copy = self.clone();
        Ok(match field {
            WeatherField::Number(number) => Value::Float(match copy.number(number)? {
                Number::Part(byte, of) => f64::from(*byte) / of,
                Number::Plain(byte) => f64::from(*byte),
                #[allow(clippy::cast_precision_loss, reason = "nine digits fit")]
                Number::Color(color) => packed(*color) as f64,
                Number::Fraction(number) => f64::from(*number),
            }),
            WeatherField::Color { kind, time, layer } => {
                Value::Int(packed(*copy.color(kind, time, layer)?))
            }
            WeatherField::Screen(time) => {
                Value::Form(*at(&mut copy.screens, time, "time of the day")?)
            }
            WeatherField::Picture(layer) => text(
                at(&mut copy.clouds, layer, "layer of clouds")?
                    .picture
                    .as_ref(),
            ),
            WeatherField::Falls => text(self.falls.as_ref()),
            other => return Err(not_here(other)),
        })
    }

    fn set(&mut self, field: WeatherField, value: &Value) -> Result<(), Refused> {
        match field {
            WeatherField::Number(number) => match self.number(number)? {
                Number::Part(part, of) => *part = byte(whole(&Value::Float(fraction(value) * of))),
                Number::Plain(number) => *number = byte(whole(value)),
                Number::Color(color) => *color = unpacked(whole(value)),
                Number::Fraction(number) => {
                    #[allow(clippy::cast_possible_truncation, reason = "a record has no more")]
                    let to = fraction(value) as f32;
                    if !to.is_finite() {
                        return Err(format!("{to} is no distance"));
                    }
                    *number = to;
                }
            },
            WeatherField::Color { kind, time, layer } => {
                *self.color(kind, time, layer)? = unpacked(whole(value));
            }
            WeatherField::Screen(time) => {
                *at(&mut self.screens, time, "time of the day")? = form(value);
            }
            WeatherField::Picture(layer) => {
                at(&mut self.clouds, layer, "layer of clouds")?.picture = path(value);
            }
            WeatherField::Falls => self.falls = path(value),
            other => return Err(not_here(other)),
        }
        Ok(())
    }
}

/// The last minute of a day.
const LAST_MINUTE: i64 = 24 * 60 - 1;

impl Fields for Climate {
    fn get(&self, field: WeatherField) -> Result<Value, Refused> {
        let number = |number| Ok(Value::Int(i64::from(number)));
        match field {
            WeatherField::ClimateNumber(time @ 0..=3) => {
                let mut times = self.sun_times;
                number(*at(&mut times, time, "time")?)
            }
            WeatherField::ClimateNumber(4) => number(self.volatility.into()),
            WeatherField::ClimateNumber(5) => number(self.moons.into()),
            WeatherField::ClimateNumber(6) => number(self.days_of_a_phase.into()),
            WeatherField::ClimateNumber(other) => Err(format!("a climate has no number {other}")),
            WeatherField::NightSky => Ok(text(self.night_sky.as_ref())),
            WeatherField::Sun => Ok(text(self.sun.as_ref())),
            WeatherField::Glare => Ok(text(self.glare.as_ref())),
            other => Err(not_here(other)),
        }
    }

    /// A time is a minute of the day. There are four answers to which moons there are, and a phase lasts at most 63 days,
    /// because the record has no room for more.
    fn set(&mut self, field: WeatherField, value: &Value) -> Result<(), Refused> {
        let number = |most: i64| whole(value).clamp(0, most);
        match field {
            WeatherField::ClimateNumber(time @ 0..=3) => {
                let minute = u32::try_from(number(LAST_MINUTE)).unwrap_or_default();
                *at(&mut self.sun_times, time, "time")? = minute;
            }
            WeatherField::ClimateNumber(4) => self.volatility = byte(number(255)),
            WeatherField::ClimateNumber(5) => self.moons = byte(number(3)),
            WeatherField::ClimateNumber(6) => self.days_of_a_phase = byte(number(63)),
            WeatherField::ClimateNumber(other) => {
                return Err(format!("a climate has no number {other}"));
            }
            WeatherField::NightSky => self.night_sky = path(value),
            WeatherField::Sun => self.sun = path(value),
            WeatherField::Glare => self.glare = path(value),
            other => return Err(not_here(other)),
        }
        Ok(())
    }
}

/// A region that says nothing about the weather has no priority, and a script cannot give it one.
impl Fields for Region {
    fn get(&self, field: WeatherField) -> Result<Value, Refused> {
        let weathers = self.weathers.as_ref();
        let weathers = weathers.ok_or("it says nothing about the weather")?;
        match field {
            WeatherField::Priority => Ok(Value::Int(weathers.priority.into())),
            WeatherField::Overrides => Ok(Value::Int(weathers.overrides.into())),
            other => Err(not_here(other)),
        }
    }

    fn set(&mut self, field: WeatherField, value: &Value) -> Result<(), Refused> {
        let weathers = self.weathers.as_mut();
        let weathers = weathers.ok_or("it says nothing about the weather")?;
        match field {
            WeatherField::Priority => weathers.priority = byte(whole(value)),
            WeatherField::Overrides => weathers.overrides = whole(value) != 0,
            other => return Err(not_here(other)),
        }
        Ok(())
    }
}
