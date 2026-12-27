// SPDX-License-Identifier: GPL-3.0-only

//! Where a plant stands: what the graphics card knows of each one, whichever shape is drawn there.

use bevy::camera::primitives::Aabb;
use bevy::math::{Quat, Vec2, Vec3};
use nvengine_render::place::{TreeState, TuftState};

/// The numbers of one plant, in the order of `Stand` in `plants.wesl`: its place, its rotation, its width and height, its
/// colour, and its rank with a number of its own.
pub type Stand = [u32; 8];

/// So many plants of a kind that are near each other are drawn together. They come and go together too, and the further away
/// they are the fewer of them are drawn.
pub const PATCH: usize = 128;

/// A plant can be so many times as wide and as high as its shape.
const LARGEST: f32 = 128.0;
/// A colour can be made so many times as bright.
const BRIGHTEST: f32 = 2.0;

/// One plant before it is packed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plant {
    pub place: Vec3,
    pub rotation: Quat,
    /// How many times wider and higher it is than its shape.
    pub size: Vec2,
    /// By what its colours are multiplied. It is linear.
    pub colour: Vec3,
}

impl From<&TuftState> for Plant {
    fn from(tuft: &TuftState) -> Self {
        Self {
            place: tuft.place,
            rotation: tuft.rotation,
            size: Vec2::new(tuft.width, tuft.height),
            colour: tuft.colour,
        }
    }
}

impl From<&TreeState> for Plant {
    /// A tree has no rotation, and side by side they would all show the same side. So each one has a turn by its place.
    fn from(tree: &TreeState) -> Self {
        let turn = f32::from(own(tree.place)) / f32::from(u16::MAX);
        Self {
            place: tree.place,
            rotation: Quat::from_rotation_y(turn * std::f32::consts::TAU),
            size: tree.size,
            colour: Vec3::ONE,
        }
    }
}

/// Plants of one kind that are drawn together.
#[derive(Debug, Clone, PartialEq)]
pub struct Patch {
    /// There are [`PATCH`] of them. The places that are left over have the size 0, so nothing is seen there.
    pub stands: Vec<Stand>,
    /// How many plants it has.
    pub plants: usize,
    /// What it takes when nothing moves, for a shape that is as wide and as high as this.
    pub bounds: Aabb,
}

/// Puts the plants of a cell into patches of plants that are near each other. A shape reaches so far from its foot to the sides, and
/// so far up.
pub fn patches(plants: impl Iterator<Item = Plant>, reach: Vec2) -> Vec<Patch> {
    let sound = |plant: &Plant| {
        plant.place.is_finite() && plant.rotation.is_finite() && plant.size.is_finite()
    };
    let mut plants: Vec<Plant> = plants.filter(sound).collect();
    let mut patches = Vec::with_capacity(plants.len().div_ceil(PATCH));
    split(&mut plants, reach, &mut patches);
    patches
}

/// Halves the plants across their longer side until one patch is enough for each part. All patches but one are full.
fn split(plants: &mut [Plant], reach: Vec2, patches: &mut Vec<Patch>) {
    if plants.len() <= PATCH {
        if !plants.is_empty() {
            patches.push(patch(plants, reach));
        }
        return;
    }
    let half = (plants.len() / PATCH).div_ceil(2) * PATCH;
    let bounds = Aabb::enclosing(plants.iter().map(|plant| plant.place));
    let sides = bounds.unwrap_or_default().half_extents;
    if sides.x > sides.z {
        plants.select_nth_unstable_by(half, |one, other| one.place.x.total_cmp(&other.place.x));
    } else {
        plants.select_nth_unstable_by(half, |one, other| one.place.z.total_cmp(&other.place.z));
    }
    let (one, other) = plants.split_at_mut(half);
    split(one, reach, patches);
    split(other, reach, patches);
}

fn patch(near: &[Plant], reach: Vec2) -> Patch {
    let mut mixed: Vec<(u16, &Plant)> = near.iter().map(|one| (own(one.place), one)).collect();
    // Any part of them from the first one on is spread over the whole patch.
    mixed.sort_by_key(|(own, _)| *own);
    let count = u16::try_from(near.len()).unwrap_or(u16::MAX);
    let ranks = (0..count).map(|n| (f32::from(n) + 0.5) / f32::from(count));
    let mut stands: Vec<Stand> = ranks
        .zip(&mixed)
        .map(|(rank, (own, plant))| pack(plant, rank, *own))
        .collect();
    stands.resize(PATCH, [0; 8]);
    let corners = near.iter().flat_map(|plant| {
        // It may lean to any side, and what is wide on a slope reaches up and down with its sides.
        let out = (reach * plant.size.max(Vec2::ZERO)).length();
        [plant.place - out, plant.place + out]
    });
    Patch {
        stands,
        plants: near.len(),
        bounds: Aabb::enclosing(corners).unwrap_or_default(),
    }
}

/// A number that belongs to a place, and that says nothing about where it is.
fn own(place: Vec3) -> u16 {
    let mixed = place.to_array().into_iter().fold(1, |mixed: u32, at| {
        let mixed = (mixed ^ at.to_bits()).wrapping_mul(0x9e37_79b9);
        mixed ^ (mixed >> 15)
    });
    let mixed = mixed.wrapping_mul(0x9e37_79b9).to_be_bytes();
    // The upper half is mixed best.
    u16::from_be_bytes([mixed[0], mixed[1]])
}

