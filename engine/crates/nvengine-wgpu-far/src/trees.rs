// SPDX-License-Identifier: GPL-3.0-only

//! The far trees: two crossed pictures for each, and one mesh for all of a block.
//!
//! How the game draws them is not known, so all of it is a choice of this engine: that there are two pictures, which way each
//! tree is turned, and that it is as bright as flat ground.

use std::collections::BTreeMap;
use std::f32::consts::FRAC_PI_2;

use bevy::asset::{Assets, RenderAssetUsages};
use bevy::camera::primitives::MeshAabb;
use bevy::camera::visibility::Visibility;
use bevy::ecs::entity::Entity;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Commands, Res, ResMut};
use bevy::image::Image;
use bevy::light::NotShadowCaster;
use bevy::math::{Quat, Rect, Vec2, Vec3};
use bevy::mesh::{Indices, Mesh, Mesh3d, MeshTag, PrimitiveTopology};
use bevy::pbr::MeshMaterial3d;
use bevy::transform::components::Transform;
use nvengine_assets::{AssetLoader, TextureKind};
use nvengine_render::Scene;
use nvengine_render::place::{FarId, TreeState};
use nvengine_wgpu_seam::ViewBuffer;

use crate::blocks::{Drawing, FAINT, ONCE, tag_of};
use crate::material::{FarMaterial, Look};
use crate::near::NearGround;

/// The far trees that are drawn.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Trees {
    blocks: BTreeMap<FarId, (Entity, usize)>,
}

impl Trees {
    /// How many trees are drawn.
    #[must_use]
    pub fn drawn(&self) -> usize {
        self.blocks.values().map(|(_, trees)| trees).sum()
    }
}

/// Draws the trees that are new in the scene, and lets go of those that are not there any more.
pub fn draw(
    mut commands: Commands<'_, '_>,
    scene: Res<'_, Scene>,
    mut trees: ResMut<'_, Trees>,
    mut images: AssetLoader<'_, Image>,
    mut meshes: ResMut<'_, Assets<Mesh>>,
    mut materials: ResMut<'_, Assets<FarMaterial>>,
    (view, near): (Res<'_, ViewBuffer>, Res<'_, NearGround>),
) {
    if off("woods") {
        return;
    }
    let tracked = &scene.frame().place.far_trees;
    for id in tracked.changed() {
        if let Some((gone, _)) = trees.blocks.remove(&id) {
            commands.entity(gone).despawn();
        }
        let Some(state) = tracked.current(id) else {
            continue;
        };
        let Some((from, mesh)) = mesh(&state.trees) else {
            continue;
        };
        let Some(bounds) = mesh.get_aabb() else {
            continue;
        };
        // One list has the pictures of all materials, so one for each block costs no draw call of its own.
        let material = materials.add(FarMaterial {
            view: view.0.clone(),
            near: near.buffer.clone(),
            colours: images.load(&state.picture, TextureKind::ColourTo(ONCE)),
            directions: None,
            look: Look {
                is_land: false,
                is_cut: false,
                has_holes: true,
            },
        });
        let entity = commands.spawn((
            Drawing,
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material),
            MeshTag::new(tag_of(FAINT)),
            Transform::from_translation(from),
            Visibility::default(),
            bounds,
            NotShadowCaster,
        ));
        trees.blocks.insert(id, (entity.id(), state.trees.len()));
    }
}

/// All of these trees in one mesh, and the place from which it counts. A tree that a damaged file puts nowhere is left out.
fn mesh(trees: &[TreeState]) -> Option<(Vec3, Mesh)> {
    let is_sound = |tree: &&TreeState| {
        let Rect { min, max } = tree.part;
        let numbers = [tree.size, min, max];
        tree.place.is_finite() && numbers.iter().all(|number| number.is_finite())
    };
    let trees: Vec<&TreeState> = trees.iter().filter(is_sound).collect();
    let from = trees.first()?.place;
    let corners = trees.iter().flat_map(|tree| corners(tree, from));
    let (places, uvs): (Vec<Vec3>, Vec<Vec2>) = corners.unzip();
    let first = (0..places.len()).step_by(4);
    // Each picture is seen from both sides.
    let triangles = first.flat_map(|first| {
        let first = u32::try_from(first).unwrap_or(u32::MAX - 4);
        [0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2].map(|corner| first + corner)
    });
    let triangles = triangles.collect();
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; places.len()])
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(triangles));
    Some((from, mesh))
}

/// The four corners of each of its two pictures, and where the picture is read.
fn corners(tree: &TreeState, from: Vec3) -> [(Vec3, Vec2); 8] {
    let foot = tree.place - from;
    let Rect { min, max } = tree.part;
    let at = |number: u8| {
        let turn = turn(tree.place) + if number < 4 { 0.0 } else { FRAC_PI_2 };
        let [right, up] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]][usize::from(number % 4)];
        let along = Quat::from_rotation_y(turn) * Vec3::X * tree.size.x;
        (
            foot + along * (right - 0.5) + Vec3::Y * tree.size.y * up,
            Vec2::new(
                min.x + (max.x - min.x) * right,
                max.y - (max.y - min.y) * up,
            ),
        )
    };
    [0, 1, 2, 3, 4, 5, 6, 7].map(at)
}

/// A far tree has no rotation, and side by side they would all show the same side. So each one is turned by its place.
fn turn(place: Vec3) -> f32 {
    // A few metres to the side turn it by any angle, and a place has the same one in each run.
    (place.x * 12.9 + place.z * 78.2) % std::f32::consts::TAU
}

#[cfg(test)]
mod tests {
    use bevy::mesh::VertexAttributeValues;

    use super::*;

    fn tree(east: f32, size: Vec2) -> TreeState {
        TreeState {
            place: Vec3::new(east, 7.0, 3.0),
            size,
            part: Rect::new(0.25, 0.5, 0.5, 1.0),
        }
    }

    #[test]
    fn a_tree_is_as_high_and_as_wide_as_its_file_says_and_stands_on_its_foot() {
        let trees = [
            tree(100.0, Vec2::new(4.0, 6.0)),
            tree(150.0, Vec2::new(2.0, 3.0)),
        ];
        let (from, mesh) = mesh(&trees).expect("there are two");
        assert_eq!(from, trees[0].place);
        assert_eq!(mesh.count_vertices(), 16);
        assert_eq!(mesh.indices().map(Indices::len), Some(48));
        let Some(VertexAttributeValues::Float32x3(places)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("a mesh has places")
        };
        for (corners, tree) in places.chunks(4).zip([0, 0, 1, 1]) {
            let tree = trees[tree];
            let [low, other, high, _] = [0, 1, 2, 3].map(|n| from + Vec3::from(corners[n]));
            assert!((low.midpoint(other) - tree.place).length() < 1e-4);
            assert!((low.distance(other) - tree.size.x).abs() < 1e-4);
            assert!((high.y - tree.place.y - tree.size.y).abs() < 1e-4);
        }
    }

    #[test]
    fn a_tree_that_stands_nowhere_is_left_out() {
        let trees = [tree(f32::NAN, Vec2::ONE), tree(1.0, Vec2::ONE)];
        let (_, mesh_of_one) = mesh(&trees).expect("one of them is sound");
        assert_eq!(mesh_of_one.count_vertices(), 8);
        assert!(mesh(&trees[..1]).is_none());
        assert!(mesh(&[]).is_none());
    }
}

/// Only for a trial.
pub fn off(name: &str) -> bool {
    std::env::args().any(|word| word.starts_with("drawn::off") && word.contains(name))
}
