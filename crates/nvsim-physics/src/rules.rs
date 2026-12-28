// SPDX-License-Identifier: GPL-3.0-only

//! [`Rules`]: the numbers of a body.

/// The numbers by which a body moves, in units of a plugin file and in seconds. 70 units are a metre: `[documented]`,
/// claim C3 of `specs/records/placed-reference.md`.
///
/// No public page gives them for the original game, so every number here is a choice of this engine and a
/// `[hypothesis]`. The README names the observation that each waits for. Every machine of a session needs the same ones.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rules {
    /// How tall a body is. More than twice the [`Rules::radius`].
    pub height: f32,
    /// Half of how wide it is.
    pub radius: f32,
    /// How far it walks in a second at full speed, seen from above. A slope does not change it.
    pub speed: f32,
    /// How high it jumps.
    pub jump: f32,
    /// By how much a fall gets faster in a second.
    pub pull: f32,
    /// How fast a body is at most, in a fall or thrown.
    pub fastest: f32,
    /// The highest step that it walks up and down without a jump.
    pub step: f32,
    /// The steepest slope on which it stands, as the way up for one unit of the way forward: 1.0 is half a right angle.
    pub slope: f32,
    /// By how much it can change its speed in a second while nothing is under it.
    pub steering: f32,
    /// How many times as hard a hit pushes a limp body as its number says. At 1.0 that is physics: whoever is hit gets the
    /// push of what hit them and nothing more. The original games throw people further, as many say, but no page that was read
    /// gives a number: the request is `specs/observations/push-of-a-death.md`.
    pub pushes: f32,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            // 1.83 metres, and half a metre wide.
            height: 128.0,
            radius: 18.0,
            // 5 metres in a second.
            speed: 350.0,
            // 1 metre.
            jump: 70.0,
            // That of the Earth.
            pull: 686.7,
            // 50 metres in a second.
            fastest: 3500.0,
            // 40 centimetres.
            step: 28.0,
            // 50 degrees.
            slope: 1.2,
            steering: 700.0,
            pushes: 1.0,
        }
    }
}

impl Rules {
    /// How far a direction has to point upwards, from 0 to 1, so that what faces there can be stood on.
    pub(crate) fn flat(&self) -> f32 {
        1.0 / (1.0 + self.slope * self.slope).sqrt()
    }

    /// The speed upwards at the start of a jump.
    pub(crate) fn jump_speed(&self) -> f32 {
        (2.0 * self.pull * self.jump).sqrt()
    }
}
