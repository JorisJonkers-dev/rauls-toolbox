// SPDX-License-Identifier: GPL-3.0-only

//! A skeleton with its animations: which one is played for which movement.

use std::collections::BTreeMap;
use std::fmt::{self, Write};
use std::sync::Arc;

use bevy::math::Vec3;
use nvengine_assets::{Animation, Moves, Skeleton};

use super::does::Way::{Ahead, Back, Left, Right};
use super::does::{Does, Takes};
use super::files::{ALL, MoveFiles, instead};
use super::step::Step;

/// Nobody counts as lower than that, in metres.
const LEAST: f32 = 0.5;

/// What moves a person, from their files. Everybody with the same files has the same one.
#[derive(Debug)]
pub struct Rig {
    files: Arc<MoveFiles>,
    skeleton: Skeleton,
    steps: Vec<Step>,
    /// What is played for each movement. One that is not here is rest.
    played: BTreeMap<Does, Played>,
    /// The bone that turns to where the person looks, if there is one.
    head: Option<u16>,
    /// How far its bones are apart at rest at most, along one of the axes, in metres.
    tall: f32,
}

/// What is played for a movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Played {
    /// The number of the [`Step`].
    pub step: usize,
    pub backwards: bool,
}

impl Rig {
    /// Puts the animations on the skeleton. One that moves no bone of it is as good as missing: that is so for a file that is
    /// not there, for one that is damaged, and for one of another skeleton.
    pub(super) fn new(
        files: Arc<MoveFiles>,
        skeleton: Skeleton,
        animations: impl IntoIterator<Item = (Does, Animation, Moves)>,
    ) -> Self {
        let steps = animations.into_iter();
        let steps = steps.filter(|(_, _, moves)| moves.bones().next().is_some());
        let step = |(does, animation, moves)| Step::new(does, animation, moves, &skeleton);
        let steps = steps.map(step);
        let steps: Vec<_> = steps.collect();
        let played = ALL.into_iter().filter_map(|does| {
            let mut list = instead(does).into_iter();
            let played = list.find_map(|(does, backwards)| {
                let step = steps.iter().position(|step| step.does() == does)?;
                Some(Played { step, backwards })
            });
            Some((does, played?))
        });
        Self {
            played: played.collect(),
            head: skeleton.find(&files.head).map(|found| found.bone),
            tall: tall(&skeleton),
            files,
            skeleton,
            steps,
        }
    }

    /// The names of its files.
    #[must_use]
    pub const fn files(&self) -> &Arc<MoveFiles> {
        &self.files
    }

    /// The bones. A [`Pose`](nvengine_assets::Pose) has a place for each of them.
    #[must_use]
    pub const fn skeleton(&self) -> &Skeleton {
        &self.skeleton
    }

    /// The bone that turns to where the person looks, if there is one.
    pub(super) const fn head(&self) -> Option<u16> {
        self.head
    }

    /// How high somebody is with it, or how wide when that is more, in metres.
    pub(super) const fn tall(&self) -> f32 {
        self.tall
    }

    /// What is played for a movement, or nothing for rest.
    pub(super) fn played(&self, does: Does) -> Option<Played> {
        self.played.get(&does).copied()
    }

    /// That animation.
    pub(super) fn step(&self, played: Played) -> &Step {
        &self.steps[played.step]
    }

    /// How long a jump and a landing take. One without an animation of its own takes no time.
    pub(super) fn takes(&self) -> Takes {
        let length = |does| {
            let mut steps = self.steps.iter();
            let own = steps.find(|step| step.does() == does);
            own.map_or(0.0, Step::length)
        };
        Takes {
            jump: length(Does::Jumps),
            landing: length(Does::Lands),
        }
    }

    /// The movements that have no animation of their own, each with what is played for it. It is empty when nothing is
    /// missing.
    pub(super) fn missing(&self) -> String {
        let mut text = String::new();
        for does in ALL {
            let and = if text.is_empty() { "" } else { ", " };
            let _ = match self.played(does) {
                Some(played) if self.step(played).does() == does => Ok(()),
                Some(played) => {
                    let backwards = if played.backwards { " backwards" } else { "" };
                    write!(
                        text,
                        "{and}{does} is {}{backwards}",
                        self.step(played).does()
                    )
                }
                None => write!(text, "{and}{does} is rest"),
            };
        }
        text
    }
}

