// SPDX-License-Identifier: GPL-3.0-only

//! What a person wants to do.

use std::f64::consts::FRAC_PI_2;

use nvsim_core::{HashState, StateHash};

use crate::Look;

/// Where a person wants to walk, and how fast. Every value of both is one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Walk {
    /// The direction as seen from the body, in steps of which a turn has 256: 0 is ahead, 64 to the right, 128 back and
    /// 192 to the left. So a person who walks ahead goes exactly where the body is turned.
    pub direction: u8,
    /// Which part of the full speed: 0 stands, 255 is all of it. What the full speed is, the mover knows.
    pub share: u8,
}

impl Walk {
    /// Nowhere.
    pub const STAND: Self = Self {
        direction: 0,
        share: 0,
    };
}

/// What a person wants in one tick: 7 bytes.
///
/// A player and the game move a person in the same way: both write a wish, and one mover reads it. It is made of whole
/// numbers, because it travels to every machine of a session, and is no bigger than what a player can feel.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Wish {
    /// Where to.
    pub walk: Walk,
    /// How the body shall be turned, and where the person looks.
    pub look: Look,
    /// Whether the person jumps.
    pub jump: bool,
}

impl Wish {
    /// Stands still and looks there.
    #[must_use]
    pub const fn stand(look: Look) -> Self {
        Self {
            walk: Walk::STAND,
            look,
            jump: false,
        }
    }

    /// Where the walk goes along X and Y of the world, with the length 0 for a person who stands and 1 for the full speed.
    /// Rounding can make it longer than 1 by a ten-millionth.
    ///
    /// The bits are the same on every machine. The sine and the cosine of the standard library are not, so they are made
    /// here from a series with nothing but multiplication, division and subtraction.
    #[must_use]
    pub fn over_ground(self) -> [f32; 2] {
        if self.walk.share == 0 {
            return [0.0; 2];
        }
        let turned = u16::from(self.walk.direction) << 8;
        let share = f64::from(self.walk.share) / f64::from(u8::MAX);
        // Adding 0 makes 0 of -0.
        #[allow(clippy::cast_possible_truncation)]
        let along = |part: f64| (part * share) as f32 + 0.0;
        direction(self.look.around().wrapping_add(turned)).map(along)
    }
}

impl HashState for Wish {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.walk.direction);
        hash.put(&self.walk.share);
        hash.put(&self.look);
        hash.put(&self.jump);
    }
}

/// How far along X and Y one goes in the direction of this angle, which counts like [`Look::around`].
fn direction(around: u16) -> [f64; 2] {
    let (quarter, rest) = (around >> 14, around & 0x3fff);
    let angle = f64::from(rest) * (FRAC_PI_2 / 16_384.0);
    let square = angle * angle;
    // The series of Taylor, from the last term to the first: each is the one before it times -x² / (n (n - 1)).
    let (mut sine, mut cosine) = (1.0, 1.0);
    let mut n = 18.0;
    while n > 1.0 {
        cosine = 1.0 - square / (n * (n - 1.0)) * cosine;
        sine = 1.0 - square / (n * (n + 1.0)) * sine;
        n -= 2.0;
    }
    sine *= angle;
    match quarter {
        0 => [sine, cosine],
        1 => [cosine, -sine],
        2 => [-sine, -cosine],
        _ => [-cosine, sine],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvbase_digest::Sha256Hasher;

    fn walks(direction: u8, share: u8, around: u16) -> [f32; 2] {
        let walk = Walk { direction, share };
        let look = Look::level(around);
        let jump = false;
        Wish { walk, look, jump }.over_ground()
    }

    #[test]
    fn a_walk_goes_where_the_body_is_turned() {
        let cases = [
            // Ahead, turned along +Y, +X, -Y and -X.
            ((0, 0), [0.0, 1.0]),
            ((0, 16_384), [1.0, 0.0]),
            ((0, 32_768), [0.0, -1.0]),
            ((0, 49_152), [-1.0, 0.0]),
            // To the right and to the left of +Y, and back from +X.
            ((64, 0), [1.0, 0.0]),
            ((192, 0), [-1.0, 0.0]),
            ((128, 16_384), [-1.0, 0.0]),
        ];
        for ((direction, around), expected) in cases {
            let walk = walks(direction, 255, around);
            assert_eq!(walk.map(f32::to_bits), expected.map(f32::to_bits));
        }
        assert_eq!(walks(77, 0, 1234).map(f32::to_bits), [0; 2]);
        assert_eq!(walks(0, 51, 16_384)[0].to_bits(), 0.2_f32.to_bits());
    }

    #[test]
    fn every_direction_is_right_and_no_longer_than_one() {
        for around in 0..=u16::MAX {
            let [x, y] = walks(0, 255, around);
            let angle = f64::from(around) * (4.0 * FRAC_PI_2 / 65_536.0);
            let away = (f64::from(x) - angle.sin()).abs() + (f64::from(y) - angle.cos()).abs();
            assert!(away < 1e-7, "{around}: {x}, {y}");
            assert!(x * x + y * y <= 1.0 + f32::EPSILON, "{around}");
        }
    }

    /// Worked out a second time with a program in another language.
    const DIGEST: &str = "2bdc8fc6bd9a9de5189104310554b6612159cb039a84ae16b9e06d4e3b14582a";

    /// The merge queue runs this on macOS and Windows too.
    #[test]
    fn every_direction_has_the_same_bits_on_every_system() {
        let mut hash = Sha256Hasher::new();
        for around in 0..=u16::MAX {
            for number in walks(37, 200, around) {
                hash.update(&number.to_bits().to_le_bytes());
            }
        }
        assert_eq!(hash.finish().to_string(), DIGEST);
    }
}
