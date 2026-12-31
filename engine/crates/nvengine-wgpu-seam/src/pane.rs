// SPDX-License-Identifier: GPL-3.0-only

//! A pane before the camera that shows the [normals](crate::normals) or the [movement](crate::movement) as colours.
//!
//! It is for tests, and for whoever builds a part with one of the two and wants to look at it. No program for players has it.
//!
//! The camera has to draw its colours as they are, without a tone of its own. That of [`alone`](crate::alone) and that of the
//! backend do so.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::app::{App, Plugin, Update};
use bevy::asset::{Asset, Assets, Handle, RenderAssetUsages, embedded_asset};
use bevy::camera::visibility::{NoFrustumCulling, Visibility};
use bevy::ecs::component::Component;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::schedule::common_conditions::resource_changed;
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::material::AlphaMode;
use bevy::math::{Vec2, Vec3, Vec4};
use bevy::mesh::{Mesh, Mesh3d, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey, MeshMaterial3d};
use bevy::reflect::TypePath;
use bevy::render::render_resource::{
    AsBindGroup, CompareFunction, DepthBiasState, RenderPipelineDescriptor,
    SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use crate::{CameraNeeds, PartSystems, ReadyMaterialPlugin, mixture};

/// What the pane shows. As soon as it is one of the two, the camera is asked for it, and that stays so.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
// state: presentation
pub enum Shows {
    /// The pane is not there.
    #[default]
    Nothing,
    /// The normals. East is red, up is green and south is blue. The sky, which has none, is grey.
    Normals,
    /// The movement. To the right is red and down is green, and what stands still has half of both. The number is the movement
    /// that is as bright as it gets.
    Movement(f32),
}

impl Shows {
    /// The normal that a pixel of the pane shows, to about a hundredth.
    #[must_use]
    pub fn normal(pixel: [u8; 4]) -> Vec3 {
        let [red, green, blue, _] = pixel.map(from_colour);
        Vec3::new(red, green, blue)
    }

    /// The movement that a pixel of the pane shows, to about a two hundredth of the largest one.
    #[must_use]
    pub fn movement(most: f32, pixel: [u8; 4]) -> Vec2 {
        let [red, green, ..] = pixel.map(from_colour);
        Vec2::new(red, green) * most
    }
}

/// From a number of a pixel to one from -1 to 1.
fn from_colour(number: u8) -> f32 {
    f32::from(number) / 127.5 - 1.0
}

/// Adds the pane. It shows nothing until somebody says what.
#[derive(Debug, Clone, Copy, Default)]
pub struct PanePlugin;

impl Plugin for PanePlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "pane.wesl");
        app.init_resource::<Shows>()
            .add_plugins(ReadyMaterialPlugin::<Pane>::default())
            .add_systems(
                Update,
                show.in_set(PartSystems).run_if(resource_changed::<Shows>),
            );
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct Pane {
    #[uniform(0)]
    reach: Vec4,
}

impl Material for Pane {
    fn vertex_shader() -> ShaderRef {
        "embedded://nvengine_wgpu_seam/pane.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://nvengine_wgpu_seam/pane.wesl".into()
    }

    /// It is drawn after all that is in the two pictures, and is in none of them.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    /// Over everything else that one can see through. The order goes by the distance, and nothing is this much closer.
    fn depth_bias(&self) -> f32 {
        1.0e7
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let corner = Mesh::ATTRIBUTE_POSITION.at_shader_location(0);
        descriptor.vertex.buffers = vec![layout.0.get_layout(&[corner])?];
        mixture::draw(descriptor, key.mesh_key);
        if let Some(depth) = &mut descriptor.depth_stencil {
            depth.depth_compare = Some(CompareFunction::Always);
            depth.bias = DepthBiasState::default();
        }
        Ok(())
    }
}

/// The mark of the pane.
#[derive(Component)]
// state: presentation
struct IsPane;