fn pack(plant: &Plant, rank: f32, own: u16) -> Stand {
    let Plant {
        place,
        rotation,
        size,
        colour,
    } = *plant;
    let size = (size / LARGEST).to_array().map(part);
    let [x, y, z, w] = rotation.to_array().map(|side| part(side * 0.5 + 0.5));
    // The eye sees small differences between dark colours, so these get more of the 8 bits.
    let [red, green, blue] = colour.to_array().map(|colour| {
        let part = (colour / BRIGHTEST).clamp(0.0, 1.0).sqrt() * 255.0;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is from 0 to 255"
        )]
        let byte = part.round() as u8;
        byte
    });
    [
        place.x.to_bits(),
        place.y.to_bits(),
        place.z.to_bits(),
        two(size),
        two([x, y]),
        two([z, w]),
        u32::from_le_bytes([red, green, blue, 0]),
        two([part(rank), own]),
    ]
}

/// A number from 0 to 1 in 16 bits.
fn part(number: f32) -> u16 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is from 0 to 65535"
    )]
    let part = (number.clamp(0.0, 1.0) * f32::from(u16::MAX)).round() as u16;
    part
}

/// The first one has the lower bits, as `unpack2x16unorm` reads them.
fn two([first, second]: [u16; 2]) -> u32 {
    u32::from(first) | (u32::from(second) << 16)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plants in rows of 40, one metre apart.
    fn field(rows: u16) -> impl Iterator<Item = Plant> {
        (0..rows)
            .flat_map(|z| (0..40_u16).map(move |x| [x, z]))
            .map(|[x, z]| Plant {
                place: Vec3::new(f32::from(x) - 20.0, 3.0, f32::from(z)),
                rotation: Quat::IDENTITY,
                size: Vec2::ONE,
                colour: Vec3::ONE,
            })
    }

    #[test]
    fn a_patch_has_plants_that_are_near_each_other() {
        let patches = patches(field(40), Vec2::new(0.3, 0.4));
        assert_eq!(patches.len(), 1600_usize.div_ceil(PATCH));
        assert_eq!(
            patches.iter().map(|patch| patch.plants).sum::<usize>(),
            1600
        );
        for patch in &patches {
            assert_eq!(patch.stands.len(), PATCH);
            let half = patch.bounds.half_extents;
            // 128 of them are a square of 11.3 metres.
            assert!(half.x < 11.0 && half.z < 11.0, "{half}");
            assert!((half.y - 0.5).abs() < 1e-5);
            // Each of them is within the bounds, and the others are nowhere.
            let (stands, empty) = patch.stands.split_at(patch.plants);
            for stand in stands {
                let place = Vec3::from_slice(&[stand[0], stand[1], stand[2]].map(f32::from_bits));
                let away = (place - Vec3::from(patch.bounds.center)).abs();
                assert!(away.cmple(Vec3::from(half)).all());
            }
            assert!(empty.iter().all(|stand| *stand == [0; 8]));
        }
    }

    /// When only the first ones are drawn, there is no hole and no row in the grass.
    #[test]
    fn the_first_plants_of_a_patch_are_spread_over_all_of_it() {
        let patches = patches(field(40), Vec2::ONE);
        for patch in patches.iter().filter(|patch| patch.plants == PATCH) {
            let ranks: Vec<u32> = patch.stands.iter().map(|stand| stand[7] & 0xffff).collect();
            assert!(ranks.is_sorted() && ranks[0] < 512 && ranks[PATCH - 1] > 65_000);
            let quarter = &patch.stands[..PATCH / 4];
            let middle = Vec3::from(patch.bounds.center).x;
            let west = quarter
                .iter()
                .filter(|stand| f32::from_bits(stand[0]) < middle);
            let west = west.count();
            assert!((6..=26).contains(&west), "{west} of 32 are in one half");
        }
    }

    #[test]
    fn a_broken_number_leaves_its_plant_out_and_a_large_one_is_cut() {
        let good = field(1).next().unwrap();
        let broken = [
            Plant {
                place: Vec3::NAN,
                ..good
            },
            Plant {
                size: Vec2::new(1.0, f32::INFINITY),
                ..good
            },
        ];
        assert_eq!(patches(broken.into_iter(), Vec2::ONE), []);
        let large = Plant {
            size: Vec2::new(1.0, 1000.0),
            colour: Vec3::new(9.0, -1.0, f32::NAN),
            ..good
        };
        let stand = pack(&large, 0.0, 0);
        assert_eq!((stand[3] >> 16, stand[6]), (0xffff, 0x0000_00ff));
    }

    #[test]
    fn each_tree_has_a_turn_of_its_own_that_stays() {
        let tree = |x| TreeState {
            place: Vec3::new(x, 1.0, 2.0),
            size: Vec2::new(4.0, 9.0),
            part: bevy::math::Rect::new(0.0, 0.0, 1.0, 1.0),
        };
        let turn = |x| Plant::from(&tree(x)).rotation;
        assert_eq!(turn(1.0), turn(1.0));
        assert!(turn(1.0).angle_between(turn(2.0)) > 0.01);
    }
}
