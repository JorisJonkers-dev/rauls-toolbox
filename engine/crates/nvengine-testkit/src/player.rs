// SPDX-License-Identifier: GPL-3.0-only

//! Somebody who does what a list says.

use bevy::math::Vec3;
use nvengine_world::axes::to_plugin;
use nvsim_actors::{Look, Walk, Wish};
use nvsim_world::Position;

use crate::places::{EYES, Stand};

/// How many units of a plugin a metre has here.
const METRE: f64 = 70.0;

/// A list of what somebody does, one thing after the other. It gives one [`Wish`] for each tick.
///
/// The wish follows from the list, the tick and where the body is, and from nothing else, with the same bits on every
/// system. So a list goes the same way in a replay and on another machine when the body does, and a test can save a game
/// in the middle, load it and go on. For that everything in the list has its number of ticks.
///
/// ```
/// use nvengine_testkit::ScriptedPlayer;
/// use nvengine_testkit::places::{Place, Yard};
/// use nvsim_world::Position;
///
/// let stand = &Yard.stands()[0];
/// let player = ScriptedPlayer::at(stand)
///     .walks_to(stand.feet + bevy::math::Vec3::X * 2.0, 120)
///     .jumps()
///     .waits(60);
/// let feet = Position::new([0.0, -420.0, 0.0]).unwrap();
/// assert_eq!(player.wish(0, feet).walk.share, 255);
/// assert!(player.wish(120, feet).jump);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct ScriptedPlayer {
    starts: Vec3,
    look: Look,
    /// What to do, and for how many ticks.
    list: Vec<(Act, u64)>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Act {
    WalkTo(Vec3),
    LookAt(Vec3),
    Wait,
    Jump,
}

impl ScriptedPlayer {
    /// How near somebody walks to a place, in metres. There they stand still.
    pub const NEAR: f32 = 0.05;

    /// Somebody who stands there and has nothing to do.
    #[must_use]
    pub fn at(stand: &Stand) -> Self {
        Self {
            starts: stand.feet,
            look: stand.look,
            list: Vec::new(),
        }
    }

    /// Runs straight to this place, for so many ticks. Who is there early stands still, and who is not there in time goes
    /// on with the list all the same: a test that wants to know compares the place with [`NEAR`](Self::NEAR). They look
    /// along the way from the last place of the list to this one. How high the place is does not matter.
    ///
    /// They are slower over the last half metre, so a body that makes less than that in one tick does not run past the place.
    #[must_use]
    pub fn walks_to(self, place: Vec3, ticks: u64) -> Self {
        self.then(Act::WalkTo(place), ticks)
    }

    /// Stands and looks at this point, for so many ticks. They go on looking at it until they walk again.
    #[must_use]
    pub fn looks_at(self, point: Vec3, ticks: u64) -> Self {
        self.then(Act::LookAt(point), ticks)
    }

    /// Stands still for so many ticks.
    #[must_use]
    pub fn waits(self, ticks: u64) -> Self {
        self.then(Act::Wait, ticks)
    }

    /// Jumps, which takes one tick. In that tick they begin with what comes next in the list, so whoever walks then jumps
    /// that way.
    #[must_use]
    pub fn jumps(self) -> Self {
        self.then(Act::Jump, 1)
    }

    fn then(mut self, act: Act, ticks: u64) -> Self {
        self.list.push((act, ticks));
        self
    }

    /// How many ticks the list takes.
    #[must_use]
    pub fn ticks(&self) -> u64 {
        self.list.iter().map(|(_, ticks)| ticks).sum()
    }

    /// What they want in a tick, which is 0 for the first one of the list, with their feet at this place. After the last
    /// one they stand still.
    #[must_use]
    pub fn wish(&self, tick: u64, feet: Position) -> Wish {
        let mut ends = 0;
        let now = self.list.iter().position(|(_, ticks)| {
            ends = u64::saturating_add(ends, *ticks);
            tick < ends
        });
        let rest = now.map_or(&[][..], |now| &self.list[now..]);
        let jump = matches!(rest, [(Act::Jump, _), ..]);
        // A jump begins with what comes after it.
        let jumps = rest.iter().take_while(|(act, _)| *act == Act::Jump);
        let act = rest.get(jumps.count()).map(|(act, _)| *act);
        let done = &self.list[..self.list.len() - rest.len()];
        let before = done.iter().map(|(act, _)| *act);
        let look = self.look(before.chain(act), feet);
        let walk = match act {
            Some(Act::WalkTo(place)) => walk(feet, place, look),
            _ => Walk::STAND,
        };
        Wish { walk, look, jump }
    }

