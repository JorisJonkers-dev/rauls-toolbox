// SPDX-License-Identifier: GPL-3.0-only

//! The box around each part of a skin, by which the graphics card leaves out what is not in the picture.
//!
//! Bevy has a part for this, `DynamicSkinnedMeshBounds`. It writes every box in every frame, and a part whose box was written goes to
//! the card again. So everybody who was near went there in every frame, also who only stood there. Here a box is written when its bones
//! are.

use bevy::asset::Assets;
use bevy::camera::primitives::Aabb;
use bevy::ecs::system::{Query, Res, ResMut};
use bevy::mesh::skinning::{
    SkinnedMesh, SkinnedMeshInverseBindposes, entity_aabb_from_skinned_mesh_bounds,
};
use bevy::mesh::{Mesh, Mesh3d};
use bevy::transform::components::GlobalTransform;

use super::{Crowd, Worn};

/// Puts a box around each part of everybody who changed, where they are now.
pub fn put(
    mut crowd: ResMut<'_, Crowd>,
    meshes: Res<'_, Assets<Mesh>>,
    binds: Res<'_, Assets<SkinnedMeshInverseBindposes>>,
    places: Query<'_, '_, &GlobalTransform>,
    mut parts: Query<'_, '_, (&mut Aabb, &Mesh3d, &SkinnedMesh, &GlobalTransform)>,
) {
    let figures = crowd.figures.values_mut();
    let changed = figures.filter_map(|figure| {
        let changed = std::mem::take(&mut figure.changed);
        figure.worn.as_ref().filter(|_| changed)
    });
    for part in changed.flat_map(Worn::parts) {
        let Ok((mut around, mesh, skin, place)) = parts.get_mut(part) else {
            continue;
        };
        let both = meshes.get(mesh).zip(binds.get(&skin.inverse_bindposes));
        let new = both.and_then(|(mesh, binds)| {
            entity_aabb_from_skinned_mesh_bounds(&places, mesh, skin, binds, Some(place)).ok()
        });
        if let Some(new) = new {
            *around = new.into();
        }
    }
}
