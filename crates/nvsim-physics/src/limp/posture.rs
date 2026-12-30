// SPDX-License-Identifier: GPL-3.0-only

//! [`Posture`]: how somebody is bent who begins to fall and does not stand.

use std::sync::Arc;

use nvdata_nif::model::Transform;
use nvdata_resolve::FormId;
use parry3d::math::Pose;

use super::limbs::{Ball, Limb, Limbs, place_of};

/// What somebody sits or lies on who begins to fall.
#[derive(Debug, Clone)]
pub struct On {
    /// The thing.
    pub thing: FormId,
    /// How they are bent on it. Without it the fall begins as if they had stood there.
    pub posture: Option<Arc<Posture>>,
}

/// Where the parts of a body are that sits or lies, seen from the place where the person is.
///
/// It follows from the files of the skeleton and of the animation, so it is no state.
#[derive(Debug, Clone, PartialEq)]
pub struct Posture {
    pub(super) parts: Vec<Pose>,
    /// How far its lowest point is below the place where the person is, as far as somebody who stands has it too.
    pub(super) sunk: f32,
}

impl Posture {
    /// The posture of these limbs in which each bone is where `bone` says. For a name it gives the place of the bone at rest in the
    /// skeleton and the one that it has now, both from the space of the bone to that of the file. `size` is the one with which the
    /// limbs were made.
    ///
    /// Nothing when a bone is not there, or a place is no number.
    #[must_use]
    pub fn of(
        limbs: &Limbs,
        size: f32,
        bone: impl Fn(&str) -> Option<[Transform; 2]>,
    ) -> Option<Self> {
        let place = |limb: &Limb| {
            let [rest, now] = bone(&limb.bone)?.map(|place| place_of(&place, size));
            let part = now * rest.inverse() * limb.rest;
            part.is_finite().then_some(part)
        };
        let parts: Option<Vec<_>> = limbs.parts.iter().map(place).collect();
        let parts = parts?;
        let balls = parts.iter().zip(&limbs.parts).flat_map(|(part, limb)| {
            let bottom = |ball: &Ball| part.transform_point(ball.at).z - ball.radius;
            limb.balls.iter().map(bottom)
        });
        // Feet may hang below the place. But what a shoe is lower than the ground when somebody stands, it is here too.
        let low = balls.fold(0.0, f32::min);
        Some(Self {
            sunk: (-low).min(limbs.sunk),
            parts,
        })
    }
}
