// SPDX-License-Identifier: GPL-3.0-only

//! How a sound gets quieter with the distance. This is the only place that knows the rule.

/// How loud a sound is at a distance.
///
/// Up to `near` it is as loud as at its place, and from `far` on nobody hears it. Between the two the
/// loudness goes along `curve`, five points at equal steps with straight lines between them.
///
/// `specs/records/sound.md` says what of this is known about the game: that a sound has the two
/// distances and five points is `[documented]`, and how they work together is a `[hypothesis]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Falloff {
    /// Up to this distance nothing is taken off.
    pub near: f32,
    /// From this distance on there is silence.
    pub far: f32,
    /// The loudness at `near`, at a quarter of the way, half of it, three quarters and just before
    /// `far`, each from 0 to 1.
    pub curve: [f32; 5],
}

/// The curve of a sound that says nothing: a straight line down to silence.
pub const STRAIGHT: [f32; 5] = [1.0, 0.75, 0.5, 0.25, 0.0];

impl Default for Falloff {
    /// Heard for 100 metres, along a straight line. It is for a request that names no distances, and
    /// says nothing about a game.
    fn default() -> Self {
        Self {
            near: 1.0,
            far: 100.0,
            curve: STRAIGHT,
        }
    }
}

impl Falloff {
    /// How much of the loudness is left at this distance, from 0 to 1. Distances that make no sense,
    /// such as a `far` below `near`, give silence behind `near`.
    #[must_use]
    pub fn at(&self, distance: f32) -> f32 {
        if distance <= self.near {
            return 1.0;
        }
        let way = (distance - self.near) / (self.far - self.near);
        // This is false for what is no number, too.
        if !(0.0..1.0).contains(&way) {
            return 0.0;
        }
        let steps = way * 4.0;
        let mut left = self.curve[0];
        for (line, start) in self.curve.windows(2).zip([0.0, 1.0, 2.0, 3.0]) {
            if steps >= start {
                left = line[0] + (line[1] - line[0]) * (steps - start);
            }
        }
        if left.is_nan() {
            0.0
        } else {
            left.clamp(0.0, 1.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(falloff: Falloff, distances: &[f32]) -> Vec<f32> {
        distances.iter().map(|at| falloff.at(*at)).collect()
    }

    #[test]
    fn a_straight_line_goes_from_all_at_near_to_nothing_at_far() {
        let falloff = Falloff {
            near: 10.0,
            far: 50.0,
            curve: STRAIGHT,
        };
        let distances = [0.0, 10.0, 15.0, 20.0, 30.0, 45.0, 50.0, 1e9];
        let left = [1.0, 1.0, 0.875, 0.75, 0.5, 0.125, 0.0, 0.0];
        assert_eq!(all(falloff, &distances), left);
    }

    #[test]
    fn the_five_points_stand_at_equal_steps() {
        let falloff = Falloff {
            near: 0.0,
            far: 4.0,
            curve: [1.0, 0.5, 0.25, 0.25, 0.125],
        };
        let left = [0.75, 0.5, 0.375, 0.25, 0.25, 0.1875];
        assert_eq!(all(falloff, &[0.5, 1.0, 1.5, 2.0, 3.0, 3.5]), left);
    }

    #[test]
    fn numbers_that_make_no_sense_give_silence_and_never_more_than_all() {
        let nan = f32::NAN;
        for (near, far, curve) in [
            (5.0, 5.0, STRAIGHT),
            (5.0, 1.0, STRAIGHT),
            (5.0, nan, STRAIGHT),
            (nan, 10.0, STRAIGHT),
            (0.0, f32::INFINITY, [nan; 5]),
            (0.0, 10.0, [-3.0; 5]),
        ] {
            let falloff = Falloff { near, far, curve };
            assert_eq!(falloff.at(6.0), 0.0, "{falloff:?}");
            assert_eq!(falloff.at(nan), 0.0, "{falloff:?}");
        }
        let loud = Falloff {
            near: 0.0,
            far: 10.0,
            curve: [900.0; 5],
        };
        assert_eq!(loud.at(5.0), 1.0);
    }
}
