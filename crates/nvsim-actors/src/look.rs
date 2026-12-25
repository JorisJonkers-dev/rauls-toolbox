// SPDX-License-Identifier: GPL-3.0-only

//! How a body is turned and where it looks.

use std::f32::consts::TAU;
use std::fmt;

use nvsim_core::{HashState, StateHash};
use nvsim_save::{SaveError, SectionReader, SectionWriter};

/// How much of a turn one step is, in radians.
const STEP: f32 = TAU / 65_536.0;

/// How a body is turned and how far it looks up, in steps of which a whole turn has 65,536.
///
/// It exists so that an angle is a whole number: it is small to send, it is the same on every machine, and every value of
/// `around` is an angle. A step is 45/8192 of a degree, about a hundred and eightieth, which is less than one point of a
/// screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Look {
    around: u16,
    up: i16,
}

impl Look {
    /// How far up is straight up: a quarter of a turn. Straight down is the same below zero.
    pub const STRAIGHT_UP: i16 = 16_384;

    /// This many steps around and up.
    ///
    /// # Errors
    ///
    /// Returns [`NotALook`] when `up` is more than straight up or less than straight down.
    pub const fn new(around: u16, up: i16) -> Result<Self, NotALook> {
        if up >= -Self::STRAIGHT_UP && up <= Self::STRAIGHT_UP {
            Ok(Self { around, up })
        } else {
            Err(NotALook { up })
        }
    }

    /// Turned like this, and looking ahead.
    #[must_use]
    pub const fn level(around: u16) -> Self {
        Self { around, up: 0 }
    }

    /// How the body is turned: 0 is along +Y, and it grows clockwise as seen from above, so a quarter of a turn is along
    /// +X. That is how the angle about Z of a placed reference counts: `[documented]`, claim C6 of
    /// `specs/records/placed-reference.md`.
    ///
    /// Behind the last step comes 0 again. So what lies between two of them is the shorter way:
    /// `to.wrapping_sub(from)`, read as an `i16`.
    #[must_use]
    pub const fn around(self) -> u16 {
        self.around
    }

    /// How far it looks up, from straight down at -16,384 to straight up at 16,384. The level is 0. The angle about X of a
    /// placed reference has the other sign: `[documented]`, claim C7 of `specs/records/placed-reference.md`.
    #[must_use]
    pub const fn up(self) -> i16 {
        self.up
    }

    /// Around as `u16`, and up as the two bytes of an `i16`.
    pub(crate) fn write(self, out: &mut SectionWriter) {
        out.u16(self.around);
        out.u16(self.up.cast_unsigned());
    }

    pub(crate) fn read(input: &mut SectionReader<'_>) -> Result<Self, SaveError> {
        let (around, up) = (input.u16()?, input.u16()?.cast_signed());
        Self::new(around, up).map_err(|error| input.wrong(error.to_string()))
    }

    /// [`Look::around`] in radians, from 0 to a whole turn: about the upright axis, clockwise as seen from above. Where Z
    /// points up and a positive turn is the other way round, as in most mathematics, it is the negative of this.
    #[must_use]
    pub fn around_radians(self) -> f32 {
        f32::from(self.around) * STEP
    }

    /// [`Look::up`] in radians, from a quarter of a turn down to a quarter up: about the axis that goes through the body from
    /// left to right. A positive number looks up.
    #[must_use]
    pub fn up_radians(self) -> f32 {
        f32::from(self.up) * STEP
    }
}

impl HashState for Look {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.around);
        hash.put(&self.up);
    }
}

/// An angle that is steeper than straight up or down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotALook {
    /// How far up it was.
    pub up: i16,
}

impl fmt::Display for NotALook {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (up, most) = (self.up, Look::STRAIGHT_UP);
        write!(
            f,
            "nobody looks {up} steps up: straight up is {most}, and straight down is -{most}"
        )
    }
}

impl std::error::Error for NotALook {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{FRAC_PI_2, PI};

    #[test]
    fn nobody_looks_further_up_than_straight_up() {
        for up in [-16_384, -1, 0, 16_384] {
            assert_eq!(Look::new(7, up).unwrap().up(), up);
        }
        for up in [i16::MIN, -16_385, 16_385, i16::MAX] {
            assert_eq!(Look::new(7, up), Err(NotALook { up }));
        }
        assert_eq!(
            NotALook { up: 20_000 }.to_string(),
            "nobody looks 20000 steps up: straight up is 16384, and straight down is -16384"
        );
    }

    #[test]
    fn a_whole_turn_has_65536_steps() {
        let look = |around, up| Look::new(around, up).unwrap();
        for (look, around, up) in [
            (look(0, 0), 0.0, 0.0),
            (look(16_384, -16_384), FRAC_PI_2, -FRAC_PI_2),
            (look(32_768, 16_384), PI, FRAC_PI_2),
        ] {
            let (shown_around, shown_up) = (look.around_radians(), look.up_radians());
            assert_eq!(
                [shown_around, shown_up].map(f32::to_bits),
                [around, up].map(f32::to_bits)
            );
        }
        let step = f64::from(look(1, 0).around_radians()).to_degrees();
        assert!((step - 45.0 / 8192.0).abs() < 1e-9, "{step}");
    }
}
