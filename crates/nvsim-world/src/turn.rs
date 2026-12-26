// SPDX-License-Identifier: GPL-3.0-only

//! How something is turned, and what that means.

use std::f64::consts::{FRAC_PI_2, TAU};
use std::fmt;

use nvsim_core::{HashState, StateHash};
use nvsim_save::{SaveError, SectionReader, SectionWriter};

/// The step in which two machines compare an angle, in radians: a seventieth of a degree. At the far end of a thing that
/// is as long as a cell it is one unit.
const STEP: f32 = 1.0 / 4096.0;

/// How something is turned: the angles about X, Y and Z as the plugin file has them. That they are radians is a
/// `[hypothesis]`: claim C11 of `specs/records/placed-reference.md`, which the request `placed-rotation-unit` settles.
///
/// It exists so that an angle that is none is refused once, on its way in. An angle is kept as it came, also when it is
/// more than a whole turn, so what a script wrote is what a script reads.
///
/// What the three angles mean together is in [`Turn::axes`] and nowhere else in the simulation. The angle about Z alone
/// says where the front of a person points: X = sin a, Y = cos a, `[documented]` in claim C6.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Turn([f32; 3]);

impl Turn {
    /// Not turned at all.
    pub const NONE: Self = Self([0.0; 3]);

    /// A turn from the angles about X, Y and Z. The two zeros are one number here, as in a
    /// [`Position`](crate::Position).
    ///
    /// # Errors
    ///
    /// Returns [`NotATurn`] when one of them is infinite or not a number.
    pub fn new(radians: [f32; 3]) -> Result<Self, NotATurn> {
        if radians.iter().all(|angle| angle.is_finite()) {
            Ok(Self(radians.map(|a| if a == 0.0 { 0.0 } else { a })))
        } else {
            Err(NotATurn(radians))
        }
    }

    /// The angles about X, Y and Z.
    #[must_use]
    pub const fn radians(self) -> [f32; 3] {
        self.0
    }

    /// Where the X, the Y and the Z of the thing itself point in the world, with the axes of the plugin file. Each has the
    /// length 1. What lies at (x, y, z) in the model lies at x times the first, y times the second and z times the third.
    ///
    /// The angles are applied about the axes of the world, which stay where they are: first the one about Z, then the one
    /// about Y, last the one about X. Each turns clockwise, seen from the positive end of its axis. The order is a
    /// `[hypothesis]`, claim C10 of `specs/records/placed-reference.md`, and so is the sign of the angle about Y as a rule
    /// for all things, claim C9. The request `placed-rotation-order` settles both, and then only this function changes, and
    /// `turn_to_bevy` in the crate `nvengine-world`.
    ///
    /// It gives the same bits on every system: a sine of the standard library does not.
    #[must_use]
    pub fn axes(self) -> [[f32; 3]; 3] {
        let [x, y, z] = self.0.map(|angle| sin_cos(f64::from(angle)));
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|axis: [f64; 3]| {
            let turned = about_x(about_y(about_z(axis, z), y), x);
            #[allow(
                clippy::cast_possible_truncation,
                reason = "a part of a direction needs no more digits"
            )]
            turned.map(|part| part as f32)
        })
    }

    /// Writes the three angles as `f32`.
    pub(crate) fn write(self, out: &mut SectionWriter) {
        self.0.into_iter().for_each(|angle| out.f32(angle));
    }

    /// Reads what [`Turn::write`] wrote.
    pub(crate) fn read(input: &mut SectionReader<'_>) -> Result<Self, SaveError> {
        let radians = [input.f32()?, input.f32()?, input.f32()?];
        Self::new(radians).map_err(|error| input.wrong(error.to_string()))
    }
}

/// The sine and the cosine of an angle.
type SinCos = (f64, f64);

/// Turns a direction about Z: what points along Y points along X after a right angle.
fn about_z([x, y, z]: [f64; 3], (sin, cos): SinCos) -> [f64; 3] {
    [x * cos + y * sin, y * cos - x * sin, z]
}

/// Turns a direction about Y: what points along X points along Z after a right angle.
fn about_y([x, y, z]: [f64; 3], (sin, cos): SinCos) -> [f64; 3] {
    [x * cos - z * sin, y, z * cos + x * sin]
}

/// Turns a direction about X: what points along Z points along Y after a right angle.
fn about_x([x, y, z]: [f64; 3], (sin, cos): SinCos) -> [f64; 3] {
    [x, y * cos + z * sin, z * cos - y * sin]
}

/// The sine and the cosine of an angle in radians, from addition, multiplication, division and the rest of a division
/// only. Those give the same bits on every system. Both are the series of any textbook of analysis, after the angle is
/// made small.
fn sin_cos(angle: f64) -> SinCos {
    let angle = angle % TAU;
    let quarters = (angle / FRAC_PI_2).round();
    let x = angle - quarters * FRAC_PI_2;
    let square = x * x;
    // From the last term to the first: each is the one before it times -x² / (n (n - 1)).
    let (mut sin, mut cos) = (1.0, 1.0);
    let mut n = 18.0;
    while n > 1.0 {
        cos = 1.0 - square / (n * (n - 1.0)) * cos;
        sin = 1.0 - square / (n * (n + 1.0)) * sin;
        n -= 2.0;
    }
    sin *= x;
    // From -4 to 4.
    #[allow(clippy::cast_possible_truncation, reason = "a small whole number")]
    match (quarters as i8).rem_euclid(4) {
        0 => (sin, cos),
        1 => (cos, -sin),
        2 => (-sin, -cos),
        _ => (-cos, sin),
    }
}

