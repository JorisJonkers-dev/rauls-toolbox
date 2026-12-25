// SPDX-License-Identifier: GPL-3.0-only

//! From a place to walk to, to the wish of a person.

use nvsim_actors::{Look, Walk, Wish};

use crate::lines::Point;
use crate::numbers::{TURN_IN_A_TICK, WALK};

/// What a person wants who is here, looks this way, and walks to `to`. He turns there at his own speed and walks straight
/// to it all the while, so nobody goes in a bow around a corner.
pub fn steer(at: Point, look: u16, to: Point) -> Wish {
    let ahead = heading(to[0] - at[0], to[1] - at[1]);
    let look = turned_to(look, ahead);
    // The walk counts from where he looks, in 256 steps. The nearest is wanted.
    let [direction, _] = ahead.wrapping_sub(look).wrapping_add(0x80).to_be_bytes();
    Wish {
        walk: Walk {
            direction,
            share: WALK,
        },
        ..Wish::stand(Look::level(look))
    }
}

/// Where somebody looks after a tick in which he turns from `look` to `to`, the shorter way round.
pub fn turned_to(look: u16, to: u16) -> u16 {
    let missing = to.wrapping_sub(look).cast_signed();
    let most = TURN_IN_A_TICK.cast_signed();
    look.wrapping_add_signed(missing.clamp(-most, most))
}

/// Which way this is as seen from above: clockwise from +Y, in steps of which a whole turn has 65,536. The arc tangent of
/// the standard library may differ from system to system, so this one is made of the four rules and `√`.
fn heading(x: f64, y: f64) -> u16 {
    let (low, high) = (x.abs().min(y.abs()), x.abs().max(y.abs()));
    if high == 0.0 || !high.is_finite() {
        return 0;
    }
    // Half of an angle twice over: then it is so small that five parts of the row are enough.
    let half = |tangent: f64| tangent / (1.0 + (1.0 + tangent * tangent).sqrt());
    let small = half(half(low / high));
    let square = small * small;
    let row = [1.0 / 9.0, -1.0 / 7.0, 1.0 / 5.0, -1.0 / 3.0, 1.0];
    let angle = small * row.iter().fold(0.0, |sum, part| sum * square + part);
    let steps = angle * 4.0 * 65_536.0 / std::f64::consts::TAU;
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is between 0 and an eighth of a turn"
    )]
    let steps = steps.round() as u16;
    // From the nearer axis to the right quarter.
    let quarter = 0x4000_u16;
    let from_y = if x.abs() > y.abs() {
        quarter - steps
    } else {
        steps
    };
    match (x < 0.0, y < 0.0) {
        (false, false) => from_y,
        (false, true) => 0x8000 - from_y,
        (true, true) => 0x8000 + from_y,
        (true, false) => from_y.wrapping_neg(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heading_counts_clockwise_from_the_north() {
        let axes = [
            (0.0, 5.0),
            (5.0, 5.0),
            (3.0, 0.0),
            (0.0, -2.0),
            (-7.0, 0.0),
            (-1.0, 1.0),
        ];
        let expected = [0, 0x2000, 0x4000, 0x8000, 0xc000, 0xe000];
        assert_eq!(axes.map(|(x, y)| heading(x, y)), expected);
        assert_eq!([heading(0.0, 0.0), heading(f64::INFINITY, 1.0)], [0, 0]);
        for step in 0..360_u16 {
            let (sin, cos) = f64::from(step).to_radians().sin_cos();
            let steps = f64::from(heading(sin * 90.0, cos * 90.0));
            let right = f64::from(step) * 65_536.0 / 360.0;
            assert!(
                (steps - right).abs() < 0.51,
                "{step}: {steps} is not {right}"
            );
        }
    }

    #[test]
    fn a_person_turns_the_shorter_way_and_no_further_than_he_has_to() {
        let most = TURN_IN_A_TICK;
        assert_eq!(turned_to(0, 0x4000), most);
        assert_eq!(turned_to(0, 0xc000), 0_u16.wrapping_sub(most));
        assert_eq!(turned_to(0xfff0, 0x10), 0x10);
        assert_eq!(turned_to(0x10, 0xfff0), 0xfff0);
        assert_eq!(
            turned_to(0, 0x8000).wrapping_add(most),
            0,
            "half a turn has an end too"
        );
    }

    #[test]
    fn a_person_goes_straight_there_also_while_he_turns() {
        let (from, to) = ([10.0, 10.0, 0.0], [110.0, 10.0, 50.0]);
        let mut look = 0;
        let mut ticks = 0;
        while look != 0x4000 {
            let wish = steer(from, look, to);
            assert_eq!(wish.walk.share, WALK);
            let [east, north] = wish.over_ground();
            assert!(
                east > 0.0 && (north / east).abs() < 0.02,
                "{look}: {east} {north}"
            );
            look = wish.look.around();
            ticks += 1;
        }
        assert_eq!(steer(from, look, to).walk.direction, 0);
        assert_eq!(ticks, 0x4000_u16.div_ceil(TURN_IN_A_TICK));
    }
}
