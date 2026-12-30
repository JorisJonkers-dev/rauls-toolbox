// SPDX-License-Identifier: GPL-3.0-only

//! Meshes out of plain pieces. A texture lies on each side with one number for a metre, so it has the same size everywhere.

use bevy::asset::RenderAssetUsages;
use bevy::math::{Quat, Vec3};
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};

use super::block::Block;

/// A mesh that is being put together.
#[derive(Debug, Default)]
pub struct Shape {
    places: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    corners: Vec<u32>,
    /// What stops light, one for each box and each flat piece.
    pub blocks: Vec<Block>,
}

impl Shape {
    /// A flat piece with four corners, against the clock as seen from its front. `metres` is how much of the texture a metre is.
    pub fn quad(&mut self, corners: [Vec3; 4], metres: f32) -> &mut Self {
        let [a, b, _, d] = corners;
        self.blocks.push(Block::flat([a, b, d]));
        self.side(corners, metres)
    }

    fn side(&mut self, corners: [Vec3; 4], metres: f32) -> &mut Self {
        let [a, b, _, d] = corners;
        let (across, up) = ((b - a).normalize_or_zero(), (d - a).normalize_or_zero());
        let normal = across.cross(up).normalize_or_zero();
        let up = normal.cross(across);
        let first = u32::try_from(self.places.len()).unwrap_or(u32::MAX);
        for corner in corners {
            self.places.push(corner.to_array());
            self.normals.push(normal.to_array());
            // By the place and not by the corner, so two pieces beside each other go on in one another.
            self.uv
                .push([corner.dot(across) * metres, -corner.dot(up) * metres]);
        }
        let two = [0, 1, 2, 0, 2, 3];
        self.corners.extend(two.map(|corner| first + corner));
        self
    }

    /// A flat piece with all of the texture on it, once. It takes the light like the ground below it, as leaves do from all sides.
    pub fn whole(&mut self, corners: [Vec3; 4]) -> &mut Self {
        self.side(corners, 1.0);
        let last = self.uv.len() - 4;
        self.uv[last..].copy_from_slice(&[[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]);
        self.normals[last..].fill([0.0, 1.0, 0.0]);
        self
    }

    /// A box with this middle and these sides, turned.
    pub fn block(&mut self, middle: Vec3, sides: Vec3, turned: Quat, metres: f32) -> &mut Self {
        let half = sides / 2.0;
        self.blocks.push(Block::new(middle, half, turned));
        let at = |x: f32, y: f32, z: f32| middle + turned * (half * Vec3::new(x, y, z));
        for [a, b, c, d] in [
            [[-1., -1., 1.], [1., -1., 1.], [1., 1., 1.], [-1., 1., 1.]],
            [
                [1., -1., -1.],
                [-1., -1., -1.],
                [-1., 1., -1.],
                [1., 1., -1.],
            ],
            [[1., -1., 1.], [1., -1., -1.], [1., 1., -1.], [1., 1., 1.]],
            [
                [-1., -1., -1.],
                [-1., -1., 1.],
                [-1., 1., 1.],
                [-1., 1., -1.],
            ],
            [[-1., 1., 1.], [1., 1., 1.], [1., 1., -1.], [-1., 1., -1.]],
            [
                [-1., -1., -1.],
                [1., -1., -1.],
                [1., -1., 1.],
                [-1., -1., 1.],
            ],
        ] {
            self.side([a, b, c, d].map(|[x, y, z]| at(x, y, z)), metres);
        }
        self
    }

    /// A box that stands straight, from its lowest to its highest corner.
    pub fn upright(&mut self, low: [f32; 3], high: [f32; 3], metres: f32) -> &mut Self {
        let [low, high] = [low, high].map(Vec3::from_array);
        self.block((low + high) / 2.0, high - low, Quat::IDENTITY, metres)
    }

    /// A thin bar from one place to another.
    pub fn bar(&mut self, from: Vec3, to: Vec3, thick: f32) -> &mut Self {
        let way = to - from;
        let turned = Quat::from_rotation_arc(Vec3::Z, way.normalize_or(Vec3::Z));
        let sides = Vec3::new(thick, thick, way.length());
        self.block((from + to) / 2.0, sides, turned, 1.0)
    }

    /// A round post that gets thinner to its top.
    pub fn post(&mut self, foot: Vec3, high: f32, [below, above]: [f32; 2]) -> &mut Self {
        const SIDES: usize = 10;
        #[allow(clippy::cast_precision_loss, reason = "there are ten of them")]
        let at = |side: usize, radius: f32, up: f32| {
            let turn = side as f32 / SIDES as f32 * std::f32::consts::TAU;
            foot + Vec3::new(turn.cos() * radius, up, -turn.sin() * radius)
        };
        for side in 0..SIDES {
            let next = side + 1;
            let corners = [
                at(side, below, 0.0),
                at(next, below, 0.0),
                at(next, above, high),
                at(side, above, high),
            ];
            self.side(corners, 1.0);
        }
        self
    }

    /// The mesh.
    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.places)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
        .with_inserted_indices(Indices::U32(self.corners))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_side_of_a_box_faces_away_from_its_middle() {
        let mut shape = Shape::default();
        let middle = Vec3::new(3.0, 2.0, -1.0);
        shape.block(
            middle,
            Vec3::new(1.0, 2.0, 3.0),
            Quat::from_rotation_y(0.4),
            1.0,
        );
        assert_eq!((shape.places.len(), shape.corners.len()), (24, 36));
        for (place, normal) in shape.places.iter().zip(&shape.normals) {
            let away = Vec3::from_array(*place) - middle;
            assert!(away.dot(Vec3::from_array(*normal)) > 0.0);
        }
    }
}
