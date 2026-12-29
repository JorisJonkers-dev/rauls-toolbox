// SPDX-License-Identifier: GPL-3.0-only

//! Stand-in bodies: tubes that go round, on 18 bones, so that clothes and people do not wait for each other. They stand on
//! the ground, look along -Z and are 1.8 metres high.

use crate::kit::{Bodies, Body, Bone, Material, Part, Skin, State, Surface};

/// The stand-in bodies.
#[derive(Debug, Clone, Copy)]
pub struct Tubes;

/// The bones at rest: the name, the number of the one that it hangs on, and where it begins.
const BONES: [(&str, u8, [f32; 3]); 18] = [
    ("Root", 0, [0.0, 0.0, 0.0]),
    ("Hip", 0, [0.0, 0.96, 0.0]),
    ("Spine", 1, [0.0, 1.08, 0.0]),
    ("Chest", 2, [0.0, 1.27, 0.0]),
    ("Neck", 3, [0.0, 1.5, 0.0]),
    ("Head", 4, [0.0, 1.6, 0.0]),
    ("Left Arm", 3, [-0.2, 1.44, 0.0]),
    ("Left Elbow", 6, [-0.23, 1.16, 0.0]),
    ("Left Hand", 7, [-0.25, 0.9, 0.0]),
    ("Right Arm", 3, [0.2, 1.44, 0.0]),
    ("Right Elbow", 9, [0.23, 1.16, 0.0]),
    ("Right Hand", 10, [0.25, 0.9, 0.0]),
    ("Left Leg", 1, [-0.09, 0.92, 0.0]),
    ("Left Knee", 12, [-0.1, 0.5, 0.0]),
    ("Left Foot", 13, [-0.1, 0.09, 0.0]),
    ("Right Leg", 1, [0.09, 0.92, 0.0]),
    ("Right Knee", 15, [0.1, 0.5, 0.0]),
    ("Right Foot", 16, [0.1, 0.09, 0.0]),
];

/// How many corners a ring has.
const SIDES: u32 = 12;

/// A tube from the top to the bottom: each ring with its middle and its radius, and the bone that moves it.
type Rings = &'static [([f32; 3], f32, u8)];

const TRUNK: Rings = &[
    ([0.0, 1.5, 0.0], 0.07, 4),
    ([0.0, 1.44, 0.0], 0.15, 3),
    ([0.0, 1.32, 0.0], 0.16, 3),
    ([0.0, 1.14, 0.0], 0.13, 2),
    ([0.0, 0.98, 0.0], 0.15, 1),
    ([0.0, 0.86, 0.0], 0.13, 1),
];
const HEAD: Rings = &[
    ([0.0, 1.8, 0.0], 0.02, 5),
    ([0.0, 1.76, 0.0], 0.07, 5),
    ([0.0, 1.68, -0.01], 0.09, 5),
    ([0.0, 1.6, -0.01], 0.07, 5),
    ([0.0, 1.55, 0.0], 0.055, 4),
    ([0.0, 1.49, 0.0], 0.055, 4),
];
/// Those of the right side. The left side is their mirror, and its bones have numbers that are lower by three.
const ARM: Rings = &[
    ([0.18, 1.46, 0.0], 0.05, 9),
    ([0.21, 1.34, 0.0], 0.05, 9),
    ([0.23, 1.16, 0.0], 0.042, 10),
    ([0.24, 1.04, 0.0], 0.04, 10),
    ([0.25, 0.9, 0.0], 0.03, 11),
    ([0.25, 0.82, -0.01], 0.035, 11),
    ([0.25, 0.73, -0.02], 0.015, 11),
];
const LEG: Rings = &[
    ([0.085, 0.94, 0.0], 0.09, 15),
    ([0.09, 0.78, 0.0], 0.085, 15),
    ([0.1, 0.5, 0.0], 0.06, 16),
    ([0.1, 0.36, 0.01], 0.058, 16),
    ([0.1, 0.1, 0.0], 0.045, 17),
    ([0.1, 0.0, -0.03], 0.05, 17),
];

impl Bodies for Tubes {
    fn body(&self, female: bool, weight: f32) -> Body {
        let skin = Surface::new(Material::Leather, State::Kept).colour([196, 150, 122]);
        let mut surface = Part::new(skin);
        let mut weights = Vec::new();
        // Heavier people are wider, and women are a little narrower.
        let wide = (0.88 + 0.24 * weight) * if female { 0.94 } else { 1.0 };
        let limbs = [
            (TRUNK, 1.0),
            (HEAD, 1.0),
            (ARM, 1.0),
            (ARM, -1.0),
            (LEG, 1.0),
            (LEG, -1.0),
        ];
        for (rings, side) in limbs {
            let path: Vec<_> = rings
                .iter()
                .map(|([x, y, z], radius, _)| ([x * side, *y, *z], radius * wide))
                .collect();
            surface.tube(&path, SIDES);
            let lower = if side < 0.0 { 3 } else { 0 };
            let bones = rings.iter().map(|(_, _, bone)| bone - lower);
            // A tube has its rings first, and then its two ends.
            let ends = [bones.clone().next(), bones.clone().next_back()];
            let ends = ends.into_iter().flatten().map(|bone| (bone, SIDES));
            for (bone, points) in bones.map(|bone| (bone, SIDES + 1)).chain(ends) {
                let one = [(bone, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)];
                weights.extend((0..points).map(|_| one));
            }
        }
        surface.skin = Some(Skin {
            bones: BONES.iter().map(|(name, ..)| *name).collect(),
            weights,
        });
        let bones = BONES.iter().enumerate();
        let bones = bones.map(|(number, (name, on, at))| Bone {
            name,
            on: (number > 0).then_some(*on),
            at: *at,
        });
        Body {
            surface,
            bones: bones.collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heavy_body_is_wider_and_each_bone_hangs_on_one_before_it() {
        let wide = |weight| {
            let body = Tubes.body(true, weight);
            assert_eq!(body.surface.problem(), None);
            for (number, bone) in body.bones.iter().enumerate() {
                assert!(bone.on.is_none_or(|on| usize::from(on) < number));
            }
            let points = body.surface.at.iter();
            let waist = points.filter(|at| at[1] > 1.1 && at[1] < 1.2);
            waist.map(|at| at[2]).fold(0.0, f32::max)
        };
        assert!(wide(1.0) > wide(0.0) + 0.02);
    }
}
