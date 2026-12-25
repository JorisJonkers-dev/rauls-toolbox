// SPDX-License-Identifier: GPL-3.0-only

//! From the components of the mirrors to the scene of a frame.

use std::collections::HashMap;

use bevy::ecs::entity::Entity;
use bevy::ecs::lifecycle::RemovedComponents;
use bevy::ecs::query::Changed;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Local, Query, Res, ResMut, SystemParam};
use bevy::transform::components::Transform;
use nvengine_loop::Frame;
use nvengine_mirror::RowHistory;
use nvengine_world::axes::to_bevy;
use nvengine_world::{PlacedReference, ReferenceMirror};

use crate::frame::{CameraState, InstanceId, MeshState, SceneFrame};
use crate::sky::Sky;

/// The scene of this frame, to read it. It is made in
/// [`Stage::Present`](nvengine_loop::Stage::Present).
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Scene(SceneFrame);

impl Scene {
    /// What is drawn.
    #[must_use]
    pub const fn frame(&self) -> &SceneFrame {
        &self.0
    }
}

/// Makes a [`SceneFrame`] from what the mirrors show. It can only read what they wrote.
#[derive(SystemParam)]
pub struct SceneBuilder<'w, 's> {
    frame: Res<'w, Frame>,
    camera: Res<'w, CameraState>,
    sky: Res<'w, Sky>,
    /// The mirror writes the place of a reference whenever its last two rows are others than
    /// before. Between two ticks it does so too, and then the scene sees that both are the same.
    placed: Query<'w, 's, (Entity, &'static PlacedReference), Changed<Transform>>,
    rows: Res<'w, RowHistory<ReferenceMirror>>,
    gone: RemovedComponents<'w, 's, PlacedReference>,
    /// What the entities show, because nothing can be read of one that is gone.
    shown: Local<'s, HashMap<Entity, InstanceId>>,
}

impl SceneBuilder<'_, '_> {
    /// Brings the scene of the last frame up to date.
    fn collect(&mut self, scene: &mut SceneFrame) {
        scene.fraction = self.frame.fraction;
        scene.camera = *self.camera;
        scene.sky.clone_from(&self.sky.0);
        scene.meshes.begin();
        // A load gives a reference a new entity, so the old one goes first.
        for entity in self.gone.read() {
            if let Some(id) = self.shown.remove(&entity) {
                scene.meshes.remove(id);
            }
        }
        for (entity, reference) in &self.placed {
            let states = [
                self.rows.previous(reference.id),
                self.rows.current(reference.id),
            ];
            let states = states.map(|row| {
                let row = row.expect("the mirror keeps the rows of what it shows");
                Some(MeshState {
                    model: row.model.clone()?,
                    place: to_bevy(row.position.xyz()),
                })
            });
            let id = InstanceId(reference.id);
            let [Some(previous), Some(current)] = states else {
                scene.meshes.remove(id);
                continue;
            };
            self.shown.insert(entity, id);
            scene.meshes.set(id, previous, current);
        }
    }
}

/// Makes the scene of this frame.
pub fn build(mut builder: SceneBuilder<'_, '_>, mut scene: ResMut<'_, Scene>) {
    builder.collect(&mut scene.0);
}
