// SPDX-License-Identifier: GPL-3.0-only

//! What the effects need of the camera, and only while they are on.
//!
//! Two folders can need the same, so none of them takes it away by itself: the other one may still use it. And nothing stays when
//! the last one goes off, because the original look is the picture without any of this.

use bevy::camera::Hdr;
use bevy::core_pipeline::prepass::{DepthPrepass, MotionVectorPrepass, NormalPrepass};
use bevy::ecs::bundle::Bundle;
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::{Has, With};
use bevy::ecs::system::{Commands, EntityCommands, Query, Res};
use bevy::render::renderer::RenderDevice;
use nvengine_render::Scene;
use nvengine_settings::Settings;
use nvengine_wgpu_seam::{CameraNeeds, SceneCamera};

use crate::image_space;
use crate::measure::{Asks, Folders};

/// What the camera has only for the effects.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
// state: presentation
pub struct Lent(CameraNeeds);

/// A camera, what is lent to it, and whether it has the depths, bright colours, the normals and the movement.
type Camera = (
    Entity,
    Option<&'static Lent>,
    Has<DepthPrepass>,
    Has<Hdr>,
    Has<NormalPrepass>,
    Has<MotionVectorPrepass>,
);

/// Gives the camera what the effects need that are on now and what the look of the place needs, and takes back what no other one
/// needs. What somebody else put on the camera stays, and so does what a part asks for in the resource [`CameraNeeds`].
#[allow(
    clippy::needless_pass_by_value,
    clippy::too_many_arguments,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn lend(
    mut commands: Commands<'_, '_>,
    cameras: Query<'_, '_, Camera, With<SceneCamera>>,
    folders: Res<'_, Folders>,
    settings: Res<'_, Settings>,
    asked: Res<'_, CameraNeeds>,
    asks: Res<'_, Asks>,
    device: Option<Res<'_, RenderDevice>>,
    scene: Option<Res<'_, Scene>>,
) {
    let CameraNeeds {
        depths,
        brighter_than_white,
        normals,
        movement,
    } = folders.need(&settings, &asks, device.as_deref());
    let brighter_than_white =
        brighter_than_white || scene.is_some_and(|scene| image_space::needs(&scene));
    for (camera, lent, has_depths, is_hdr, has_normals, has_movement) in &cameras {
        let old = lent.copied().unwrap_or_default();
        let mut camera = commands.entity(camera);
        let new = Lent(CameraNeeds {
            depths: turn::<DepthPrepass>(
                &mut camera,
                depths,
                [old.0.depths, has_depths, asked.depths],
            ),
            brighter_than_white: turn::<Hdr>(
                &mut camera,
                brighter_than_white,
                [old.0.brighter_than_white, is_hdr, asked.brighter_than_white],
            ),
            normals: turn::<NormalPrepass>(
                &mut camera,
                normals,
                [old.0.normals, has_normals, asked.normals],
            ),
            movement: turn::<MotionVectorPrepass>(
                &mut camera,
                movement,
                [old.0.movement, has_movement, asked.movement],
            ),
        });
        if new != old {
            camera.insert(new);
        }
    }
}

/// Puts a component on the camera or takes it off, and says whether it is lent now: whether this crate has to take it back.
fn turn<T: Bundle + Default>(
    camera: &mut EntityCommands<'_>,
    is_needed: bool,
    [is_lent, is_there, is_asked]: [bool; 3],
) -> bool {
    if is_needed && !is_there {
        camera.insert(T::default());
        return true;
    }
    if is_lent && !is_needed && !is_asked {
        camera.remove::<T>();
        return false;
    }
    is_lent
}

#[cfg(test)]
mod tests {
    use bevy::app::{App, Update};
    use nvengine_settings::{SettingDef, SettingKey, SettingValue, declare};

    use super::*;
    use crate::{Effect, add_folder};

    const GLOW: SettingKey<bool> = SettingKey::new("example.glow");
    const RAYS: SettingKey<bool> = SettingKey::new("example.rays");

