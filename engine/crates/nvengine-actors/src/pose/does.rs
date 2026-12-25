// SPDX-License-Identifier: GPL-3.0-only

//! What somebody does: one of a few movements, from their rows and from what they did before.
//!
//! Nothing here knows a file, a frame or an entity. The simulation says how a body goes, and this only gives it a name,
//! so nothing here goes back to it. All numbers are choices of this engine and say nothing about the original game.

use std::f32::consts::PI;

use nvengine_world::axes::to_bevy;
use nvsim_actors::Velocity;
use nvsim_actors::rows::person::PersonRow;

use crate::view::View;

/// Between standing and walking, in metres per second, and how far on either side of it nothing changes.
const WALKS_FROM: Border = Border {
    at: 0.15,
    gap: 0.05,
};
/// The same between walking and running. The player walks with 2 metres per second and runs with 5.
const RUNS_FROM: Border = Border { at: 3.5, gap: 0.3 };
/// How far from straight ahead a way may go and still be one ahead, as an angle. It is as far from straight back. Two keys
/// at once go halfway to the side, which is well within it.
const ASIDE_FROM: Border = Border {
    at: PI / 3.0,
    gap: PI / 25.0,
};
/// Somebody who has been without ground for no longer than this, in seconds, goes on with what they did: an edge between
/// two stones is no fall.
const SLIPS: f32 = 0.1;

/// A way over the ground, as seen from the body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Way {
    /// Where the body is turned.
    Ahead,
    /// Backwards.
    Back,
    /// To the left, still turned ahead.
    Left,
    /// To the right, still turned ahead.
    Right,
}

/// What somebody does with their body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Does {
    /// Stands, also while turning.
    Stands,
    /// Walks.
    Walks(Way),
    /// Goes faster than a walk.
    Runs(Way),
    /// Leaves the ground because they wanted to.
    Jumps,
    /// Is in the air: after a jump, or in a fall.
    InAir,
    /// Comes to stand after they were in the air.
    Lands,
}

impl Does {
    /// The way over the ground, for a walk and a run.
    #[must_use]
    pub const fn way(self) -> Option<Way> {
        match self {
            Self::Walks(way) | Self::Runs(way) => Some(way),
            Self::Stands | Self::Jumps | Self::InAir | Self::Lands => None,
        }
    }
}

/// A border that somebody crosses only when they are clearly on the other side.
struct Border {
    at: f32,
    gap: f32,
}

impl Border {
    /// Whether a number is over the border, for somebody who was over it before or was not.
    fn is_over(&self, number: f32, was_over: bool) -> bool {
        let gap = if was_over { -self.gap } else { self.gap };
        number > self.at + gap
    }
}

/// How a body went in one tick, as seen from the body.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Went {
    /// How fast it went to its right, in metres per second.
    pub right: f32,
    /// How fast it went ahead.
    pub ahead: f32,
    /// Whether it stands on something.
    pub on_ground: bool,
    /// Whether it left the ground because the person wanted to.
    pub jumped: bool,
    /// Whether it is in the air and does not move at all, and nothing happens to it. That is so while the world rests, and
    /// else for one tick at most, at the top of a jump straight up.
    pub hangs: bool,
}

impl Went {
    /// How a body went that has this row now. `before` is the one before it.
    pub fn of(before: &PersonRow, now: &PersonRow) -> Self {
        let turned = View::of(now.look).level().rotation();
        let way = turned.inverse() * to_bevy(now.velocity.xyz());
        let jumped = now.happened.since(before.happened).jumps > 0;
        Self {
            right: way.x,
            ahead: -way.z,
            on_ground: now.on_ground,
            jumped,
            hangs: !now.on_ground && !jumped && now.velocity == Velocity::default(),
        }
    }

    /// How fast it went over the ground, whichever way.
    pub fn speed(&self) -> f32 {
        self.right.hypot(self.ahead)
    }
}

/// How long the movements take that end by themselves, in seconds. One that takes no time is left out.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Takes {
    pub jump: f32,
    pub landing: f32,
}

/// What somebody does, and what has to be known of it for the next tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Doing {
    does: Does,
    /// For how long, with the tick in which it began.
    since: f32,
    /// How long nothing has held the body.
    unheld: f32,
}

