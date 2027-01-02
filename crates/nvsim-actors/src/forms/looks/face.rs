// SPDX-License-Identifier: GPL-3.0-only

//! The numbers of a face.

use nvdata_records::Value;

const SHAPE: [u8; 4] = *b"FGGS";
const SHAPE_SIDES: [u8; 4] = *b"FGGA";
const COLOUR: [u8; 4] = *b"FGTS";

/// How far a face is from the plain one of the files, one number for each mode of the shape and of the colour: claim C2 of
/// `specs/faces/face-files.md`. No number at all is the plain face.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Face {
    /// The modes that are the same on both sides of the face.
    pub shape: Vec<f32>,
    /// Those that are not.
    pub shape_sides: Vec<f32>,
    /// The modes of the colour.
    pub colour: Vec<f32>,
}

impl Face {
    /// Takes the numbers of a subrecord, when it is one that has some.
    pub(super) fn take(&mut self, name: [u8; 4], value: &Value) {
        let list = match name {
            SHAPE => &mut self.shape,
            SHAPE_SIDES => &mut self.shape_sides,
            COLOUR => &mut self.colour,
            _ => return,
        };
        if let Value::Array(numbers) = value {
            // A number that is none moves nothing.
            let one = |number: &Value| super::read::number(Some(number)).unwrap_or_default();
            *list = numbers.iter().map(one).collect();
        }
    }

    /// Whether a subrecord has numbers of a face.
    pub(super) fn has(name: [u8; 4]) -> bool {
        [SHAPE, SHAPE_SIDES, COLOUR].contains(&name)
    }

    /// This face with another one on it: each number is the sum of the two. That a person and their race go together like
    /// this is a `[hypothesis]`, claim C16 of the same spec.
    #[must_use]
    pub fn on(&self, race: &Self) -> Self {
        let sum = |one: &[f32], other: &[f32]| {
            let long = one.len().max(other.len());
            let at = |list: &[f32], at: usize| list.get(at).copied().unwrap_or_default();
            (0..long)
                .map(|mode| at(one, mode) + at(other, mode))
                .collect()
        };
        Self {
            shape: sum(&self.shape, &race.shape),
            shape_sides: sum(&self.shape_sides, &race.shape_sides),
            colour: sum(&self.colour, &race.colour),
        }
    }
}
