// SPDX-License-Identifier: GPL-3.0-only

//! The head turns to where somebody looks.
//!
//! The body of a person is always turned to where they look, so only up and down are left for the head. All numbers are
//! choices of this engine.

use bevy::math::Quat;
use nvengine_assets::{Pose, Skeleton};
use nvsim_actors::Look;

use crate::view::View;

/// How far a neck goes back, in radians, which is 40 degrees. What is left of the way the eyes would go.
const UP: f32 = 0.7;
/// How far it goes ahead: 50 degrees.
const DOWN: f32 = 0.87;
/// How quickly the head comes after the look. It has made up half of the way after a fourteenth of a second.
const QUICKNESS: f32 = 10.0;

/// How far up the head of somebody is turned, in radians, before the last tick and after it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Head([f32; 2]);

impl Head {
    /// The head of somebody who has looked there for a while.
    pub fn first(look: Look) -> Self {
        Self([within(look); 2])
    }

    /// A tick of so many seconds went by, after which somebody looks there.
    pub fn tick(&mut self, look: Look, seconds: f32) {
        let ([_, now], to) = (self.0, within(look));
        self.0 = [now, to + (now - to) * (-QUICKNESS * seconds).exp()];
    }

    /// Turns the head of a figure, this far between the last two ticks. It turns on top of what the animation does with it.
    pub fn turn(self, skeleton: &Skeleton, head: u16, pose: &mut Pose, fraction: f32) {
        let [before, now] = self.0;
        // Around the axis that points to the right of the figure, whichever way the bones above are turned.
        let turn = Quat::from_rotation_x(before + (now - before) * fraction);
        let above = above(skeleton, head, pose);
        let rotation = &mut pose.places[usize::from(head)].rotation;
        *rotation = (above.inverse() * turn * above * *rotation).normalize();
    }
}

/// What a neck can do of a look.
fn within(look: Look) -> f32 {
    View::of(look).up_radians().clamp(-DOWN, UP)
}

/// How the bone above another one is turned in the space of the figure.
fn above(skeleton: &Skeleton, bone: u16, pose: &Pose) -> Quat {
    let parent = |bone: u16| skeleton.bones()[usize::from(bone)].parent;
    let above = std::iter::successors(parent(bone), |bone| parent(*bone));
    above.fold(Quat::IDENTITY, |turned, bone| {
        pose.places[usize::from(bone)].rotation * turned
    })
}

#[cfg(test)]
mod tests {
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

    use bevy::math::Vec3;
    use nvengine_assets::{Bone, Place};

    use super::*;

    const TICK: f32 = 1.0 / 60.0;

    fn up(degrees: i16) -> Look {
        // A quarter turn has 16,384 steps.
        Look::new(0, i16::try_from(i32::from(degrees) * 16_384 / 90).unwrap()).unwrap()
    }

    #[test]
    fn a_neck_goes_only_so_far_and_not_at_once() {
        let mut head = Head::first(up(0));
        head.tick(up(80), TICK);
        let [before, first] = head.0;
        assert!(
            before.abs() < 1e-6 && first > 0.05 && first < 0.2,
            "{first}"
        );
        for _ in 0..60 {
            let last = head.0[1];
            head.tick(up(80), TICK);
            assert!(head.0[0].to_bits() == last.to_bits() && head.0[1] >= last);
        }
        assert!((head.0[1] - UP).abs() < 1e-3);
        assert_eq!(Head::first(up(-90)), Head([-DOWN; 2]));
        let small = Head::first(up(10)).0[0];
        assert!((small - 10.0_f32.to_radians()).abs() < 1e-3);
        // Two short ticks are as good as a long one.
        let mut halves = Head::first(up(0));
        halves.tick(up(30), TICK / 2.0);
        halves.tick(up(30), TICK / 2.0);
        let mut whole = Head::first(up(0));
        whole.tick(up(30), TICK);
        assert!((halves.0[1] - whole.0[1]).abs() < 1e-6);
    }

    #[test]
    fn the_head_turns_up_whichever_way_the_bones_above_it_are_turned() {
        let turned = |rotation, scale| Place {
            rotation,
            scale,
            ..Place::default()
        };
        let bone = |parent, rest| Bone {
            parent,
            rest,
            ..Bone::default()
        };
        // The bones stand askew, and the nose is somewhere else on the head.
        let askew = Quat::from_rotation_y(1.1) * Quat::from_rotation_z(FRAC_PI_2);
        let bones = vec![
            bone(None, turned(askew, 2.0)),
            bone(Some(0), turned(Quat::from_rotation_x(0.4), -1.0)),
            bone(Some(1), turned(Quat::from_rotation_y(-0.8), 1.0)),
        ];
        let skeleton = Skeleton::new(bones).unwrap();
        let mut pose = skeleton.rest();
        let rotation = |pose: &Pose| skeleton.places(pose)[2].rotation;
        let nose = rotation(&pose).inverse() * Vec3::NEG_Z;
        Head([0.0, FRAC_PI_4]).turn(&skeleton, 2, &mut pose, 0.5);
        let half = FRAC_PI_4 / 2.0;
        let expected = Vec3::new(0.0, half.sin(), -half.cos());
        let is = rotation(&pose) * nose;
        assert!(is.distance(expected) < 1e-5, "{is}");
        assert_eq!(pose.places[..2], skeleton.rest().places[..2]);
    }
}