impl Doing {
    /// What somebody does who has just come into view, or was put elsewhere. They are in the middle of it.
    pub fn first(went: &Went) -> Self {
        let does = if went.on_ground {
            over_ground(Does::Stands, went)
        } else {
            Does::InAir
        };
        Self {
            does,
            since: 0.0,
            unheld: 0.0,
        }
    }

    pub const fn does(&self) -> Does {
        self.does
    }

    /// A tick of so many seconds went by. It gives what begins with it, if anything does. A second jump begins anew.
    pub fn tick(&mut self, went: &Went, takes: Takes, seconds: f32) -> Option<Does> {
        if went.hangs {
            return None;
        }
        self.since += seconds;
        self.unheld = if went.on_ground {
            0.0
        } else {
            self.unheld + seconds
        };
        let does = self.next(went, takes);
        let begins = does != self.does || (does == Does::Jumps && went.jumped);
        if begins {
            self.does = does;
            self.since = seconds;
        }
        begins.then_some(does)
    }

    fn next(&self, went: &Went, takes: Takes) -> Does {
        let was_in_air = matches!(self.does, Does::Jumps | Does::InAir);
        if !went.on_ground {
            if went.jumped && takes.jump > 0.0 {
                return Does::Jumps;
            }
            if self.does == Does::Jumps && self.since <= takes.jump {
                return Does::Jumps;
            }
            if went.jumped || was_in_air || self.unheld > SLIPS {
                return Does::InAir;
            }
        }
        // Who goes on after a jump does not stop to land.
        match over_ground(self.does, went) {
            Does::Stands if was_in_air && takes.landing > 0.0 => Does::Lands,
            Does::Stands if self.does == Does::Lands && self.since <= takes.landing => Does::Lands,
            goes => goes,
        }
    }
}

/// What a speed over the ground is, for somebody who did this before.
fn over_ground(before: Does, went: &Went) -> Does {
    let speed = went.speed();
    if !WALKS_FROM.is_over(speed, before.way().is_some()) {
        return Does::Stands;
    }
    let way = way(before.way(), went);
    if RUNS_FROM.is_over(speed, matches!(before, Does::Runs(_))) {
        Does::Runs(way)
    } else {
        Does::Walks(way)
    }
}

/// Which way somebody goes who went this way before.
fn way(before: Option<Way>, went: &Went) -> Way {
    let from_ahead = went.right.abs().atan2(went.ahead);
    if !ASIDE_FROM.is_over(from_ahead, before.is_some_and(|way| way != Way::Ahead)) {
        Way::Ahead
    } else if !ASIDE_FROM.is_over(PI - from_ahead, before.is_some_and(|way| way != Way::Back)) {
        Way::Back
    } else if went.right < 0.0 {
        Way::Left
    } else {
        Way::Right
    }
}

#[cfg(test)]
mod tests {
    use nvsim_actors::Look;
    use nvsim_world::Position;

    use super::Does::{InAir, Jumps, Lands, Runs, Stands, Walks};
    use super::Way::{Ahead, Back, Left, Right};
    use super::*;

    const TICK: f32 = 1.0 / 60.0;
    const TAKES: Takes = Takes {
        jump: 0.21,
        landing: 0.31,
    };

    /// Goes over the ground with this speed, so many degrees to the right of ahead.
    fn goes(speed: f32, degrees: f32) -> Went {
        let (right, ahead) = degrees.to_radians().sin_cos();
        Went {
            right: right * speed,
            ahead: ahead * speed,
            on_ground: true,
            ..Went::default()
        }
    }

    fn flies(speed: f32) -> Went {
        Went {
            on_ground: false,
            ..goes(speed, 0.0)
        }
    }

    fn jumps(speed: f32) -> Went {
        Went {
            jumped: true,
            ..flies(speed)
        }
    }

    /// Everything that somebody does one after the other who goes like this for so many ticks each.
    fn does(first: Went, ticks: &[(u32, Went)]) -> Vec<Does> {
        let mut doing = Doing::first(&first);
        let mut does = vec![doing.does()];
        for (many, went) in ticks {
            for _ in 0..*many {
                does.extend(doing.tick(went, TAKES, TICK));
                assert_eq!(Some(&doing.does()), does.last());
            }
        }
        does
    }