    fn app() -> App {
        let mut app = App::new();
        for key in [GLOW, RAYS] {
            let def = SettingDef::switch(key, "Light", "Made up.", false);
            declare(&mut app, [def]);
        }
        let glow = Effect {
            switch: GLOW.name(),
            passes: |settings| settings.get(GLOW).then_some(&[]),
            needs: CameraNeeds {
                brighter_than_white: true,
                ..CameraNeeds::default()
            },
        };
        let rays = Effect {
            switch: RAYS.name(),
            passes: |settings| settings.get(RAYS).then_some(&[]),
            needs: CameraNeeds {
                brighter_than_white: true,
                depths: true,
                ..CameraNeeds::default()
            },
        };
        add_folder(&mut app, "eye", vec![glow]);
        add_folder(&mut app, "air", vec![rays]);
        app.init_resource::<CameraNeeds>()
            .init_resource::<Asks>()
            .add_systems(Update, lend);
        app
    }

    /// Switches both effects, and says whether the camera has the depths and the bright colours.
    fn has(app: &mut App, camera: Entity, [glow, rays]: [bool; 2]) -> [bool; 2] {
        let mut settings = app.world_mut().resource_mut::<Settings>();
        for (key, on) in [(GLOW, glow), (RAYS, rays)] {
            settings.set(key.name(), SettingValue::Bool(on)).unwrap();
        }
        app.update();
        let camera = app.world().entity(camera);
        [camera.contains::<DepthPrepass>(), camera.contains::<Hdr>()]
    }

    #[test]
    fn the_camera_has_what_the_effects_need_that_are_on_and_nothing_stays() {
        let mut app = app();
        let camera = app.world_mut().spawn(SceneCamera).id();
        for (on, want) in [
            ([false, false], [false, false]),
            ([true, true], [true, true]),
            // The other one still needs the bright colours.
            ([true, false], [false, true]),
            ([false, false], [false, false]),
            ([false, true], [true, true]),
            ([false, false], [false, false]),
        ] {
            assert_eq!(has(&mut app, camera, on), want, "{on:?}");
        }
    }

    #[test]
    fn what_somebody_else_put_there_stays() {
        let mut app = app();
        let camera = app.world_mut().spawn((SceneCamera, Hdr)).id();
        assert_eq!(has(&mut app, camera, [true, true]), [true, true]);
        // A part of the picture asks for the depths meanwhile.
        app.world_mut().resource_mut::<CameraNeeds>().depths = true;
        assert_eq!(has(&mut app, camera, [false, false]), [true, true]);
        app.world_mut().resource_mut::<CameraNeeds>().depths = false;
        assert_eq!(has(&mut app, camera, [false, false]), [false, true]);
    }

    #[test]
    fn the_normals_and_the_movement_are_lent_too() {
        const SHADE: SettingKey<bool> = SettingKey::new("example.shade");
        let mut app = app();
        let def = SettingDef::switch(SHADE, "Shade", "Made up.", false);
        declare(&mut app, [def]);
        let shade = Effect {
            switch: SHADE.name(),
            passes: |settings| settings.get(SHADE).then_some(&[]),
            needs: CameraNeeds {
                normals: true,
                movement: true,
                ..CameraNeeds::default()
            },
        };
        add_folder(&mut app, "shade", vec![shade]);
        let camera = app.world_mut().spawn(SceneCamera).id();
        let mut has = |on: bool| {
            let mut settings = app.world_mut().resource_mut::<Settings>();
            settings.set(SHADE.name(), SettingValue::Bool(on)).unwrap();
            app.update();
            let camera = app.world().entity(camera);
            [
                camera.contains::<NormalPrepass>(),
                camera.contains::<MotionVectorPrepass>(),
            ]
        };
        assert_eq!(has(false), [false, false]);
        assert_eq!(has(true), [true, true]);
        assert_eq!(has(false), [false, false]);
    }
}
