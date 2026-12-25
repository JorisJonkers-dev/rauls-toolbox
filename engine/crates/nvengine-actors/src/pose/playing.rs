// SPDX-License-Identifier: GPL-3.0-only

//! Which animations somebody plays, where in them they are, and the pose that comes of it.
//!
//! A tick moves everything on by a time and a way. A picture between two ticks changes nothing: it takes what lies between
//! the two. So the pose of a moment is the same at every frame rate.

use nvengine_assets::Pose;

use super::does::{Does, Way, Went};
use super::rig::{Played, Rig};
use super::step::Step;

/// How long one movement goes over into the next, in seconds. It is a choice of this engine.
const SOFT: f32 = 0.2;
/// The same when somebody leaves the ground or comes back to it.
const QUICK: f32 = 0.08;
/// How many animations somebody plays at once at most. When another one comes while so many still go over into each other,
/// it waits until the first of them is not seen any more. So nothing ever jumps.
const MOST: usize = 4;

/// The animations that somebody plays. Each goes over into the next, and the last one is what they do now.
#[derive(Debug, Clone, PartialEq)]
pub struct Playing(Vec<Layer>);

/// One animation that somebody plays, or rest.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Layer {
    played: Option<Played>,
    /// How many runs of it are over, before the last tick and after it.
    runs: [f64; 2],
    /// For how long it is there, in seconds, before the last tick and after it.
    age: [f32; 2],
    /// How long it takes until nothing below it is seen.
    comes_in: f32,
}

impl Layer {
    fn step<'a>(&self, rig: &'a Rig) -> Option<&'a Step> {
        self.played.map(|played| rig.step(played))
    }

    fn is_gait(&self, rig: &Rig) -> bool {
        self.step(rig).is_some_and(Step::is_gait)
    }

    /// Which way a walk goes on when the body goes: 1 for one of ahead or to the right, and -1 for the opposite ways. An
    /// animation for the opposite way is taken for the same one going backwards, so its feet are the same when the number of
    /// its runs is the opposite one.
    fn sign(&self, rig: &Rig) -> f64 {
        let way = self.step(rig).and_then(|step| step.does().way());
        if matches!(way, Some(Way::Back | Way::Left)) {
            -1.0
        } else {
            1.0
        }
    }

    /// How much of it is seen this far after the last tick but one: from nothing to all of it, softly.
    fn share(&self, fraction: f32) -> f32 {
        let [before, now] = self.age;
        let share = (before + (now - before) * fraction) / self.comes_in;
        let share = share.clamp(0.0, 1.0);
        share * share * (3.0 - 2.0 * share)
    }

    fn pose(&self, rig: &Rig, fraction: f32) -> Pose {
        let [before, now] = self.runs;
        let runs = before + (now - before) * f64::from(fraction);
        let pose = |step: &Step| step.pose(rig.skeleton(), runs);
        self.step(rig).map_or_else(|| rig.skeleton().rest(), pose)
    }
}

impl Playing {
    /// What somebody plays who does this and is in the middle of it. `along` says how far a movement that repeats is, from 0
    /// to 1, so that not everybody breathes and steps at the same moment.
    pub fn first(rig: &Rig, does: Does, along: f64) -> Self {
        let played = rig.played(does);
        let runs = match played.map(|played| rig.step(played).does()) {
            // How long somebody is in the air already is not known. So a jump that is played once is over.
            Some(Does::Jumps | Does::InAir | Does::Lands) => 1.0,
            _ => along,
        };
        // Nothing is below it.
        Self(vec![Layer {
            played,
            runs: [runs; 2],
            age: [SOFT; 2],
            comes_in: SOFT,
        }])
    }

    /// A tick of so many seconds went by, after which somebody does this. `anew` says that it has just begun.
    pub fn tick(&mut self, rig: &Rig, does: Does, anew: bool, went: &Went, seconds: f32) {
        for layer in &mut self.0 {
            (layer.runs[0], layer.age[0]) = (layer.runs[1], layer.age[1]);
        }
        let hides = |layer: &Layer| layer.age[0] >= layer.comes_in;
        if let Some(whole) = self.0.iter().rposition(hides) {
            self.0.drain(..whole);
        }
        self.play(rig, does, anew);
        for layer in &mut self.0 {
            layer.age[1] += seconds;
        }
        let gone = self.gone(rig, went.speed() * seconds, seconds);
        for layer in &mut self.0 {
            layer.runs[1] += match layer.step(rig) {
                None => 0.0,
                Some(step) if step.is_gait() => gone * layer.sign(rig),
                // The world rests, and the body hangs in the air.
                Some(step) if went.hangs && step.does() != Does::Stands => 0.0,
                Some(step) => step.runs_in(seconds),
            };
        }
    }

