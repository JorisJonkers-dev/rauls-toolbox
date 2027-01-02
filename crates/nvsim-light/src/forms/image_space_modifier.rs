// SPDX-License-Identifier: GPL-3.0-only

//! A modifier of an image space: how the look of the screen changes, all the time or over some seconds.

use std::sync::Arc;

use nvdata_records::Value;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};

use crate::numbered::{float, wrong};
use crate::screen::{Change, Cover, NUMBERS, Number};

const DATA: [u8; 4] = *b"DNAM";
const TINT: [u8; 4] = *b"TNAM";
const FADE: [u8; 4] = *b"NAM3";

/// The number that a record has for each: the first letter of the name of its subrecords, which is this for what a number is
/// multiplied with and 0x40 more for what is added. Which of 18 and 19 is which is claim C5.
const LETTERS: [(Number, u8); NUMBERS] = [
    (Number::EyeSpeed, 0),
    (Number::GlowRadius, 1),
    (Number::EyeGoal, 4),
    (Number::EyeMost, 5),
    (Number::GlowStrength, 6),
    (Number::GlowFrom, 7),
    (Number::Sun, 11),
    (Number::Saturation, 17),
    (Number::ContrastMiddle, 18),
    (Number::Contrast, 19),
    (Number::Brightness, 20),
];
const ADDED: u8 = 0x40;

/// Values at moments from 0, where it begins, to 1, where it ends, in their order.
#[derive(Debug, Clone, PartialEq)]
struct Curve<const N: usize>(Arc<[(f32, [f32; N])]>);

impl<const N: usize> Curve<N> {
    fn of(record: &FormRecord<'_>, name: [u8; 4], fields: [&str; N]) -> Result<Self, FormError> {
        let moments = match record.value(name)? {
            Some(Value::Array(moments)) => moments,
            _ => Vec::new(),
        };
        let number = |moment: &Value, field: &str| {
            let value = moment.field(field);
            let value =
                value.ok_or_else(|| wrong(name, format!("has no {field} in its layout")))?;
            float(name, value)
        };
        let moments = moments.iter().map(|moment| {
            let mut values = [0.0; N];
            for (value, field) in values.iter_mut().zip(fields) {
                *value = number(moment, field)?;
            }
            Ok((number(moment, "time")?, values))
        });
        let mut moments = moments.collect::<Result<Vec<_>, FormError>>()?;
        moments.sort_by(|(one, _), (other, _)| one.total_cmp(other));
        Ok(Self(moments.into()))
    }

    /// The values at this moment, on the straight line between the two around it: claim C8.
    fn at(&self, moment: f32) -> Option<[f32; N]> {
        let after = self.0.partition_point(|(time, _)| *time <= moment);
        let &(from, start) = self.0.get(after.saturating_sub(1))?;
        let Some(&(to, end)) = self.0.get(after).filter(|_| after > 0) else {
            return Some(start);
        };
        let part = (moment - from) / (to - from);
        let mut values = start;
        for (value, end) in values.iter_mut().zip(end) {
            *value += (end - *value) * part;
        }
        Some(values)
    }
}

/// What a record states: claims C4 to C8 of `specs/weather/image-spaces.md`.
#[derive(Debug, Clone, PartialEq)]
pub struct ImageSpaceModifier {
    /// How many seconds it goes on. One that says nothing of it is as at its beginning all the time.
    pub seconds: Option<f32>,
    /// By what each number is multiplied, and what is added to it.
    numbers: [[Curve<1>; 2]; NUMBERS],
    tint: Curve<4>,
    fade: Curve<4>,
}

impl ImageSpaceModifier {
    /// What it does so far into it, from 0 to 1.
    #[must_use]
    pub fn at(&self, moment: f32) -> Change {
        let moment = if self.seconds.is_some() { moment } else { 0.0 };
        let cover = |curve: &Curve<4>| {
            let [red, green, blue, share] = curve.at(moment).unwrap_or_default();
            Cover {
                colour: [red, green, blue],
                share: share.clamp(0.0, 1.0),
            }
        };
        let mut change = Change {
            tint: cover(&self.tint),
            fade: cover(&self.fade),
            ..Change::NONE
        };
        for ((times, plus), curves) in change.numbers.iter_mut().zip(&self.numbers) {
            for (number, curve) in [times, plus].into_iter().zip(curves) {
                if let Some([value]) = curve.at(moment) {
                    *number = value;
                }
            }
        }
        change
    }
}

impl Form for ImageSpaceModifier {
    const KIND: FormKind = FormKind::new(*b"IMAD");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let data = record.need(DATA)?;
        let is_animated = matches!(data.field("animatable"), Some(Value::Unsigned(1..)));
        let seconds = data.field("duration").filter(|_| is_animated);
        let mut numbers = std::array::from_fn(|_| std::array::from_fn(|_| Curve([].into())));
        for (number, letter) in LETTERS {
            for (curve, more) in numbers[number as usize].iter_mut().zip([0, ADDED]) {
                *curve = Curve::of(record, [letter + more, b'I', b'A', b'D'], ["value"])?;
            }
        }
        let colour = ["red", "green", "blue", "alpha"];
        Ok(Self {
            seconds: seconds.map(|seconds| float(DATA, seconds)).transpose()?,
            numbers,
            tint: Curve::of(record, TINT, colour)?,
            fade: Curve::of(record, FADE, colour)?,
        })
    }
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<ImageSpaceModifier>();
}