    #[test]
    fn who_comes_into_view_is_in_the_middle_of_their_movement() {
        for (went, expected) in [
            (goes(0.0, 0.0), Stands),
            (goes(2.0, 0.0), Walks(Ahead)),
            (goes(5.0, 180.0), Runs(Back)),
            (goes(1.0, 90.0), Walks(Right)),
            (goes(5.0, -90.0), Runs(Left)),
            (flies(5.0), InAir),
            // A jump that somebody saw who looked before is not one that begins now.
            (jumps(5.0), InAir),
        ] {
            assert_eq!(does(went, &[]), [expected], "{went:?}");
        }
    }

    #[test]
    fn two_keys_at_once_go_ahead_or_back_whatever_somebody_did_before() {
        for before in [0.0, 45.0, 90.0, 135.0, 180.0, -90.0] {
            for (degrees, expected) in [(45.0, Ahead), (-45.0, Ahead), (135.0, Back)] {
                let does = does(goes(2.0, before), &[(3, goes(2.0, degrees))]);
                assert_eq!(does.last(), Some(&Walks(expected)), "{before} {degrees}");
            }
        }
    }

    #[test]
    fn at_a_border_nobody_changes_to_and_fro() {
        for (before, one, other, expected) in [
            (goes(2.0, 0.0), goes(3.3, 0.0), goes(3.7, 0.0), Walks(Ahead)),
            (goes(5.0, 0.0), goes(3.3, 0.0), goes(3.7, 0.0), Runs(Ahead)),
            (goes(0.0, 0.0), goes(0.12, 0.0), goes(0.19, 0.0), Stands),
            (
                goes(2.0, 0.0),
                goes(0.12, 0.0),
                goes(0.19, 0.0),
                Walks(Ahead),
            ),
            (
                goes(5.0, 0.0),
                goes(5.0, 57.0),
                goes(5.0, 63.0),
                Runs(Ahead),
            ),
            (
                goes(5.0, 90.0),
                goes(5.0, 57.0),
                goes(5.0, 63.0),
                Runs(Right),
            ),
            (
                goes(5.0, 180.0),
                goes(5.0, 117.0),
                goes(5.0, 123.0),
                Runs(Back),
            ),
            (
                goes(5.0, -90.0),
                goes(5.0, -117.0),
                goes(5.0, -123.0),
                Runs(Left),
            ),
        ] {
            let ticks = [(1, one), (1, other)].repeat(20);
            assert_eq!(does(before, &ticks), [expected], "{before:?} {one:?}");
        }
        // What is clearly on the other side counts at once, and back again.
        let walks = goes(2.0, 0.0);
        let there = [(1, goes(5.0, 0.0)), (1, walks), (1, goes(0.0, 0.0))];
        let expected = [Walks(Ahead), Runs(Ahead), Walks(Ahead), Stands];
        assert_eq!(does(walks, &there), expected);
        let sides = does(goes(2.0, 90.0), &[(1, goes(2.0, -90.0))]);
        assert_eq!(sides, [Walks(Right), Walks(Left)]);
    }

    #[test]
    fn a_jump_has_a_beginning_and_a_landing_and_one_in_a_run_goes_on() {
        let stands = goes(0.0, 0.0);
        let hop = [(1, jumps(0.0)), (30, flies(0.0)), (60, stands)];
        assert_eq!(does(stands, &hop), [Stands, Jumps, InAir, Lands, Stands]);
        let run = goes(5.0, 0.0);
        let leap = [(1, jumps(5.0)), (30, flies(5.0)), (60, run)];
        assert_eq!(does(run, &leap), [Runs(Ahead), Jumps, InAir, Runs(Ahead)]);
        // Who walks off during the landing does so at once.
        let off = [(1, jumps(0.0)), (30, flies(0.0)), (3, stands), (9, run)];
        let expected = [Stands, Jumps, InAir, Lands, Runs(Ahead)];
        assert_eq!(does(stands, &off), expected);
    }