    /// How many runs of a walk are in this tick, in which the body went so many metres.
    ///
    /// While a walk goes over into a run, both step at the same moment. How long that step is lies between the two, as the
    /// pose does.
    fn gone(&self, rig: &Rig, way: f32, seconds: f32) -> f64 {
        let Some(last) = self.0.iter().rev().find(|layer| layer.is_gait(rig)) else {
            return 0.0;
        };
        let (mut shows, mut seen, mut ticks_in_a_run) = (1.0, 0.0, 0.0);
        for (number, layer) in self.0.iter().enumerate().rev() {
            // Nothing shows through the lowest one.
            let share = if number == 0 { 1.0 } else { layer.share(0.5) };
            if let Some(step) = layer.step(rig).filter(|step| step.is_gait()) {
                let runs = step.runs_in_way(way, seconds);
                if runs <= 0.0 {
                    return 0.0;
                }
                let share = f64::from(shows * share);
                seen += share;
                ticks_in_a_run += share / runs;
            }
            shows *= 1.0 - share;
        }
        let backwards = last.played.is_some_and(|played| played.backwards);
        let sign = if backwards { -1.0 } else { 1.0 } * last.sign(rig);
        if ticks_in_a_run > 0.0 {
            sign * seen / ticks_in_a_run
        } else {
            0.0
        }
    }

    /// Puts the animation for a movement on top, unless it is there already.
    fn play(&mut self, rig: &Rig, does: Does, anew: bool) {
        let played = rig.played(does);
        let last = self.0.last_mut().expect("somebody always plays something");
        let step = |played: Option<Played>| played.map(|played| played.step);
        // What is played once begins again when it is done again.
        let once = matches!(does, Does::Jumps | Does::Lands);
        if step(last.played) == step(played) && !(anew && once) {
            // The same one the other way round needs no change of the pose.
            last.played = played;
            return;
        }
        if self.0.len() >= MOST {
            return;
        }
        let mut new = Layer {
            played,
            runs: [0.0; 2],
            age: [0.0; 2],
            comes_in: if matches!(does, Does::Jumps | Does::InAir | Does::Lands) {
                QUICK
            } else {
                SOFT
            },
        };
        if new.is_gait(rig) {
            // The foot that is ahead stays ahead.
            let gait = self.0.iter().rev().find(|layer| layer.is_gait(rig));
            let runs = |layer: &Layer| layer.runs[1] * layer.sign(rig) * new.sign(rig);
            new.runs = [gait.map_or(0.0, runs); 2];
        }
        self.0.push(new);
    }