fn show(
    mut commands: Commands<'_, '_>,
    shows: Res<'_, Shows>,
    mut needs: ResMut<'_, CameraNeeds>,
    mut panes: Query<'_, '_, (&MeshMaterial3d<Pane>, &mut Visibility), With<IsPane>>,
    mut meshes: ResMut<'_, Assets<Mesh>>,
    mut materials: ResMut<'_, Assets<Pane>>,
) {
    let reach = match *shows {
        Shows::Nothing => {
            for (_, mut visibility) in &mut panes {
                *visibility = Visibility::Hidden;
            }
            return;
        }
        Shows::Normals => {
            needs.normals = true;
            0.0
        }
        Shows::Movement(most) => {
            needs.movement = true;
            most
        }
    };
    let reach = Vec4::splat(reach);
    if let Some((material, mut visibility)) = panes.iter_mut().next() {
        *visibility = Visibility::Visible;
        // Only when it is another one. A material that is marked as changed is prepared anew and leaves the phase
        // of the view, and comes back only when that has happened. Who puts the same `Shows` in again would drop
        // the pane out of one picture by chance.
        if materials
            .get(&material.0)
            .is_some_and(|pane| pane.reach != reach)
        {
            materials
                .get_mut(&material.0)
                .expect("the pane is there")
                .reach = reach;
        }
        return;
    }
    let mesh: Handle<Mesh> = meshes.add(whole());
    commands.spawn((
        IsPane,
        Mesh3d(mesh),
        MeshMaterial3d(materials.add(Pane { reach })),
        NoFrustumCulling,
    ));
}

/// A triangle that covers the whole picture, in places of the picture.
fn whole() -> Mesh {
    let corners = vec![[-1.0, -1.0, 0.0], [3.0, -1.0, 0.0], [-1.0, 3.0, 0.0]];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
}

#[cfg(test)]
mod tests {
    use bevy::app::{App, Update};
    use bevy::asset::{AssetApp, AssetEvent, AssetPlugin};
    use bevy::ecs::message::MessageReader;
    use bevy::ecs::resource::Resource;
    use bevy::ecs::schedule::IntoScheduleConfigs;
    use bevy::ecs::schedule::common_conditions::resource_changed;
    use bevy::ecs::system::ResMut;

    use super::*;

    /// How often the material of the pane has been marked as changed since the test began.
    #[derive(Resource, Default)]
    struct Changes(usize);

    fn count(
        mut events: MessageReader<'_, '_, AssetEvent<Pane>>,
        mut changes: ResMut<'_, Changes>,
    ) {
        for event in events.read() {
            if matches!(event, AssetEvent::Modified { .. }) {
                changes.0 += 1;
            }
        }
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(AssetPlugin::default());
        app.init_asset::<Pane>()
            .init_asset::<Mesh>()
            .init_resource::<CameraNeeds>()
            .init_resource::<Shows>()
            .init_resource::<Changes>()
            .add_systems(
                Update,
                (count, show.run_if(resource_changed::<Shows>)).chain(),
            );
        let mut app = app;
        // The pane, as `show` leaves it after it has made it.
        let pane = Pane {
            reach: Vec4::splat(0.0),
        };
        let material = app.world_mut().resource_mut::<Assets<Pane>>().add(pane);
        let pane = (
            IsPane,
            Mesh3d(Handle::<Mesh>::default()),
            MeshMaterial3d(material),
            Visibility::Visible,
        );
        app.world_mut().spawn(pane);
        app
    }

    /// Whoever puts the same `Shows` in again leaves the pane alone. A material that is marked as changed is
    /// prepared anew and leaves the phase of the view, and is back only in the picture after that.
    #[test]
    fn the_same_shows_again_leaves_the_material_of_the_pane_alone() {
        let mut app = app();
        // The events of one picture are read in the next one, so each one has two pictures.
        let shows = |app: &mut App, shows: Shows| {
            app.world_mut().insert_resource(shows);
            app.update();
            app.update();
        };
        let changes = |app: &App| app.world().resource::<Changes>().0;
        shows(&mut app, Shows::Movement(0.25));
        assert_eq!(changes(&app), 1, "it says what it shows");
        shows(&mut app, Shows::Movement(0.25));
        assert_eq!(
            changes(&app),
            1,
            "the same `Shows` marks nothing as changed"
        );
        shows(&mut app, Shows::Movement(0.5));
        assert_eq!(changes(&app), 2, "another one does");
        shows(&mut app, Shows::Normals);
        assert_eq!(changes(&app), 3, "so does the normals");
    }
}
