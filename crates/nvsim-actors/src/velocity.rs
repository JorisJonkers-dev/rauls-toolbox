// SPDX-License-Identifier: GPL-3.0-only

//! How fast a body moves.

use std::fmt;

/// How fast a body moves along X, Y and Z, in units of the plugin file in a second.
///
/// It exists so that a speed that is no number is refused where a row is made, and a picture never gets one.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Velocity([f32; 3]);

impl Velocity {
    /// A velocity along X, Y and Z.
    ///
    /// # Errors
    ///
    /// Returns [`NotAVelocity`] when one of them is infinite or not a number.
    pub fn new(xyz: [f32; 3]) -> Result<Self, NotAVelocity> {
        if xyz.iter().all(|number| number.is_finite()) {
            Ok(Self(xyz))
        } else {
            Err(NotAVelocity(xyz))
        }
    }

    /// Along X, Y and Z.
    #[must_use]
    pub const fn xyz(self) -> [f32; 3] {
        self.0
    }

    /// How fast it goes over the ground, whichever way: 0 or more and finite, without what goes up or down.
    #[must_use]
    pub fn over_ground(self) -> f32 {
        let [x, y, _] = self.0.map(f64::from);
        #[allow(clippy::cast_possible_truncation)]
        let speed = (x * x + y * y).sqrt() as f32;
        speed.min(f32::MAX)
    }
}

/// Three numbers that are no [`Velocity`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NotAVelocity(pub [f32; 3]);

impl fmt::Display for NotAVelocity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [x, y, z] = self.0;
        write!(
            f,
            "({x}, {y}, {z}) is not a velocity: X, Y and Z have to be finite numbers"
        )
    }
}

impl std::error::Error for NotAVelocity {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_that_is_infinite_or_none_is_no_velocity_on_any_axis() {
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            for axis in 0..3 {
                let mut xyz = [1.0, 2.0, 3.0];
                xyz[axis] = bad;
                let refused = Velocity::new(xyz).unwrap_err().to_string();
                assert!(refused.contains("is not a velocity"), "{refused}");
            }
        }
    }

    #[test]
    fn the_speed_over_the_ground_leaves_out_the_fall() {
        let falls = Velocity::new([-3.0, 4.0, -900.0]).unwrap();
        assert_eq!(falls.over_ground().to_bits(), 5.0_f32.to_bits());
    }

    #[test]
    fn the_speed_over_the_ground_is_finite_like_its_parts() {
        let speed = |x, y| Velocity::new([x, y, 0.0]).unwrap().over_ground();
        assert!((speed(3e30, 4e30) / 5e30 - 1.0).abs() < 1e-6);
        assert_eq!(speed(f32::MAX, f32::MIN).to_bits(), f32::MAX.to_bits());
    }
}