    /// Where they look who did all of this, the last thing for now.
    fn look(&self, acts: impl Iterator<Item = Act>, feet: Position) -> Look {
        let (mut look, mut stood) = (self.look, self.starts);
        for act in acts {
            match act {
                Act::WalkTo(place) => {
                    let [east, north, _] = way(to_plugin(stood), to_plugin(place));
                    if east.abs() + north.abs() > 0.0 {
                        look = Look::level(angle(east, north));
                    }
                    stood = place;
                }
                Act::LookAt(point) => {
                    let [east, north, up] = way(feet.xyz(), to_plugin(point));
                    let up = up - f64::from(EYES) * METRE;
                    let flat = (east * east + north * north).sqrt();
                    // A point in their own eyes is on no side.
                    if flat.max(up.abs()) < f64::from(Self::NEAR) * METRE {
                        continue;
                    }
                    // What is right above or below them turns nobody.
                    let around = if flat > 0.0 {
                        angle(east, north)
                    } else {
                        look.around()
                    };
                    let up = angle(up, flat).cast_signed();
                    look = Look::new(around, up).expect("nothing is further up");
                }
                Act::Wait | Act::Jump => {}
            }
        }
        look
    }
}

/// The walk from the feet to a place, for a body that is turned like this.
fn walk(feet: Position, place: Vec3, look: Look) -> Walk {
    let [east, north, _] = way(feet.xyz(), to_plugin(place));
    let far = (east * east + north * north).sqrt() / METRE;
    if far < f64::from(ScriptedPlayer::NEAR) {
        return Walk::STAND;
    }
    // The nearest of the 256 directions.
    let aside = angle(east, north).wrapping_sub(look.around());
    let [direction, _] = aside.wrapping_add(128).to_be_bytes();
    // The last half metre is slower, so that nobody walks past the place.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is from 25 to 255"
    )]
    let share = ((far * 2.0).min(1.0) * 255.0) as u8;
    Walk { direction, share }
}

/// The way between two places of a plugin.
fn way(from: [f32; 3], to: [f32; 3]) -> [f64; 3] {
    [0, 1, 2].map(|axis| f64::from(to[axis]) - f64::from(from[axis]))
}

/// The angle of a way over the ground, in the steps of [`Look::around`], or 0 for no way at all.
///
/// The arc tangent of the standard library has other last bits on each system. So this looks for the last step that is not
/// beyond the way, among the directions in which a body walks: [`Wish::over_ground`] gives those with the same bits
/// everywhere.
fn angle(east: f64, north: f64) -> u16 {
    let quarter: u16 = if east >= 0.0 && north > 0.0 {
        0
    } else if east > 0.0 {
        1
    } else if north < 0.0 {
        2
    } else if east < 0.0 {
        3
    } else {
        return 0;
    };
    (0..14).rev().fold(quarter << 14, |found, bit| {
        let further = found | 1 << bit;
        let ahead = Walk {
            direction: 0,
            share: u8::MAX,
        };
        let look = Look::level(further);
        let ahead = Wish {
            walk: ahead,
            ..Wish::stand(look)
        };
        let [x, y] = ahead.over_ground().map(f64::from);
        // Above 0 when the way lies to the left of this step.
        if x * north - y * east > 0.0 {
            found
        } else {
            further
        }
    })
}

#[cfg(test)]
mod tests {
    use nvsim_core::{Precision, StateHash};

    use super::*;
    use crate::places::{Hills, Place};

    /// How far somebody at full speed gets in a tick here, in units of a plugin. It is made up.
    const SPEED: f32 = 5.0;

