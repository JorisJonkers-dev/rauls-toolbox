// SPDX-License-Identifier: GPL-3.0-only

//! What stops the light of a lamp in this place. In a game the solid things say it. Here the boxes do, out of which the shapes are made.

use bevy::math::{Mat3, Quat, Vec3};
use nvengine_assets::AlphaUse;
use nvengine_render::place::{LampState, WallsState};

use super::Piece;

/// A box, turned.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Block {
    middle: Vec3,
    half: Vec3,
    turned: Quat,
}

/// What is nearer to a lamp than this holds it, in metres.
const HOLDER: f32 = 0.35;

/// The boxes of a model that stop light. Light goes through a net and through dry twigs.
pub fn large(pieces: &[Piece]) -> Vec<Block> {
    let dense = pieces
        .iter()
        .filter(|(.., look)| look.alpha == AlphaUse::Opaque);
    let blocks = dense.flat_map(|(shape, ..)| &shape.blocks);
    blocks.filter(|block| block.is_large()).copied().collect()
}

impl Block {
    pub const fn new(middle: Vec3, half: Vec3, turned: Quat) -> Self {
        Self {
            middle,
            half,
            turned,
        }
    }

    /// A flat piece from a corner to the one across it and to the one above it.
    pub fn flat([corner, across, above]: [Vec3; 3]) -> Self {
        let (way, up) = (across - corner, above - corner);
        let x = way.normalize_or(Vec3::X);
        let z = way.cross(up).normalize_or(Vec3::Z);
        let y = z.cross(x);
        let half = Vec3::new(way.length(), up.dot(y), 0.02) / 2.0;
        Self {
            middle: corner + x * half.x + y * half.y,
            half,
            turned: Quat::from_mat3(&Mat3::from_cols(x, y, z)),
        }
    }

    /// The same box in the place, for a model that stands there and is turned.
    pub fn stands(self, place: Vec3, turned: Quat) -> Self {
        Self {
            middle: place + turned * self.middle,
            turned: turned * self.turned,
            ..self
        }
    }

    /// Whether it is large enough for a shadow that one sees. A wire and a beam are not.
    fn is_large(&self) -> bool {
        let mut sides = self.half.to_array();
        sides.sort_by(f32::total_cmp);
        sides[1] >= 0.15
    }

    /// How far it is from a place.
    fn away(&self, from: Vec3) -> f32 {
        let from = (self.turned.inverse() * (from - self.middle)).abs();
        (from - self.half).max(Vec3::ZERO).length()
    }

    /// How far it is from a place on the way to somewhere.
    fn on_the_way(&self, from: Vec3, way: Vec3) -> Option<f32> {
        let back = self.turned.inverse();
        let (from, way) = (back * (from - self.middle), back * way);
        let [one, other] = [-self.half, self.half].map(|corner| (corner - from) / way);
        let begins = one.min(other).max_element();
        let ends = one.max(other).min_element();
        (begins <= ends && begins > 0.0).then_some(begins)
    }
}

/// Where the light of a lamp ends among these boxes.
pub fn walls(blocks: &[Block], lamp: &LampState) -> WallsState {
    let is_near = |block: &&Block| (HOLDER..lamp.radius).contains(&block.away(lamp.place));
    let near = blocks.iter().filter(is_near);
    let near: Vec<_> = near.collect();
    let far = |way: Vec3| {
        let far = near
            .iter()
            .filter_map(|block| block.on_the_way(lamp.place, way));
        far.fold(lamp.radius, f32::min)
    };
    WallsState {
        far: WallsState::around(lamp.radius, far),
        share: 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_and_a_flat_piece_are_on_the_way_where_they_are_seen() {
        let turned = Quat::from_rotation_y(0.4);
        let block = Block::new(Vec3::ZERO, Vec3::new(2.0, 1.0, 0.5), Quat::IDENTITY);
        let block = block.stands(Vec3::new(1.0, 2.0, 3.0), turned);
        let from = Vec3::new(1.0, 2.0, 3.0) + turned * Vec3::Z * 5.0;
        let to_it = turned * Vec3::NEG_Z;
        let far = block.on_the_way(from, to_it).unwrap();
        assert!((far - 4.5).abs() < 1e-4, "{far}");
        assert_eq!(block.on_the_way(from, -to_it), None);
        assert_eq!(block.on_the_way(from, turned * Vec3::X), None);
        assert!((block.away(from) - 4.5).abs() < 1e-4);

        let corners = [[1.0, 0.0, 0.0], [4.0, 0.0, 0.0], [1.0, 2.0, 2.0]];
        let flat = Block::flat(corners.map(Vec3::from));
        let far = |x: f32, y: f32| flat.on_the_way(Vec3::new(x, y, 5.0), Vec3::NEG_Z);
        assert!((far(2.0, 1.0).unwrap() - 4.0).abs() < 0.02);
        assert_eq!([far(0.9, 1.0), far(4.1, 1.0), far(2.0, 2.1)], [None; 3]);
        assert!(flat.is_large());
        let beam = Block::new(Vec3::ZERO, Vec3::new(4.0, 0.12, 0.1), Quat::IDENTITY);
        assert!(!beam.is_large());
    }
}
