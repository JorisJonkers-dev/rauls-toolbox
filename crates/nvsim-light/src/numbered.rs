// SPDX-License-Identifier: GPL-3.0-only

//! The numbers of a light by name, and what is read of a record.

use std::fmt;

use nvdata_records::Value;
use nvsim_core::{FormError, StateHash};

use crate::changed::one_zero;

/// The names of the numbers that one kind of light has.
pub trait Numbered: Copy + Ord + fmt::Debug + Send + Sync + 'static {
    /// Every one of them. The place in this list is the number that a save has for it, so a new one goes to the end and
    /// none ever moves.
    const ALL: &'static [Self];

    /// Its place in [`Numbered::ALL`].
    fn number(self) -> u8 {
        let mut all = (0..).zip(Self::ALL);
        all.find(|(_, one)| **one == self)
            .map_or(u8::MAX, |(number, _)| number)
    }

    /// The one with this number.
    #[must_use]
    fn of_number(number: u8) -> Option<Self> {
        Self::ALL.get(usize::from(number)).copied()
    }
}

/// A part of a colour from a number with a fraction: claim C29.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub(crate) const fn part(number: f32) -> u8 {
    // The cast drops the fraction and stops at both ends.
    number as u8
}

/// A whole number from one with a fraction: claim C29.
#[allow(clippy::cast_possible_truncation)]
pub(crate) const fn whole(number: f32) -> i32 {
    number as i32
}

/// Adds three parts of a colour to a hash.
pub(crate) fn hash_colour(colour: [u8; 3], hash: &mut StateHash) {
    for part in colour {
        hash.put(&part);
    }
}

/// The fields of one subrecord of a light.
pub(crate) struct Fields<'a> {
    pub subrecord: [u8; 4],
    pub value: &'a Value,
}

impl Fields<'_> {
    /// A number with a fraction, or nothing when the record is too short for it.
    pub fn float(&self, name: &str) -> Result<Option<f32>, FormError> {
        match self.value.field(name) {
            None => Ok(None),
            Some(value) => float(self.subrecord, value).map(Some),
        }
    }

    /// Such a number that has to be there.
    pub fn need_float(&self, name: &str) -> Result<f32, FormError> {
        let number = self.float(name)?;
        number.ok_or_else(|| self.wrong(name))
    }

    /// A whole number, which has to be there.
    pub fn whole<N: TryFrom<i64>>(&self, name: &str) -> Result<N, FormError> {
        whole_in(self.value.field(name))
            .and_then(|number| N::try_from(number).ok())
            .ok_or_else(|| self.wrong(name))
    }

    /// Red, green and blue.
    pub fn colour(&self, name: &str) -> Result<[u8; 3], FormError> {
        let colour = self.value.field(name);
        let part = |part: &str| u8::try_from(whole_in(colour?.field(part))?).ok();
        let colour = || Some([part("red")?, part("green")?, part("blue")?]);
        colour().ok_or_else(|| self.wrong(name))
    }

    fn wrong(&self, name: &str) -> FormError {
        wrong(self.subrecord, format!("has no {name} in its layout"))
    }
}

/// The number that a value is. One that is not finite is no light, and nobody could reckon with it.
pub(crate) fn float(subrecord: [u8; 4], value: &Value) -> Result<f32, FormError> {
    match value {
        Value::Float32(number) if number.is_finite() => Ok(one_zero(*number)),
        Value::Float32(number) => Err(wrong(subrecord, format!("has {number} where a number is"))),
        _ => Err(wrong(subrecord, "is no number in its layout".to_owned())),
    }
}

/// The marks in a value, or none.
pub(crate) fn flags(value: Option<&Value>) -> u32 {
    match value {
        Some(Value::Flags { value, .. }) => u32::try_from(*value).unwrap_or_default(),
        _ => 0,
    }
}

fn whole_in(value: Option<&Value>) -> Option<i64> {
    match value? {
        Value::Signed(number) => Some(*number),
        Value::Unsigned(number) => i64::try_from(*number).ok(),
        _ => None,
    }
}

pub(crate) fn wrong(subrecord: [u8; 4], reason: String) -> FormError {
    FormError::Value { subrecord, reason }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LampValue, RoomValue};

    #[test]
    fn every_number_has_a_place_of_its_own_and_is_found_by_it() {
        fn check<V: Numbered>(count: u8) {
            assert_eq!(V::ALL.len(), usize::from(count));
            for (number, one) in (0..).zip(V::ALL) {
                assert_eq!(one.number(), number, "{one:?} is there once");
                assert_eq!(V::of_number(number), Some(*one));
            }
            assert_eq!(V::of_number(count), None);
        }
        check::<RoomValue>(16);
        check::<LampValue>(7);
        // A save has these numbers, so what stands here never changes. A new one goes to the end.
        let colours = |name: &str| ["Red", "Green", "Blue"].map(|part| format!("{name}({part})"));
        let rooms = ["Ambient", "Directional", "Fog"].map(colours).concat();
        let rest = "FogNear FogFar RotationXy RotationZ DirectionalFade ClipDistance FogPower";
        let names =
            |all: &[RoomValue]| all.iter().map(|one| format!("{one:?}")).collect::<Vec<_>>();
        assert_eq!(names(&RoomValue::ALL[..9]), rooms);
        assert_eq!(names(&RoomValue::ALL[9..]).join(" "), rest);
    }

    #[test]
    fn what_does_not_fit_becomes_the_nearest_number_that_does() {
        let parts = [-3.0, 0.9, 12.7, 255.9, 300.0].map(part);
        assert_eq!(parts, [0, 0, 12, 255, 255]);
        assert_eq!([-7.9, 7.9, 1e20].map(whole), [-7, 7, i32::MAX]);
    }

    #[test]
    fn a_layout_without_a_number_is_told() {
        let value = Value::Struct(vec![("far".to_owned(), Value::Text(String::new()))]);
        let subrecord = *b"DATA";
        let fields = Fields {
            subrecord,
            value: &value,
        };
        let told = |error: FormError| error.to_string();
        assert_eq!(
            told(fields.need_float("near").unwrap_err()),
            "DATA has no near in its layout"
        );
        assert_eq!(
            told(fields.need_float("far").unwrap_err()),
            "DATA is no number in its layout"
        );
        assert_eq!(
            told(fields.whole::<i32>("far").unwrap_err()),
            "DATA has no far in its layout"
        );
        assert_eq!(
            told(fields.colour("far").unwrap_err()),
            "DATA has no far in its layout"
        );
    }
}