    #[test]
    fn a_movement_takes_as_long_as_its_animation_and_is_left_out_without_one() {
        let (stands, up, flies) = (goes(0.0, 0.0), jumps(0.0), flies(0.0));
        let mut doing = Doing::first(&stands);
        assert_eq!(doing.tick(&up, TAKES, TICK), Some(Jumps));
        // How many ticks go by before the next thing begins.
        let mut until = |went, expected| {
            let ticks = std::iter::repeat_with(|| doing.tick(&went, TAKES, TICK));
            let waits = ticks.take(100).take_while(Option::is_none).count();
            assert_eq!(doing.does(), expected);
            waits
        };
        assert_eq!(until(flies, InAir), 11);
        assert_eq!(until(stands, Lands), 0);
        assert_eq!(until(stands, Stands), 17);

        let none = Takes::default();
        assert_eq!(doing.tick(&up, none, TICK), Some(InAir));
        assert_eq!(doing.tick(&stands, none, TICK), Some(Stands));
    }

    #[test]
    fn a_second_jump_in_the_moment_of_landing_begins_anew() {
        let twice = [(1, jumps(0.0)), (3, flies(0.0)), (1, jumps(0.0))];
        assert_eq!(does(goes(0.0, 0.0), &twice), [Stands, Jumps, Jumps]);
    }

    #[test]
    fn an_edge_is_no_fall_and_a_ledge_is_one() {
        let walks = goes(2.0, 0.0);
        let edge = [(5, flies(2.0)), (10, walks)];
        assert_eq!(does(walks, &edge), [Walks(Ahead)]);
        let ledge = [(20, flies(2.0)), (10, goes(0.0, 0.0))];
        assert_eq!(does(walks, &ledge), [Walks(Ahead), InAir, Lands]);
    }

    #[test]
    fn while_the_world_rests_who_walked_stands_and_who_jumped_hangs() {
        let hangs = Went {
            hangs: true,
            ..flies(0.0)
        };
        let mut doing = Doing::first(&goes(0.0, 0.0));
        doing.tick(&jumps(0.0), TAKES, TICK);
        let before = doing;
        for _ in 0..100 {
            assert_eq!(doing.tick(&hangs, TAKES, TICK), None);
        }
        assert_eq!(doing, before);
        let stops = does(goes(2.0, 0.0), &[(100, goes(0.0, 0.0))]);
        assert_eq!(stops, [Walks(Ahead), Stands]);
    }

    #[test]
    fn a_row_says_how_the_body_went_as_seen_from_the_body() {
        let row = |around, velocity, on_ground| {
            let place = Position::new([0.0; 3]).unwrap();
            let mut row = PersonRow::standing(place, Look::level(around));
            (row.velocity, row.on_ground) = (Velocity::new(velocity).unwrap(), on_ground);
            row
        };
        // Turned to the east and going north, which is to the left. 70 units are a metre.
        let mut now = row(16_384, [0.0, 140.0, 700.0], true);
        let went = Went::of(&now, &now);
        assert!((went.right + 2.0).abs() < 1e-3 && went.ahead.abs() < 1e-3);
        assert!((went.speed() - 2.0).abs() < 1e-3);
        assert!(went.on_ground && !went.jumped && !went.hangs);
        let before = now;
        now.happened.jumps = 1;
        assert!(Went::of(&before, &now).jumped);
        // It stands somewhere, falls straight down, and hangs in the air because the world rests.
        for (velocity, on_ground, hangs) in [
            ([0.0; 3], true, false),
            ([0.0, 0.0, -70.0], false, false),
            ([0.0; 3], false, true),
        ] {
            let now = row(0, velocity, on_ground);
            assert_eq!(Went::of(&now, &now).hangs, hangs, "{velocity:?}");
        }
        // Somebody jumps right under a ceiling. The body goes nowhere, and it is a jump all the same.
        let ground = row(0, [0.0; 3], true);
        let mut under = row(0, [0.0; 3], false);
        under.happened.jumps = 1;
        let went = Went::of(&ground, &under);
        assert!(went.jumped && !went.hangs);
    }
}
