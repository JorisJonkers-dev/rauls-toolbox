// SPDX-License-Identifier: GPL-3.0-only

//! How much of the grass is drawn from afar.
//!
//! The graphics card makes each plant smaller by its rank, by the rule in `stand.wesl`. Here is the same rule, so that no more
//! plants are sent to it than can be seen.

use crate::stand::PATCH;

/// Up to this share of its distance all grass is there.
const FULL: f32 = 0.2;
/// The ranks that are getting smaller at one time.
const SOFT: f32 = 0.15;

/// A mesh has so many copies of a shape. The smallest one that is enough is drawn.
pub const COPIES: [usize; 5] = [PATCH / 16, PATCH / 8, PATCH / 4, PATCH / 2, PATCH];

/// Which of [`COPIES`] is enough for a patch with so many plants, whose nearest part is so far away. Nothing when none of them is
/// seen.
pub fn enough(plants: usize, away: f32, distance: f32) -> Option<usize> {
    let far = ((away / distance.max(0.001) - FULL) / (1.0 - FULL)).clamp(0.0, 1.0);
    let left = (1.0 - far) * (1.0 - far);
    // A plant whose rank is higher than this has no size any more.
    let highest = left * (1.0 + SOFT);
    if highest <= 0.0 || plants == 0 {
        return None;
    }
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a patch has few plants"
    )]
    let count = (plants as f32 * highest).ceil() as usize;
    let count = count.min(plants);
    Some(COPIES.partition_point(|copies| *copies < count))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grass_gets_thinner_step_by_step_and_ends_at_its_distance() {
        let at = |away: f32| enough(PATCH, away, 100.0);
        assert_eq!((at(0.0), at(20.0)), (Some(4), Some(4)));
        assert_eq!((at(100.0), at(250.0)), (None, None));
        let steps: Vec<_> = (0..100_u8).map(|away| at(away.into()).unwrap()).collect();
        assert!(steps.is_sorted_by(|near, far| near >= far));
        assert_eq!(steps[99], 0);
    }

    #[test]
    fn no_plant_that_has_a_size_is_left_out() {
        for (plants, away) in [
            (PATCH, 47.0),
            (PATCH, 80.0),
            (37, 33.0),
            (3, 99.0),
            (1, 0.0),
        ] {
            let copies = COPIES[enough(plants, away, 100.0).unwrap()];
            let far = (away / 100.0 - FULL) / (1.0 - FULL);
            let left = (1.0 - far.max(0.0)).powi(2);
            for n in copies..plants {
                #[expect(clippy::cast_precision_loss, reason = "a patch has few plants")]
                let rank = (n as f32 + 0.5) / plants as f32;
                assert!(left * (1.0 + SOFT) <= rank, "{n} of {plants} at {away}");
            }
        }
    }

    #[test]
    fn without_a_distance_nothing_is_drawn_and_trees_are_seen_from_everywhere() {
        assert_eq!(enough(PATCH, 0.5, 0.0), None);
        assert_eq!(enough(0, 0.0, 100.0), None);
        assert_eq!(enough(PATCH, 5000.0, f32::INFINITY), Some(4));
    }
}
