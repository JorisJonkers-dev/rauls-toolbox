// SPDX-License-Identifier: GPL-3.0-only

//! What the settings and the place make of the camera of the scene.

use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::system::{Commands, Query, Res};
use bevy::render::RenderApp;
use bevy::render::extract_component::ExtractComponent;
use nvengine_settings::Settings;
use nvengine_wgpu_seam::SceneCamera;

use super::{FILMIC, TONE_MAPPING};

/// What the eye does now. It is on the camera only while there is something to do.
#[derive(Component, ExtractComponent, Debug, Clone, Copy, PartialEq, Default)]
#[extract_app(RenderApp)]
// state: presentation
pub struct Eye {
    /// What is bright is rounded off as on a film, and not cut.
    pub filmic: bool,
}

impl Eye {
    fn of(settings: &Settings) -> Self {
        Self {
            filmic: settings.get(TONE_MAPPING) == FILMIC,
        }
    }
}

/// Puts what the eye does on the camera when it is something else than before, and takes off what it no longer does.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn equip(
    mut commands: Commands<'_, '_>,
    cameras: Query<'_, '_, (Entity, Option<&Eye>), With<SceneCamera>>,
    settings: Res<'_, Settings>,
) {
    let eye = Eye::of(&settings);
    for (camera, before) in &cameras {
        let before = before.copied().unwrap_or_default();
        if eye == before {
            continue;
        }
        let mut camera = commands.entity(camera);
        if eye == Eye::default() {
            camera.remove::<Eye>();
        } else {
            camera.insert(eye);
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::app::App;
    use bevy::core_pipeline::tonemapping::Tonemapping;
    use bevy::ecs::system::RunSystemOnce;
    use nvengine_settings::SettingValue;

    use super::*;

    /// The settings of the eye, and a camera as the backend makes it. There is no graphics driver.
    fn app() -> (App, Entity) {
        let mut app = App::new();
        super::super::settings(&mut app);
        let camera = (SceneCamera, Tonemapping::None);
        let camera = app.world_mut().spawn(camera).id();
        (app, camera)
    }

    fn set(app: &mut App, name: &str, value: impl Into<Option<SettingValue>>) {
        let mut settings = app.world_mut().resource_mut::<Settings>();
        match value.into() {
            Some(value) => settings.set(name, value).unwrap(),
            None => settings.reset(name).unwrap(),
        };
        app.world_mut().run_system_once(equip).unwrap();
    }

    #[test]
    fn a_camera_has_only_what_is_on() {
        let (mut app, camera) = app();
        let has = |app: &App| {
            let camera = app.world().entity(camera);
            (
                camera.contains::<Eye>(),
                *camera.get::<Tonemapping>().unwrap(),
            )
        };
        app.world_mut().run_system_once(equip).unwrap();
        assert_eq!(has(&app), (false, Tonemapping::None));
        let filmic = SettingValue::Text(FILMIC.to_owned());
        set(&mut app, TONE_MAPPING.name(), filmic);
        assert_eq!(has(&app), (true, Tonemapping::None));
        set(&mut app, TONE_MAPPING.name(), None);
        assert_eq!(has(&app), (false, Tonemapping::None));
    }
}
