// SPDX-License-Identifier: GPL-3.0-only

//! One animation on a skeleton: where in it somebody is, and the pose there.

use bevy::math::Vec3;
use nvengine_assets::{Animation, Moves, Pose, Skeleton};

use super::does::Does;

/// An animation in which somebody goes less far than this, in metres, walks on the spot. It says nothing of how fast it is
/// to be played.
const LEAST_WAY: f32 = 0.2;

/// An animation on the skeleton, for the movement that it was made for.
///
/// Where somebody is in it is a number of runs: half a run is the middle, and what comes after a whole one depends on the
/// movement.
#[derive(Debug)]
pub struct Step {
    does: Does,
    animation: Animation,
    moves: Moves,
    walks_off: Option<WalksOff>,
}

/// The bone of an animation that walks away with the figure, and how far it goes in one run.
#[derive(Debug, Clone, Copy)]
struct WalksOff {
    bone: usize,
    /// Its way over the ground, beside the bone above it.
    way: Vec3,
    /// The length of that way in metres.
    metres: f32,
}

impl Step {
    pub fn new(does: Does, animation: Animation, moves: Moves, skeleton: &Skeleton) -> Self {
        Self {
            walks_off: WalksOff::of(skeleton, &animation, &moves),
            does,
            animation,
            moves,
        }
    }

    /// The movement that it was made for.
    pub const fn does(&self) -> Does {
        self.does
    }

    /// Whether it goes on by the way of the body and not by the time.
    pub const fn is_gait(&self) -> bool {
        self.does.way().is_some()
    }

    /// How long one run takes at the speed of the file, in seconds.
    pub fn length(&self) -> f32 {
        self.animation.length()
    }

    /// How many runs of a walk are in a way over the ground that took so many seconds. One that walks on the spot goes by
    /// the time, as long as there is a way.
    pub fn runs_in_way(&self, metres: f32, seconds: f32) -> f64 {
        match self.walks_off {
            Some(off) if off.metres >= LEAST_WAY => f64::from(metres) / f64::from(off.metres),
            _ if metres > 0.0 => self.runs_in(seconds),
            _ => 0.0,
        }
    }

    /// How many runs are in a time.
    pub fn runs_in(&self, seconds: f32) -> f64 {
        let length = self.length();
        if length > 0.0 {
            f64::from(seconds) / f64::from(length)
        } else {
            0.0
        }
    }

    /// The time of its curves after so many runs. A walk always goes on, a jump and a landing stay at their end, and
    /// everything else does what the file says.
    fn time(&self, runs: f64) -> f32 {
        let runs = match self.does {
            Does::Walks(_) | Does::Runs(_) => runs.rem_euclid(1.0),
            Does::Jumps | Does::Lands => runs.clamp(0.0, 1.0),
            Does::Stands | Does::InAir => {
                return self.animation.time(runs * f64::from(self.length()));
            }
        };
        let Animation { start, stop, .. } = self.animation;
        #[allow(clippy::cast_possible_truncation)] // from 0 to 1
        let share = runs as f32;
        start + (stop - start).max(0.0) * share
    }

    /// The pose after so many runs.
    ///
    /// The simulation moves the body, so the bone that walks away with the figure is held in place: the way of one run is
    /// taken out of it evenly. What is left is how it sways. So a body that goes as far as the animation has its feet on one
    /// spot of the ground, as the animation has them.
    pub fn pose(&self, skeleton: &Skeleton, runs: f64) -> Pose {
        let time = self.time(runs);
        let mut pose = skeleton.pose(&self.moves, time);
        if let Some(off) = &self.walks_off {
            let Animation { start, stop, .. } = self.animation;
            pose.places[off.bone].translation -= off.way * ((time - start) / (stop - start));
        }
        pose
    }
}

impl WalksOff {
    /// Nothing when the animation has no such bone or the bone goes nowhere.
    fn of(skeleton: &Skeleton, animation: &Animation, moves: &Moves) -> Option<Self> {
        let bone = usize::from(skeleton.find(&animation.accumulation_root)?.bone);
        let at = |time| skeleton.pose(moves, time).places[bone].translation;
        let way = at(animation.stop) - at(animation.start);
        let above = skeleton.bones()[bone].parent.map(usize::from);
        let places = skeleton.places(&skeleton.rest());
        let above = above.map_or_default(|above| places[above]);
        // How high it is stays as in the file: who crouches at the end of a landing has not walked down.
        let up = above.rotation.inverse() * Vec3::Y;
        let way = way - up * way.dot(up);
        let metres = way.length() * above.scale.abs();
        let goes = metres.is_finite() && metres > 0.0 && animation.stop > animation.start;
        goes.then_some(Self { bone, way, metres })
    }
}

#[cfg(test)]
mod tests {
    use nvdata_nif::motion::{Repeat, Sequence};

    use super::super::Does::{InAir, Jumps, Lands, Stands, Walks};
    use super::super::Way::Ahead;
    use super::super::made::{self, HIP, LEFT, RIGHT};
    use super::*;

    /// Where a bone is in the space of the figure after so many runs of the only animation.
    fn place(rig: &super::super::Rig, does: Does, bone: &str, runs: f64) -> Vec3 {
        let step = rig.step(rig.played(does).unwrap());
        let pose = step.pose(rig.skeleton(), runs);
        let bone = rig.skeleton().find(bone).unwrap().bone;
        rig.skeleton().places(&pose)[usize::from(bone)].translation
    }

    fn near(one: Vec3, other: Vec3) -> bool {
        one.distance(other) < 1e-4
    }

