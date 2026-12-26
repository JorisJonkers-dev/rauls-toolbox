// SPDX-License-Identifier: GPL-3.0-only

//! The camera of the scene.

use bevy::camera::Hdr;
use bevy::core_pipeline::prepass::DepthPrepass;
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

/// What the parts need of the camera. It costs time and memory, so nothing of it is there until a part asks.
///
/// A part sets what it needs to true when its plugin is built, and never anything to false, because another part may need
/// it.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
// state: presentation
pub struct CameraNeeds {
    /// A picture of the depths, which a shader can read: how far away that is what a pixel shows.
    pub depths: bool,
    /// Colours that are brighter than white stay so until the picture is done.
    pub brighter_than_white: bool,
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
    }
}

#[cfg(test)]
mod tests {
    use bevy::app::{App, PostUpdate};

    use super::*;

    #[test]
    fn a_camera_gets_what_is_asked_for_before_and_after_it_is_there() {
        let mut app = App::new();
        app.init_resource::<CameraNeeds>()
            .add_systems(PostUpdate, equip);
        app.world_mut().resource_mut::<CameraNeeds>().depths = true;
        let camera = app.world_mut().spawn(SceneCamera).id();
        app.update();
        let has = |app: &App| {
            let camera = app.world().entity(camera);
            (camera.contains::<DepthPrepass>(), camera.contains::<Hdr>())
        };
        assert_eq!(has(&app), (true, false));

        app.world_mut()
            .resource_mut::<CameraNeeds>()
            .brighter_than_white = true;
        app.update();
        assert_eq!(has(&app), (true, true));
    }
}