    fn stand() -> Stand {
        Stand {
            feet: Vec3::new(3.0, 1.0, -2.0),
            look: Look::level(1000),
            sees: Vec::new(),
        }
    }

    fn feet(place: Vec3) -> Position {
        Position::new(to_plugin(place)).unwrap()
    }

    /// Every wish of the list and one more, and where the body is after each, for a body that goes where it is told to.
    fn walked(player: &ScriptedPlayer) -> Vec<(Wish, Position)> {
        let mut at = feet(player.starts);
        let ticks = 0..=player.ticks();
        let walked = ticks.map(|tick| {
            let wish = player.wish(tick, at);
            let [x, y, z] = at.xyz();
            let [east, north] = wish.over_ground();
            at = Position::new([x + east * SPEED, y + north * SPEED, z]).unwrap();
            (wish, at)
        });
        walked.collect()
    }

    fn away(at: Position, place: Vec3) -> f32 {
        let [x, y, _] = at.xyz();
        let [east, north, _] = to_plugin(place);
        (x - east).hypot(y - north) / 70.0
    }

    #[test]
    fn they_walk_to_each_place_and_stand_there_when_they_are_early() {
        let corners = [
            Vec3::new(9.0, 7.0, -2.0),
            Vec3::new(9.0, 0.0, 6.0),
            Vec3::new(-4.0, 0.0, 6.5),
            stand().feet,
        ];
        let start = ScriptedPlayer::at(&stand());
        let player = corners
            .into_iter()
            .fold(start, |player, corner| player.walks_to(corner, 300));
        let walked = walked(&player);
        for (number, corner) in corners.into_iter().enumerate() {
            let leg = &walked[number * 300..][..300];
            let (last, at) = leg[299];
            assert!(away(at, corner) < ScriptedPlayer::NEAR, "{at:?} {corner}");
            assert_eq!(last.walk, Walk::STAND);
            // They were on their way without a break, and looked along it.
            let ways = leg.iter().map(|(wish, _)| *wish);
            let stood = ways.clone().position(|wish| wish.walk == Walk::STAND);
            assert!(ways.clone().skip(stood.unwrap()).all(|wish| wish == last));
            assert!(ways.clone().all(|wish| wish.look == last.look));
            let start = ways.clone().next().unwrap();
            assert_eq!(start.walk.share, 255);
        }
        let sides = [0, 300, 600].map(|tick| walked[tick].0.look);
        // East, south, and nearly west.
        assert_eq!(sides[..2], [16_384, 32_768].map(Look::level));
        assert!((48_000..49_152).contains(&sides[2].around()), "{sides:?}");
    }

    #[test]
    fn whoever_was_pushed_aside_goes_straight_to_the_place_and_looks_as_before() {
        let there = stand().feet + Vec3::X * 10.0;
        let player = ScriptedPlayer::at(&stand()).walks_to(there, 100);
        // Ahead is the east. The place is to the left, to the right, or behind.
        for (aside, direction) in [
            (Vec3::new(9.0, 0.0, 1.0), 224),
            (Vec3::new(9.0, 0.0, -1.0), 32),
            (Vec3::new(11.0, 0.0, 0.0), 128),
        ] {
            let wish = player.wish(50, feet(stand().feet + aside));
            assert_eq!(wish.look, Look::level(16_384));
            assert_eq!(wish.walk.direction, direction, "{aside}");
        }
    }

    #[test]
    fn who_is_late_goes_on_with_the_list() {
        let there = stand().feet + Vec3::X * 100.0;
        let player = ScriptedPlayer::at(&stand()).walks_to(there, 10).waits(5);
        let walked = walked(&player);
        assert!(walked[..10].iter().all(|(wish, _)| wish.walk.share == 255));
        let stands = Wish::stand(Look::level(16_384));
        assert!(walked[10..].iter().all(|(wish, _)| *wish == stands));
        assert_eq!(walked.len(), 16);
    }