/// Not less than a hound has, because what the bones move is larger than they are.
fn tall(skeleton: &Skeleton) -> f32 {
    let places = skeleton.places(&skeleton.rest());
    let places = places.iter().map(|place| place.translation);
    let (low, high) = places.fold((Vec3::ZERO, Vec3::ZERO), |(low, high), place| {
        (low.min(place), high.max(place))
    });
    (high - low).max_element().max(LEAST)
}

impl fmt::Display for Does {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let does = match self {
            Self::Stands => "standing",
            Self::Walks(_) => "walking",
            Self::Runs(_) => "running",
            Self::Jumps => "jumping",
            Self::InAir => "being in the air",
            Self::Lands => "landing",
        };
        let way = match self.way() {
            None => "",
            Some(Ahead) => " ahead",
            Some(Back) => " back",
            Some(Left) => " to the left",
            Some(Right) => " to the right",
        };
        write!(f, "{does}{way}")
    }
}

#[cfg(test)]
mod tests {
    use super::super::Does::{InAir, Jumps, Lands, Runs, Stands, Walks};
    use super::super::made;
    use super::*;

    /// What is played for a movement by somebody who has the animations for these.
    fn played(own: &[Does], does: Does) -> Option<(Does, bool)> {
        let files: Vec<_> = own.iter().map(|does| (*does, made::still(1.0))).collect();
        let rig = made::rig(&files);
        let played = rig.played(does)?;
        Some((rig.step(played).does(), played.backwards))
    }

    #[test]
    fn a_movement_without_an_animation_has_the_next_best_one_and_rest_at_last() {
        let ahead = [Stands, Walks(Ahead)];
        for (own, does, expected) in [
            (&ahead[..], Walks(Ahead), Some((Walks(Ahead), false))),
            (&ahead, Runs(Ahead), Some((Walks(Ahead), false))),
            // Back is ahead the other way round.
            (&ahead, Walks(Back), Some((Walks(Ahead), true))),
            (&ahead, Walks(Left), Some((Walks(Ahead), false))),
            (&ahead, InAir, Some((Stands, false))),
            (
                &[Walks(Right), Walks(Ahead)],
                Runs(Left),
                Some((Walks(Right), true)),
            ),
            (
                &[Runs(Back), Walks(Ahead)],
                Walks(Back),
                Some((Runs(Back), false)),
            ),
            (&[Jumps, Stands], InAir, Some((Jumps, false))),
            (&[Walks(Ahead)], Stands, None),
            (&[Walks(Ahead)], Lands, None),
            (&[], Walks(Ahead), None),
        ] {
            assert_eq!(played(own, does), expected, "{does:?} with {own:?}");
        }
    }

    #[test]
    fn what_is_missing_is_said_in_one_line() {
        let whole: Vec<_> = ALL.map(|does| (does, made::still(1.0))).into();
        assert_eq!(made::rig(&whole).missing(), "");
        let without = |gone: &[Does]| {
            let left = whole.iter().filter(|(does, _)| !gone.contains(does));
            made::rig(&left.cloned().collect::<Vec<_>>()).missing()
        };
        assert_eq!(
            without(&[Walks(Back), Runs(Left), InAir, Lands]),
            "walking back is running back, running to the left is walking to the left, being in the air is jumping, \
             landing is standing"
        );
        let two = without(&[Stands, Walks(Back), Runs(Back)]);
        assert_eq!(
            two,
            "standing is rest, walking back is walking ahead backwards, running back is running ahead backwards"
        );
    }

    #[test]
    fn a_jump_and_a_landing_take_as_long_as_their_animations() {
        let files = [(Jumps, made::still(0.5)), (Stands, made::still(3.0))];
        let takes = made::rig(&files).takes();
        assert!((takes.jump - 0.5).abs() < 1e-6 && takes.landing <= 0.0);
    }
}
