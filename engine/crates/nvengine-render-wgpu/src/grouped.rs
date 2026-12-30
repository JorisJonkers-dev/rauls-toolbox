// SPDX-License-Identifier: GPL-3.0-only

//! What is mixed with what is behind it is drawn in few calls.
//!
//! Such things are drawn from the farthest to the nearest, because one that is seen through another has to be there first. Two of
//! them share a call only when they follow each other and are of one kind: they have the same shader, and their data lie together.
//! Outside things of some twenty kinds alternate, so nearly each of them would be a call.
//!
//! The order matters only between things that cover each other in the picture. So this moves a thing forward to the last one of its
//! kind, unless it may cover one of those that it passes. The picture stays the same to the last bit.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::app::App;
use bevy::core_pipeline::core_3d::Transparent3d;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Local, Query, Res, ResMut};
use bevy::math::{Vec3A, Vec4};
use bevy::pbr::{
    MeshCullingDataBuffer, MeshFlags, MeshInputUniform, MeshUniform, RenderMeshInstances,
};
use bevy::render::batching::gpu_preprocessing::BatchedInstanceBuffers;
use bevy::render::mesh::allocator::{MeshAllocator, MeshSlabs};
use bevy::render::render_phase::{
    DrawFunctionId, PhaseItem, ViewSortedRenderPhases, sort_phase_system,
};
use bevy::render::render_resource::CachedRenderPipelineId;
use bevy::render::view::ExtractedView;
use bevy::render::{Render, RenderApp, RenderSystems};

/// A thing passes at most so many others. Farther ahead it hardly finds one of its kind that it did not find before.
const PASSES: usize = 128;
/// A thing is taken to be so much larger than its box, in metres, because the wind moves some.
const MORE: f32 = 0.25;

/// What things have in common that one call draws.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Kind {
    pipeline: CachedRenderPipelineId,
    draw: DrawFunctionId,
    materials: u32,
    slabs: MeshSlabs,
}

/// The part of the picture that a thing can cover: a cone from the camera. Its middle is a way of the length 1.
#[derive(Debug, Clone, Copy)]
struct Cone {
    way: Vec3A,
    /// The sine and the cosine of the angle between its middle and its side.
    side: [f32; 2],
}

/// A thing of a list. Nothing is known of one that is no mesh: it shares no call, and may cover everything.
#[derive(Debug, Clone, Copy)]
struct Thing<K> {
    kind: Option<K>,
    cone: Option<Cone>,
}

/// Lets what is mixed be drawn in few calls.
pub fn add(app: &mut App) {
    if let Some(drawing) = app.get_sub_app_mut(RenderApp) {
        let groups = group
            .in_set(RenderSystems::PhaseSort)
            .after(sort_phase_system::<Transparent3d>);
        drawing.add_systems(Render, groups);
    }
}

/// Moves the things of each list that is in order to others of their kind.
fn group(
    views: Query<'_, '_, &ExtractedView>,
    mut lists: ResMut<'_, ViewSortedRenderPhases<Transparent3d>>,
    meshes: Res<'_, RenderMeshInstances>,
    slabs: Res<'_, MeshAllocator>,
    places: Option<Res<'_, BatchedInstanceBuffers<MeshUniform, MeshInputUniform>>>,
    boxes: Option<Res<'_, MeshCullingDataBuffer>>,
    mut things: Local<'_, Vec<Thing<Kind>>>,
) {
    let (Some(places), Some(boxes)) = (places, boxes) else {
        // Then the processor draws each thing by itself.
        return;
    };
    for view in &views {
        let Some(list) = lists.get_mut(&view.retained_view_entity) else {
            continue;
        };
        let eye = view.world_from_view.translation_vec3a();
        things.clear();
        things.extend(list.items.values().map(|item| {
            let nothing = Thing {
                kind: None,
                cone: None,
            };
            let Some(mesh) = meshes.render_mesh_queue_data(item.main_entity()) else {
                return nothing;
            };
            let Some(slabs) = slabs.mesh_slabs(&mesh.mesh_asset_id()) else {
                return nothing;
            };
            let kind = Kind {
                pipeline: item.pipeline,
                draw: item.draw_function,
                materials: mesh.material_bindings_index().group.0,
                slabs,
            };
            let number = mesh.current_uniform_index.0;
            // `get` would go through the numbers of all things that are gone, for each one. This one is not gone.
            let held = places.current_input_buffer.buffer().len().min(boxes.len());
            let place = (number < held).then(|| places.current_input_buffer.get_unchecked(number));
            // The box of one that is never left out says nothing about where it is.
            let place =
                place.filter(|place| place.flags & MeshFlags::NO_FRUSTUM_CULLING.bits() == 0);
            let cone = place.and_then(|place| {
                let own = boxes.get(number);
                Cone::around(
                    eye,
                    place.world_from_local,
                    own.aabb_center,
                    own.aabb_half_extents,
                )
            });
            Thing {
                kind: mesh.should_batch().then_some(kind),
                cone,
            }
        }));
        let order = order(&things);
        if order.is_sorted() {
            continue;
        }
        let mut items: Vec<_> = std::mem::take(&mut list.items)
            .into_iter()
            .map(Some)
            .collect();
        let items = order.into_iter().filter_map(|number| items[number].take());
        list.items.extend(items);
    }
}

impl Cone {
    /// The cone around a box, or nothing when the camera is in it. The box has a middle and half a size, and three rows of numbers
    /// put it into the world.
    fn around(eye: Vec3A, rows: [Vec4; 3], middle: Vec4, half: Vec4) -> Option<Self> {
        let middle = middle.truncate().extend(1.0);
        let to = Vec3A::from(rows.map(|row| row.dot(middle))) - eye;
        let corner = Vec3A::from(rows.map(|row| row.abs().dot(half.truncate().extend(0.0))));
        let (distance, radius) = (to.length(), corner.length() + MORE);
        let sine = radius / distance;
        (sine < 1.0 && corner != Vec3A::ZERO).then(|| Self {
            way: to / distance,
            side: [sine, (1.0 - sine * sine).sqrt()],
        })
    }

    /// Whether both have a place of the picture in common.
    fn meets(&self, other: &Self) -> bool {
        let ([a, b], [c, d]) = (self.side, other.side);
        // They are apart when the angle between them is larger than both their own. Two of less than 90 degrees make less than 180.
        self.way.dot(other.way) >= b * d - a * c
    }
}

/// The order in which things of one kind follow each other as much as they can. Two that meet stay in their order.
fn order<K: PartialEq>(things: &[Thing<K>]) -> Vec<usize> {
    let mut groups: Vec<(Option<&K>, Vec<usize>)> = Vec::new();
    for (number, thing) in things.iter().enumerate() {
        let mut passed = 0;
        let mut found = None;
        for (at, (kind, group)) in groups.iter().enumerate().rev() {
            if thing.kind.is_some() && *kind == thing.kind.as_ref() {
                found = Some(at);
                break;
            }
            passed += group.len();
            let meets = |other: &usize| match (&thing.cone, &things[*other].cone) {
                (Some(cone), Some(other)) => cone.meets(other),
                _ => true,
            };
            if passed > PASSES || group.iter().any(meets) {
                break;
            }
        }
        match found {
            Some(at) => groups[at].1.push(number),
            None => groups.push((thing.kind.as_ref(), vec![number])),
        }
    }
    groups.into_iter().flat_map(|(_, group)| group).collect()
}

#[cfg(test)]
mod tests;