    #[test]
    fn they_look_at_a_point_until_they_walk_again() {
        let eyes = stand().feet + Vec3::Y * EYES;
        let cases = [
            (Vec3::X, 16_384, 0),
            (Vec3::new(0.0, 2.0, -2.0), 0, 8192),
            (Vec3::new(1.0, 0.0, 1.0), 24_576, 0),
            (Vec3::new(-3.0, -3.0, 0.0), 49_152, -8192),
            // Right above and below somebody there is no side, so the body stays as it was turned.
            (Vec3::Y, 1000, 16_384),
            (Vec3::NEG_Y, 1000, -16_384),
            // A point in their own eyes is on no side at all.
            (Vec3::ZERO, 1000, 0),
        ];
        for (to, around, up) in cases {
            let player = ScriptedPlayer::at(&stand())
                .looks_at(eyes + to * 10.0, 10)
                .waits(10)
                .walks_to(stand().feet + Vec3::Z, 10);
            for tick in [0, 9, 10, 19] {
                let wish = player.wish(tick, feet(stand().feet));
                // The numbers of the point have no exact end, so it can be a step beside.
                let off = wish.look.around().wrapping_sub(around).cast_signed();
                assert!(off.abs() <= 1, "{to}: {wish:?}");
                assert!((wish.look.up() - up).abs() <= 1, "{to}: {wish:?}");
                assert_eq!((wish.walk, wish.jump), (Walk::STAND, false));
            }
            let walks = player.wish(20, feet(stand().feet));
            assert_eq!(walks.look, Look::level(32_768));
        }
    }

    #[test]
    fn a_jump_takes_one_tick_and_begins_with_what_comes_next() {
        let there = stand().feet + Vec3::X * 10.0;
        let player = ScriptedPlayer::at(&stand())
            .waits(5)
            .jumps()
            .walks_to(there, 20)
            .jumps();
        let walked = walked(&player);
        let jumps: Vec<_> = (0..)
            .zip(&walked)
            .filter(|(_, (wish, _))| wish.jump)
            .map(|(tick, (wish, _))| (tick, wish.walk.share, wish.look.around()))
            .collect();
        assert_eq!(jumps, [(5, 255, 16_384), (26, 0, 16_384)]);
        assert_eq!(player.ticks(), 27);
    }

    #[test]
    fn somebody_without_a_list_stands_as_they_stood() {
        let player = ScriptedPlayer::at(&stand());
        assert_eq!(player.ticks(), 0);
        for tick in [0, 7, u64::MAX] {
            let wish = player.wish(tick, feet(Vec3::ZERO));
            assert_eq!(wish, Wish::stand(stand().look));
        }
    }

    #[test]
    fn an_angle_is_the_last_step_that_is_not_beyond_the_way() {
        assert_eq!(angle(0.0, 0.0), 0);
        for step in 0..=u16::MAX {
            let around = f64::from(step) * (std::f64::consts::TAU / 65_536.0);
            let [east, north] = [around.sin(), around.cos()].map(|part| part * 1234.5);
            let off = angle(east, north).wrapping_sub(step).cast_signed();
            // The sine of this test is not exact.
            assert!((-1..=0).contains(&off), "{step}: {off}");
        }
    }

    /// The merge queue runs this on macOS and Windows too. When the rule of a wish changes, so does the number: look at
    /// the change, and then write the new one down.
    #[test]
    fn a_list_gives_the_same_wishes_on_every_system() {
        let stand = &Hills.stands()[0];
        let point = |angle: u8| {
            let turn = f32::from(angle);
            stand.feet + Vec3::new(turn * 0.37 - 5.0, 1.0, 9.1 - turn * turn * 0.013)
        };
        let player = (0..40).fold(ScriptedPlayer::at(stand), |player, number| {
            let player = player.walks_to(point(number), 61).jumps();
            player.looks_at(point(39 - number), 7).waits(3)
        });
        let mut hash = StateHash::new(Precision::Exact);
        for (wish, at) in walked(&player) {
            hash.put(&wish);
            for number in at.xyz() {
                hash.put(&number.to_bits());
            }
        }
        let expected = "df91afdd2185859ae599204e149e2c33c76ea713ff5d373a110fd8f530c48028";
        assert_eq!(hash.finish().to_hex(), expected);
    }
}
