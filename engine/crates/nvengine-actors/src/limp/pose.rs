// SPDX-License-Identifier: GPL-3.0-only

//! From the parts of a limp body to the bones of its figure.

use std::sync::Arc;

use bevy::math::{Quat, Vec3};
use bevy::transform::components::Transform;
use nvengine_assets::{Place, Pose, Skeleton};
use nvengine_world::axes::{direction_to_bevy, to_bevy};
use nvsim_physics::limp::{FallenRow, Limbs, Part};

use super::Limp;
use crate::pose::Posed;

/// Which bone each part of a body moves.
#[derive(Debug, Clone)]
pub struct Bones(Vec<Option<u16>>);

/// How far a part is from where the simulation has it, with the axes of the world.
#[derive(Debug, Clone, Copy, Default)]
pub struct Off {
    way: Vec3,
    turn: Quat,
}

/// Where a figure stands, as a place that its bones are in.
pub fn figure_of(feet: &Transform, size: f32) -> Place {
    Place {
        translation: feet.translation,
        rotation: feet.rotation,
        scale: size,
    }
}

/// What a place is, seen from another one.
fn seen_from(from: &Place, place: &Place) -> Place {
    let back = from.rotation.inverse();
    Place {
        translation: back * (place.translation - from.translation) / from.scale,
        rotation: back * place.rotation,
        scale: place.scale / from.scale,
    }
}

impl Bones {
    /// The bones of a skeleton with the names of these parts.
    fn of(limbs: &Limbs, skeleton: &Skeleton) -> Self {
        let parts = limbs.parts().iter();
        Self(
            parts
                .map(|part| Some(skeleton.find(&part.bone)?.bone))
                .collect(),
        )
    }

    /// Puts each bone that has a part where the part is, and leaves every other one where it is beside the bone above it.
    /// `places` are those of the parts in the world.
    pub fn pose(&self, skeleton: &Skeleton, figure: &Place, places: &[Place], pose: &mut Pose) {
        let bones = skeleton.bones();
        let mut given = vec![None; bones.len()];
        for (bone, place) in self.0.iter().zip(places) {
            if let Some(slot) = bone.and_then(|bone| given.get_mut(usize::from(bone))) {
                *slot = Some(*place);
            }
        }
        let mut all: Vec<Place> = Vec::with_capacity(bones.len());
        for (number, bone) in bones.iter().enumerate() {
            let above = bone.parent.and_then(|above| all.get(usize::from(above)));
            let above = above.copied().unwrap_or_default();
            let Some(own) = pose.places.get_mut(number) else {
                return;
            };
            if let Some(place) = given[number] {
                let scale = own.scale;
                let place = seen_from(figure, &place);
                *own = Place {
                    scale,
                    ..seen_from(&above, &place)
                };
            }
            all.push(above.after(own));
        }
    }
}

impl Limp {
    /// Somebody who has just been seen falling. Nothing when the skeleton of the picture is another one than that of the
    /// simulation.
    pub fn new(posed: &Posed, size: f32, row: &FallenRow) -> Option<Self> {
        let skeleton = posed.rig.skeleton();
        let limbs = Limbs::of(skeleton.bodies()?, size)?;
        if limbs.parts().len() != row.parts.len() {
            return None;
        }
        Some(Self {
            bones: Bones::of(&limbs, skeleton),
            off: vec![Off::default(); limbs.parts().len()],
            rig: Arc::clone(&posed.rig),
            last: posed.pose.clone(),
            limbs: Arc::new(limbs),
        })
    }

    /// Notes how far the pose of the animation is from where the fall begins.
    pub fn keep_off(&mut self, posed: &Posed, figure: &Place, row: &FallenRow) {
        let shown = self.rig.skeleton().places(&posed.pose);
        let begins = self.places(row, row, 0.0, 0.0);
        for ((off, bone), begins) in self.off.iter_mut().zip(&self.bones.0).zip(begins) {
            let Some(shown) = bone.and_then(|bone| shown.get(usize::from(bone))) else {
                continue;
            };
            let shown = figure.after(shown);
            *off = Off {
                way: shown.translation - begins.translation,
                turn: shown.rotation * begins.rotation.inverse(),
            };
        }
    }

    /// Where the bone of each part is in the world, this far between two ticks, with so much `left` of the way from the
    /// animation.
    pub fn places(
        &self,
        before: &FallenRow,
        now: &FallenRow,
        fraction: f32,
        left: f32,
    ) -> Vec<Place> {
        // It begins and ends softly.
        let left = left * left * (3.0 - 2.0 * left);
        let parts = self.limbs.parts().iter().zip(now.parts.iter()).enumerate();
        let place = |(number, (limb, part)): (usize, (&_, &Part))| {
            let limb: &nvsim_physics::limp::Limb = limb;
            let bone = |row: &FallenRow, part: &Part| {
                let (at, [x, y, z, w]) = limb.bone_at(part.at, part.turn);
                let at = [0, 1, 2].map(|axis| row.origin[axis] + at[axis]);
                let turn = Quat::from_vec4(direction_to_bevy([x, y, z]).extend(w)).normalize();
                Place {
                    translation: to_bevy(at),
                    rotation: turn,
                    scale: 1.0,
                }
            };
            let to = bone(now, part);
            let from = before
                .parts
                .get(number)
                .map_or(to, |part| bone(before, part));
            let place = from.mix(&to, fraction);
            let Off { way, turn } = self.off[number];
            Place {
                translation: place.translation + way * left,
                rotation: Quat::IDENTITY.slerp(turn, left) * place.rotation,
                scale: 1.0,
            }
        };
        parts.map(place).collect()
    }
}