    /// The pose this far between the last two ticks.
    pub fn pose(&self, rig: &Rig, fraction: f32) -> Pose {
        let whole = self
            .0
            .iter()
            .rposition(|layer| layer.share(fraction) >= 1.0);
        let mut layers = self.0[whole.unwrap_or(0)..].iter();
        let first = layers.next().expect("somebody always plays something");
        let mut pose = first.pose(rig, fraction);
        for layer in layers {
            pose.mix(&layer.pose(rig, fraction), layer.share(fraction));
        }
        pose
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::Vec3;
    use nvdata_nif::motion::Sequence;

    use super::super::Does::{InAir, Jumps, Lands, Runs, Stands, Walks};
    use super::super::Way::{Ahead, Back, Left, Right};
    use super::super::made::{self, HEAD, LEFT};
    use super::*;

    const TICK: f32 = 1.0 / 60.0;

    fn goes(ahead: f32) -> Went {
        Went {
            ahead,
            on_ground: true,
            ..Went::default()
        }
    }

    /// Where a bone is beside the one above it.
    fn bone(rig: &Rig, pose: &Pose, name: &str) -> Vec3 {
        let bone = rig.skeleton().find(name).unwrap().bone;
        pose.places[usize::from(bone)].translation
    }

    /// Which animation is seen: each has its head somewhere else to the side.
    fn mark(rig: &Rig, playing: &Playing, fraction: f32) -> f32 {
        bone(rig, &playing.pose(rig, fraction), HEAD).x
    }

    /// Animations that have their head 0, 1, 2 and so on metres to the side.
    fn marked(does: &[Does]) -> Vec<(Does, Sequence)> {
        let aside = |number: usize| f32::from(u8::try_from(number).unwrap());
        let does = does.iter().enumerate();
        does.map(|(number, does)| (*does, made::marked(0.3, aside(number))))
            .collect()
    }

    #[test]
    fn one_movement_goes_over_softly_into_the_next() {
        let rig = made::rig(&marked(&[Stands, Walks(Ahead)]));
        let mut playing = Playing::first(&rig, Stands, 0.0);
        playing.tick(&rig, Stands, false, &goes(0.0), TICK);
        assert!(mark(&rig, &playing, 0.5).abs() < 1e-6);
        let mut seen = vec![0.0];
        for tick in 0..13 {
            playing.tick(&rig, Walks(Ahead), tick == 0, &goes(2.0), TICK);
            seen.extend([0.0, 0.5].map(|part| mark(&rig, &playing, part)));
        }
        let steps: Vec<_> = seen.windows(2).map(|pair| pair[1] - pair[0]).collect();
        // Twelve ticks are a fifth of a second. It begins and ends slowly, and half of it is over in the middle.
        assert!(
            steps.iter().all(|step| (0.0..0.07).contains(step)),
            "{seen:?}"
        );
        assert!(steps[1] < 0.01 && steps[24] < 0.01, "{seen:?}");
        assert!((seen[13] - 0.5).abs() < 1e-3 && (seen[25] - 1.0).abs() < 1e-5);
        playing.tick(&rig, Walks(Ahead), false, &goes(2.0), TICK);
        assert_eq!(playing.0.len(), 1, "nothing is worked out that nobody sees");
    }

    #[test]
    fn whatever_somebody_does_one_after_the_other_nothing_jumps() {
        let all = [Stands, Walks(Ahead), Runs(Ahead), Jumps, InAir, Lands];
        let rig = made::rig(&marked(&all));
        let mut playing = Playing::first(&rig, Stands, 0.0);
        let (mut last, mut most, mut number) = (0.0, 0, 7_u32);
        for tick in 0..2000_u32 {
            // Something else in every third tick on the whole, and for a while nothing else.
            number = number.wrapping_mul(1_103_515_245).wrapping_add(12_345) >> 1;
            let changes = tick % 100 < 70 && number.is_multiple_of(3);
            let does = all[usize::try_from(number / 3 % 6).unwrap()];
            let does = if changes { does } else { Stands };
            playing.tick(&rig, does, changes, &goes(2.0), TICK);
            most = most.max(playing.0.len());
            for part in [0.0, 0.25, 0.5, 0.75] {
                let seen = mark(&rig, &playing, part);
                assert!((seen - last).abs() < 0.6, "tick {tick}: {last} {seen}");
                last = seen;
            }
        }
        assert_eq!(most, MOST);
        assert!(last.abs() < 1e-6, "at last they stand");
    }

    #[test]
    fn a_walk_that_becomes_a_run_goes_on_with_the_same_foot() {
        let files = [
            (Walks(Ahead), made::walk(1.4, 1.0)),
            (Runs(Ahead), made::walk(2.8, 0.7)),
        ];
        let rig = made::rig(&files);
        let mut playing = Playing::first(&rig, Walks(Ahead), 0.3);
        let mut long = Vec::new();
        for tick in 0..12 {
            playing.tick(&rig, Runs(Ahead), tick == 0, &goes(4.0), TICK);
            let [walk, run] = playing.0[..] else {
                panic!("{playing:?}")
            };
            assert!((walk.runs[1] - run.runs[1]).abs() < 1e-9);
            long.push(f64::from(4.0 * TICK) / (run.runs[1] - run.runs[0]));
        }
        // The steps grow from those of the walk to those of the run.
        assert!(long.is_sorted() && (long[0] - 1.4).abs() < 0.01 && (long[11] - 2.8).abs() < 0.01);
        assert!((long[5] + long[6] - 4.2).abs() < 1e-3, "{long:?}");
    }

    #[test]
    fn who_turns_round_in_a_walk_has_the_same_feet_going_the_other_way() {
        // For each movement and the next one: which files there are, and whether the number of runs turns round.
        let own = [Walks(Ahead), Walks(Back)];
        let of_a_run = [Walks(Ahead), Runs(Back)];
        let to_the_side = [Walks(Left), Runs(Right)];
        let played_backwards = [Walks(Ahead), Runs(Right)];
        for (files, does, next, turns) in [
            (own, Walks(Ahead), Walks(Back), true),
            (own, Walks(Back), Walks(Ahead), true),
            (of_a_run, Walks(Ahead), Runs(Back), true),
            (of_a_run, Runs(Back), Walks(Ahead), true),
            (to_the_side, Walks(Left), Runs(Right), true),
            (played_backwards, Walks(Ahead), Runs(Left), false),
        ] {
            let rig = made::rig(&files.map(|does| (does, made::walk(1.4, 1.0))));
            let mut playing = Playing::first(&rig, does, 0.3);
            for tick in 0..5 {
                playing.tick(&rig, next, tick == 0, &goes(2.0), TICK);
                let ways = playing.0.iter().map(|layer| layer.runs[1]);
                let ways: Vec<_> = ways.collect();
                let turned = if turns { -ways[1] } else { ways[1] };
                assert!(ways.len() == 2 && (ways[0] - turned).abs() < 1e-9);
            }
            // The one that comes goes on in its own way, unless it is played backwards.
            let new = playing.0[1];
            let ahead = new.runs[1] > new.runs[0];
            assert_eq!(ahead, !new.played.unwrap().backwards, "{does:?} {next:?}");
        }
    }

    #[test]
    fn who_stops_or_hangs_in_the_air_does_not_go_on_on_the_spot() {
        let files = [
            (Walks(Ahead), made::walk(1.4, 1.0)),
            (Stands, made::still(1.0)),
            (Jumps, made::walk(1.4, 1.0)),
        ];
        let rig = made::rig(&files);
        let mut playing = Playing::first(&rig, Walks(Ahead), 0.3);
        for tick in 0..5 {
            playing.tick(&rig, Stands, tick == 0, &goes(0.0), TICK);
        }
        assert!((playing.0[0].runs[1] - 0.3).abs() < 1e-9);
        let breathes = playing.0[1].runs[1];
        assert!((breathes - 5.0 / 60.0).abs() < 1e-6, "{breathes}");

        playing.tick(&rig, Jumps, true, &Went::default(), TICK);
        let rests = Went {
            hangs: true,
            ..Went::default()
        };
        for _ in 0..20 {
            playing.tick(&rig, Jumps, false, &rests, TICK);
        }
        let hangs = playing.pose(&rig, 0.0);
        playing.tick(&rig, Jumps, false, &rests, TICK);
        assert_eq!(playing.pose(&rig, 0.7), hangs);
        // The world goes on, and so does the jump.
        playing.tick(&rig, Jumps, false, &Went::default(), TICK);
        assert_ne!(playing.pose(&rig, 0.7), hangs);
    }

    #[test]
    fn back_without_an_animation_of_its_own_is_the_one_for_ahead_the_other_way_round() {
        let rig = made::rig(&[(Walks(Ahead), made::walk(1.4, 1.0))]);
        let mut playing = Playing::first(&rig, Walks(Ahead), 0.5);
        let left = |playing: &Playing| bone(&rig, &playing.pose(&rig, 1.0), LEFT).z;
        playing.tick(&rig, Walks(Ahead), false, &goes(6.0), TICK);
        let (ahead, there) = (left(&playing), playing.0[0].runs[1]);
        playing.tick(&rig, Walks(Back), true, &goes(-6.0), TICK);
        let [layer] = playing.0[..] else {
            panic!("{playing:?}")
        };
        assert!(layer.runs[1] < there && (layer.runs[1] - 0.5).abs() < 1e-6);
        assert!((left(&playing) - ahead).abs() > 0.01);
    }

    #[test]
    fn a_second_jump_begins_from_the_start_and_a_run_that_goes_on_does_not() {
        let rig = made::rig(&marked(&[Stands, Jumps, Runs(Ahead)]));
        let mut playing = Playing::first(&rig, Runs(Ahead), 0.0);
        playing.tick(&rig, Runs(Ahead), true, &goes(5.0), TICK);
        assert_eq!(playing.0.len(), 1);
        for anew in [true, false, false, true] {
            playing.tick(&rig, Jumps, anew, &Went::default(), TICK);
        }
        let runs: Vec<_> = playing.0[1..].iter().map(|layer| layer.runs[1]).collect();
        let ticks = [4.0, 1.0].map(|ticks| ticks * f64::from(TICK) / 0.3);
        assert!(runs.len() == 2, "{playing:?}");
        assert!(
            runs.iter()
                .zip(ticks)
                .all(|(is, expected)| (is - expected).abs() < 1e-6)
        );
        // After its end it is what somebody in the air has, and stays there.
        playing.tick(&rig, InAir, true, &Went::default(), TICK);
        assert_eq!(playing.0.len(), 3);
    }

    #[test]
    fn who_comes_into_view_is_somewhere_in_a_walk_and_at_the_end_of_a_jump() {
        let files = [Stands, Walks(Ahead), Jumps, Lands].map(|does| (does, made::still(1.0)));
        let rig = made::rig(&files);
        for (does, runs) in [(Stands, 0.4), (Walks(Ahead), 0.4), (InAir, 1.0)] {
            let playing = Playing::first(&rig, does, 0.4);
            assert_eq!(playing.0[0].runs[0].to_bits(), f64::to_bits(runs));
            assert_eq!(playing.pose(&rig, 0.0), playing.pose(&rig, 0.9));
        }
        let nothing = made::rig(&[]);
        let mut rests = Playing::first(&nothing, Stands, 0.4);
        rests.tick(&nothing, Walks(Ahead), true, &goes(2.0), TICK);
        assert_eq!(rests.0.len(), 1);
        assert_eq!(rests.pose(&nothing, 0.5), nothing.skeleton().rest());
    }
}
