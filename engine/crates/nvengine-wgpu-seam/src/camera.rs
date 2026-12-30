// SPDX-License-Identifier: GPL-3.0-only

//! The camera of the scene.

use bevy::camera::Hdr;
use bevy::core_pipeline::prepass::{DepthPrepass, MotionVectorPrepass, NormalPrepass};
use bevy::ecs::change_detection::DetectChanges;
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Commands, Query, Res};
use bevy::ecs::world::Ref;

/// The mark of the camera through which the scene is seen. Whoever makes the camera puts it on.
#[derive(Component, Debug, Clone, Copy, Default)]
// state: presentation
pub struct SceneCamera;

/// The mark of a second camera that stands near the one of the scene and looks the same way, as that of a mirror image does. It has
/// no maps of the sun's shadows of its own, but looks into those of the scene.
#[derive(Component, Debug, Clone, Copy, Default)]
// state: presentation
pub struct SharesShadows;

/// What the parts need of the camera. It costs time and memory, so nothing of it is there until a part asks.
///
/// A part sets what it needs to true when its plugin is built, and never anything to false, because another part may need
/// it. A part that can be switched off gives a need back in its own way, as `nvengine-wgpu-screen` does.
///
/// The camera of a mirror image or of a menu is no camera of the scene, and gets none of this.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each of them is one thing that a part needs or does not need"
)]
// state: presentation
pub struct CameraNeeds {
    /// A picture of the depths, which a shader can read: how far away that is what a pixel shows.
    pub depths: bool,
    /// Colours that are brighter than white stay so until the picture is done.
    pub brighter_than_white: bool,
    /// A picture of the [normals](crate::normals): where that faces what a pixel shows.
    pub normals: bool,
    /// A picture of the [movement](crate::movement): how far that came since the last picture what a pixel shows.
    pub movement: bool,
}

/// Gives a new camera what the parts need, and every camera what a part asks for later.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn equip(
    mut commands: Commands<'_, '_>,
    needs: Res<'_, CameraNeeds>,
    cameras: Query<'_, '_, (Entity, Ref<'_, SceneCamera>)>,
) {
    let CameraNeeds {
        depths,
        brighter_than_white,
        normals,
        movement,
    } = *needs;
    for (camera, mark) in &cameras {
        if !mark.is_added() && !needs.is_changed() {
            continue;
        }
        let mut camera = commands.entity(camera);
        if depths {
            camera.insert(DepthPrepass);
        }
        if brighter_than_white {
            camera.insert(Hdr);
        }
        if normals {
            camera.insert(NormalPrepass);
        }
        if movement {
            camera.insert(MotionVectorPrepass);
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::app::{App, PostUpdate};

    use super::*;

    /// Whether the camera has the depths, bright colours, the normals and the movement.
    fn has(app: &App, camera: Entity) -> [bool; 4] {
        let camera = app.world().entity(camera);
        [
            camera.contains::<DepthPrepass>(),
            camera.contains::<Hdr>(),
            camera.contains::<NormalPrepass>(),
            camera.contains::<MotionVectorPrepass>(),
        ]
    }

    #[test]
    fn a_camera_gets_what_is_asked_for_before_and_after_it_is_there() {
        let mut app = App::new();
        app.init_resource::<CameraNeeds>()
            .add_systems(PostUpdate, equip);
        app.world_mut().resource_mut::<CameraNeeds>().depths = true;
        let camera = app.world_mut().spawn(SceneCamera).id();
        // That of a mirror image, for example.
        let other = app.world_mut().spawn_empty().id();
        app.update();
        assert_eq!(has(&app, camera), [true, false, false, false]);

        let ask: [fn(&mut CameraNeeds); 3] = [
            |needs| needs.brighter_than_white = true,
            |needs| needs.normals = true,
            |needs| needs.movement = true,
        ];
        let want = [
            [true, true, false, false],
            [true, true, true, false],
            [true; 4],
        ];
        for (ask, want) in ask.into_iter().zip(want) {
            ask(&mut app.world_mut().resource_mut::<CameraNeeds>());
            app.update();
            assert_eq!(has(&app, camera), want);
        }
        assert_eq!(has(&app, other), [false; 4]);
    }

    #[test]
    fn a_camera_has_nothing_that_no_part_asks_for() {
        let mut app = App::new();
        app.init_resource::<CameraNeeds>()
            .add_systems(PostUpdate, equip);
        let camera = app.world_mut().spawn(SceneCamera).id();
        app.update();
        assert_eq!(has(&app, camera), [false; 4]);
    }
}