impl HashState for Turn {
    fn hash_state(&self, hash: &mut StateHash) {
        for angle in self.0 {
            hash.rounded(angle, STEP);
        }
    }
}

/// Three numbers that are no [`Turn`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NotATurn(pub [f32; 3]);

impl fmt::Display for NotATurn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [x, y, z] = self.0;
        write!(
            f,
            "({x}, {y}, {z}) is not a turn: the angles about X, Y and Z have to be finite numbers"
        )
    }
}

impl std::error::Error for NotATurn {}

#[cfg(test)]
mod tests {
    use super::*;
    use nvsim_core::Precision;

    fn degrees(angles: [f32; 3]) -> Turn {
        Turn::new(angles.map(f32::to_radians)).unwrap()
    }

    #[test]
    fn an_angle_that_is_infinite_or_none_is_no_turn_about_any_axis() {
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            for axis in 0..3 {
                let mut radians = [1.0, 2.0, 3.0];
                radians[axis] = bad;
                assert!(Turn::new(radians).is_err(), "{radians:?}");
            }
        }
        assert_eq!(
            Turn::new([0.5, f32::NAN, 0.0]).unwrap_err().to_string(),
            "(0.5, NaN, 0) is not a turn: the angles about X, Y and Z have to be finite numbers"
        );
        let zero = Turn::new([-0.0, 0.0, -0.0]).unwrap();
        assert_eq!(zero.radians().map(f32::to_bits), [0; 3]);
    }

    /// The table of `specs/observations/placed-rotation-order.md`: a node 100 units along each axis of the model, in five
    /// references.
    #[test]
    fn a_turn_means_what_the_request_for_an_observation_expects() {
        type Nodes = [[f32; 3]; 3];
        let table: [([f32; 3], Nodes); 5] = [
            (
                [0.0; 3],
                [[100.0, 0.0, 0.0], [0.0, 100.0, 0.0], [0.0, 0.0, 100.0]],
            ),
            (
                [30.0, 0.0, 0.0],
                [[100.0, 0.0, 0.0], [0.0, 86.6, -50.0], [0.0, 50.0, 86.6]],
            ),
            (
                [0.0, 30.0, 0.0],
                [[86.6, 0.0, 50.0], [0.0, 100.0, 0.0], [-50.0, 0.0, 86.6]],
            ),
            (
                [0.0, 0.0, 30.0],
                [[86.6, -50.0, 0.0], [50.0, 86.6, 0.0], [0.0, 0.0, 100.0]],
            ),
            (
                [30.0, 50.0, 70.0],
                [[22.0, -68.3, 69.7], [60.4, 65.6, 45.2], [-76.6, 32.1, 55.7]],
            ),
        ];
        for (angles, nodes) in table {
            let axes = degrees(angles).axes();
            for (axis, node) in axes.iter().flatten().zip(nodes.iter().flatten()) {
                assert!((axis * 100.0 - node).abs() < 0.06, "{angles:?}: {axes:?}");
            }
        }
    }

    #[test]
    fn a_thing_that_is_not_turned_has_the_axes_of_the_world_to_the_bit() {
        let axes = Turn::NONE.axes().map(|axis| axis.map(f32::to_bits));
        let one = 1.0_f32.to_bits();
        assert_eq!(axes, [[one, 0, 0], [0, one, 0], [0, 0, one]]);
    }

    #[test]
    fn the_sine_and_the_cosine_are_those_of_the_standard_library_but_for_the_last_bits() {
        for step in -4000_i32..4000 {
            let angle = f64::from(step) * 0.007_3;
            let (sin, cos) = sin_cos(angle);
            let off = (sin - angle.sin()).abs().max((cos - angle.cos()).abs());
            assert!(off < 2e-15, "{angle}: {off}");
        }
        // Whatever stands in a file, an axis stays an axis.
        for angle in [1e9, -1e30, f32::MAX, f32::MIN_POSITIVE] {
            for axis in Turn::new([angle; 3]).unwrap().axes() {
                let length: f32 = axis.iter().map(|part| part * part).sum();
                assert!((length - 1.0).abs() < 1e-6, "{angle}: {axis:?}");
            }
        }
    }

    /// The same bits on every system: a change of one of them here is a change for all who play together.
    #[test]
    fn a_turn_gives_these_bits_on_every_system() {
        let axes = Turn::new([0.5, 0.25, 0.125]).unwrap().axes();
        let bits = axes.map(|axis| axis.map(f32::to_bits));
        let expected = [
            [0x3F76_1B35, 0x3C07_8F7D, 0x3E8C_E671],
            [0x3DF7_656A, 0x3F62_B1A7, 0xBEE5_B0FA],
            [0xBE7D_5777, 0x3EED_D5BE, 0x3F59_AD4E],
        ];
        assert_eq!(bits, expected, "{bits:#010x?}");
    }

    #[test]
    fn a_hash_for_two_machines_passes_over_a_difference_in_the_last_bit() {
        let hash = |radians, precision| {
            let mut hash = StateHash::new(precision);
            hash.put(&Turn::new(radians).unwrap());
            hash.finish()
        };
        let here = [6.25_f32, -3.0, 0.5];
        let last_bit = here.map(|angle| f32::from_bits(angle.to_bits() + 1));
        let a_step = [6.25, -3.0, 0.5 + STEP];
        let (rounded, exact) = (Precision::Rounded, Precision::Exact);
        assert_eq!(hash(here, rounded), hash(last_bit, rounded));
        assert_ne!(hash(here, exact), hash(last_bit, exact));
        assert_ne!(hash(here, rounded), hash(a_step, rounded));
    }
}
