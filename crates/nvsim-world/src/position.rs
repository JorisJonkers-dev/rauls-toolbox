// SPDX-License-Identifier: GPL-3.0-only

//! Where something stands.

use std::fmt;

use nvsim_core::{HashState, StateHash};

/// The step in which two machines compare a position, in the unit of the plugin file. Up to 262,144 units from the
/// origin the last bit of a number is worth a quarter of it at most. Much further out a difference in the last bit costs
/// a repair that was not needed.
pub(crate) const STEP: f32 = 1.0 / 16.0;

/// Where something stands: X, Y and Z, with the numbers and the axes of the plugin file.
///
/// It exists so that a position that is no place is refused once, on its way in. What the unit is and where the axes
/// point is in claims C2 to C5 of `specs/records/placed-reference.md`; nothing here depends on it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position([f32; 3]);

impl Position {
    /// A position from X, Y and Z. The two zeros, 0 and -0, are one number here, so that equal positions have equal
    /// hashes. The other way round does not hold: a hash for two machines passes over a small difference, so it never
    /// says whether something moved.
    ///
    /// # Errors
    ///
    /// Returns [`NotAPosition`] when one of them is infinite or not a number.
    pub fn new(xyz: [f32; 3]) -> Result<Self, NotAPosition> {
        if xyz.iter().all(|number| number.is_finite()) {
            Ok(Self(xyz.map(|n| if n == 0.0 { 0.0 } else { n })))
        } else {
            Err(NotAPosition(xyz))
        }
    }

    /// X, Y and Z.
    #[must_use]
    pub const fn xyz(self) -> [f32; 3] {
        self.0
    }

    /// X, Y and Z in whole steps of [`STEP`]. Two machines compare the same steps, so a rule that asks nothing but these
    /// gives the same on both when their positions count as equal.
    pub(crate) fn steps(self) -> [i64; 3] {
        // A step is a power of 2, so the division is exact. The cast stops at the ends of the range.
        #[allow(clippy::cast_possible_truncation)]
        self.0
            .map(|number| (f64::from(number) / f64::from(STEP)).round() as i64)
    }
}

impl HashState for Position {
    fn hash_state(&self, hash: &mut StateHash) {
        for number in self.0 {
            hash.rounded(number, STEP);
        }
    }
}

/// Three numbers that are no [`Position`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NotAPosition(pub [f32; 3]);

impl fmt::Display for NotAPosition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [x, y, z] = self.0;
        write!(
            f,
            "({x}, {y}, {z}) is not a position: X, Y and Z have to be finite numbers"
        )
    }
}

impl std::error::Error for NotAPosition {}

#[cfg(test)]
mod tests {
    use super::*;
    use nvsim_core::Precision;

    #[test]
    fn a_number_that_is_infinite_or_none_is_no_position_on_any_axis() {
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            for axis in 0..3 {
                let mut xyz = [1.0, 2.0, 3.0];
                xyz[axis] = bad;
                assert!(Position::new(xyz).is_err(), "{xyz:?}");
            }
        }
        let largest = [f32::MAX, f32::MIN, f32::MIN_POSITIVE];
        assert_eq!(Position::new(largest).unwrap().xyz(), largest);
        assert_eq!(
            Position::new([0.5, f32::NAN, -f32::INFINITY])
                .unwrap_err()
                .to_string(),
            "(0.5, NaN, -inf) is not a position: X, Y and Z have to be finite numbers"
        );
    }

    #[test]
    fn both_zeros_are_one_position() {
        let zero = Position::new([-0.0, 0.0, -0.0]).unwrap();
        assert_eq!(zero.xyz().map(f32::to_bits), [0; 3]);
    }

    #[test]
    fn positions_with_the_same_steps_are_those_with_the_same_hash_for_two_machines() {
        let of = |x| {
            let position = Position::new([x, 0.0, 0.0]).unwrap();
            let mut hash = StateHash::new(Precision::Rounded);
            hash.put(&position);
            (position.steps()[0], hash.finish())
        };
        let numbers = [
            0.0, 0.031, 0.031_25, 0.093_74, 0.093_75, 4095.97, 4096.0, 2e5,
        ];
        let numbers = numbers.into_iter().chain([f32::MAX, f32::MIN_POSITIVE]);
        let all: Vec<_> = numbers.flat_map(|x| [of(x), of(-x)]).collect();
        for (steps, hash) in &all {
            for (other_steps, other_hash) in &all {
                assert_eq!(
                    steps == other_steps,
                    hash == other_hash,
                    "{steps} {other_steps}"
                );
            }
        }
        assert_eq!(of(-0.031_25).0, -1);
        assert_eq!(of(4095.97).0, 65_536);
    }

    #[test]
    fn a_hash_for_two_machines_passes_over_a_difference_in_the_last_bit() {
        let hash = |xyz, precision| {
            let mut hash = StateHash::new(precision);
            hash.put(&Position::new(xyz).unwrap());
            hash.finish()
        };
        let here = [200_000.0_f32, -7.0, 0.25];
        let (last_bit, a_step) = ([200_000.02_f32, -7.0, 0.25], [200_000.0, -7.0, 0.3125]);
        let (rounded, exact) = (Precision::Rounded, Precision::Exact);
        assert_ne!(here[0].to_bits(), last_bit[0].to_bits());
        assert_eq!(hash(here, rounded), hash(last_bit, rounded));
        assert_ne!(hash(here, exact), hash(last_bit, exact));
        assert_ne!(hash(here, rounded), hash(a_step, rounded));
    }
}
