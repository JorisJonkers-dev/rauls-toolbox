// SPDX-License-Identifier: GPL-3.0-only

//! An image space: the look of the screen in a place.

use nvdata_records::Value;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};

use crate::numbered::{float, wrong};
use crate::screen::{Cover, Look, NUMBERS, Number};

const DATA: [u8; 4] = *b"DNAM";
/// The field for all that the layout does not name.
const REST: &str = "rest";

/// The look that a record states: claims C1 to C3 of `specs/weather/image-spaces.md`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageSpace(pub Look);

/// The numbers that stand at the same place in every record, by the name in the layout.
const NAMED: [(Number, &str); 7] = [
    (Number::EyeSpeed, "eye_adapt_speed"),
    (Number::GlowRadius, "blur_radius"),
    (Number::EyeGoal, "target_lum"),
    (Number::EyeMost, "upper_lum_clamp"),
    (Number::GlowStrength, "bright_scale"),
    (Number::GlowFrom, "bright_clamp"),
    (Number::Sun, "sunlight_dimmer"),
];

/// Where in the rest the last numbers begin when the record has none for skin: claim C2. In a whole record it has, and
/// all that follow stand one place further.
const COLOURS: usize = 10;
/// The length of the rest of a whole record, in numbers.
const WHOLE: usize = 24;
/// The lengths of the others.
const SHORTER: [usize; 2] = [23, 19];

impl Form for ImageSpace {
    const KIND: FormKind = FormKind::new(*b"IMGS");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let data = record.need(DATA)?;
        let field = |name: &str| {
            let value = data.field(name);
            value.ok_or_else(|| wrong(DATA, format!("has no {name} in its layout")))
        };
        let mut numbers = [0.0; NUMBERS];
        for (number, name) in NAMED {
            numbers[number as usize] = float(DATA, field(name)?)?;
        }
        let Value::Bytes(rest) = field(REST)? else {
            return Err(wrong(DATA, "has no bytes at its end".to_owned()));
        };
        let (rest, over) = rest.as_chunks::<4>();
        let first = match rest.len() {
            WHOLE => COLOURS + 1,
            shorter if SHORTER.contains(&shorter) => COLOURS,
            _ => usize::MAX,
        };
        let last = rest.get(first..).filter(|_| over.is_empty());
        let last = last.and_then(|last| last.first_chunk::<8>());
        let Some(last) = last else {
            let bytes = rest.len() * 4 + over.len();
            return Err(wrong(
                DATA,
                format!("has {bytes} bytes after its first part"),
            ));
        };
        let mut all = [0.0; 8];
        for (number, bytes) in all.iter_mut().zip(last) {
            *number = float(DATA, &Value::Float32(f32::from_le_bytes(*bytes)))?;
        }
        let [
            saturation,
            middle,
            contrast,
            brightness,
            red,
            green,
            blue,
            share,
        ] = all;
        for (number, value) in [
            (Number::Saturation, saturation),
            (Number::ContrastMiddle, middle),
            (Number::Contrast, contrast),
            (Number::Brightness, brightness),
        ] {
            numbers[number as usize] = value;
        }
        Ok(Self(Look {
            numbers,
            tint: Cover {
                colour: [red, green, blue],
                share: share.clamp(0.0, 1.0),
            },
            fade: Cover::default(),
        }))
    }
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<ImageSpace>();
}