    #[test]
    fn a_foot_stays_on_its_spot_of_the_ground_while_the_body_goes_on() {
        let rig = made::rig(&[(Walks(Ahead), made::walk(1.4, 1.1))]);
        let step = rig.step(rig.played(Walks(Ahead)).unwrap());
        let runs = |metres: f32| step.runs_in_way(metres, 0.1);
        for spot in 0..60_u16 {
            // The body went that far, and that is seventy steps of two centimetres.
            let gone = f32::from(spot) * 0.02;
            let hip = place(&rig, Walks(Ahead), HIP, runs(gone));
            assert!(near(hip, Vec3::Y), "the hip stays above the body: {hip}");
            let on_ground = |bone| place(&rig, Walks(Ahead), bone, runs(gone)) - Vec3::Z * gone;
            if gone < 0.7 {
                assert!(near(on_ground(LEFT), Vec3::new(-0.1, 0.0, -0.35)), "{gone}");
            } else {
                assert!(near(on_ground(RIGHT), Vec3::new(0.1, 0.0, -1.05)), "{gone}");
            }
        }
        // Backwards every foot goes back to where it came from, and the next run is like this one.
        let left = |gone: f32| place(&rig, Walks(Ahead), LEFT, runs(gone));
        assert!(near(left(-0.3), left(1.1)) && near(left(0.5), left(140.5)));
    }

    #[test]
    fn how_a_hip_sways_and_how_high_it_is_stays_as_in_the_file() {
        // It goes 1.2 metres ahead, faster at first, sways to the side and ends lower.
        let hip = [
            (0.0, [0.0, 0.0, 1.0]),
            (0.5, [0.1, 0.8, 1.05]),
            (1.0, [0.0, 1.2, 0.6]),
        ];
        let sways = made::sequence(2.0, vec![made::way(HIP, 2.0, &hip)]);
        let rig = made::rig(&[(Lands, sways)]);
        let hip = |runs| place(&rig, Lands, HIP, runs);
        assert!(near(hip(0.0), Vec3::Y));
        assert!(near(hip(0.5), Vec3::new(0.1, 1.05, -0.2)));
        assert!(near(hip(1.0), Vec3::Y * 0.6) && near(hip(3.0), hip(1.0)));
    }

    #[test]
    fn a_way_is_measured_over_the_ground_whichever_way_the_bone_above_is_turned() {
        // What the root calls up is ahead here, what it calls ahead is down, and everything on it is twice as large.
        let mut nodes = made::nodes();
        nodes[0].transform.rotation = [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]];
        nodes[0].transform.scale = 2.0;
        let hip = [(0.0, [0.0, -0.5, 0.0]), (1.0, [0.0, -0.4, 0.7])];
        let ahead = made::sequence(1.0, vec![made::way(HIP, 1.0, &hip)]);
        let rig = made::rig_on(nodes, &[(Walks(Ahead), ahead)]);
        let step = rig.step(rig.played(Walks(Ahead)).unwrap());
        assert!((step.runs_in_way(0.7, 1.0) - 0.5).abs() < 1e-5);
        // It is held ahead, and it rises.
        let hip = |runs| place(&rig, Walks(Ahead), HIP, runs);
        assert!(near(hip(0.0), Vec3::Y), "{}", hip(0.0));
        assert!(near(hip(0.5), Vec3::Y * 0.9), "{}", hip(0.5));
    }

    #[test]
    fn one_that_walks_on_the_spot_goes_by_the_time_while_the_body_goes() {
        for spot in [made::still(0.5), made::walk(0.1, 0.5)] {
            let rig = made::rig(&[(Walks(Ahead), spot)]);
            let step = rig.step(rig.played(Walks(Ahead)).unwrap());
            assert!((step.runs_in_way(3.0, 0.25) - 0.5).abs() < 1e-6);
            assert!(step.runs_in_way(0.0, 0.25).abs() < 1e-9);
        }
    }

    #[test]
    fn a_walk_goes_on_a_jump_ends_and_the_rest_does_what_the_file_says() {
        let once = |repeat| Sequence {
            repeat,
            frequency: 2.0,
            start: 1.0,
            stop: 3.0,
            ..made::still(2.0)
        };
        for (does, repeat, times) in [
            (Walks(Ahead), Repeat::Stay, [1.0, 2.0, 1.5]),
            (Jumps, Repeat::Loop, [1.0, 2.0, 3.0]),
            (Lands, Repeat::BackAndForth, [1.0, 2.0, 3.0]),
            (Stands, Repeat::Loop, [1.0, 2.0, 1.5]),
            (Stands, Repeat::BackAndForth, [1.0, 2.0, 2.5]),
            (InAir, Repeat::Stay, [1.0, 2.0, 3.0]),
        ] {
            let rig = made::rig(&[(does, once(repeat))]);
            let step = rig.step(rig.played(does).unwrap());
            for (runs, time) in [0.0, 0.5, 1.25].into_iter().zip(times) {
                let is = step.time(runs);
                assert!((is - time).abs() < 1e-5, "{does} {repeat:?} {runs}: {is}");
            }
            // Two seconds of the curves at twice their speed.
            assert!((step.runs_in(0.25) - 0.25).abs() < 1e-6);
        }
        let still = made::rig(&[(Stands, made::still(0.0))]);
        let step = still.step(still.played(Stands).unwrap());
        assert!(step.runs_in(1.0).abs() < 1e-9 && step.time(7.0).abs() < 1e-9);
        assert!(
            step.pose(still.skeleton(), 0.5).places[0]
                .translation
                .is_finite()
        );
    }
}
