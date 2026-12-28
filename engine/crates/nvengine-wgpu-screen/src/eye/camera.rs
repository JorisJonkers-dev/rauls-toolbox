// SPDX-License-Identifier: GPL-3.0-only

//! What the settings and the place make of the camera of the scene.

use bevy::app::App;
use bevy::asset::Assets;
use bevy::core_pipeline::core_3d::{
    AlphaMask3d, Opaque3d, Transparent3d, extract_camera_prepass_phase,
    extract_core_3d_camera_phases,
};
use bevy::core_pipeline::prepass::{AlphaMask3dPrepass, Opaque3dPrepass};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::ecs::component::Component;
use bevy::ecs::entity::{Entity, EntityHashMap};
use bevy::ecs::query::{Has, With};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Local, Query, Res, ResMut, SystemParam};
use bevy::pbr::Transmissive3d;
use bevy::post_process::auto_exposure::{AutoExposure, AutoExposureCompensationCurve};
use bevy::post_process::bloom::Bloom;
use bevy::render::extract_component::ExtractComponent;
use bevy::render::render_phase::{
    SortedRenderPhase, ViewBinnedRenderPhases, ViewSortedRenderPhases,
};
use bevy::render::sync_world::{RenderEntity, SyncToRenderWorld};
use bevy::render::view::RetainedViewEntity;
use bevy::render::{Extract, ExtractSchedule, RenderApp};
use bevy::time::Time;
use nvengine_render::{LightState, Scene, SceneFrame};
use nvengine_settings::Settings;
use nvengine_wgpu_seam::SceneCamera;

use super::values::{Adapting, Colours, Glow};
use super::{
    AUTO_EXPOSURE, BLOOM, BLOOM_STRENGTH, BRIGHTNESS, COLOUR_TEMPERATURE, CONTRAST, DITHERING,
    ENHANCED, FILMIC, ORIGINAL, SATURATION, TONE_MAPPING,
};

/// What the eye does now. It is on the camera only while there is something to do.
#[derive(Component, ExtractComponent, Debug, Clone, Copy, PartialEq, Default)]
#[extract_app(RenderApp)]
// state: presentation
pub struct Eye {
    /// What is bright is rounded off as on a film, and not cut.
    pub filmic: bool,
    /// The last step spreads what is between two values of a screen.
    pub dithers: bool,
    adapting: Option<Adapting>,
    glow: Option<Glow>,
    colours: Colours,
}

impl Eye {
    fn of(settings: &Settings, frame: &SceneFrame) -> Self {
        let place = frame.place.screen.as_ref();
        let glow = match settings.get(BLOOM).as_str() {
            ORIGINAL => place.and_then(|place| Glow::of(&place.bloom)),
            ENHANCED => {
                let around = around(frame);
                let place = place.map(|place| &place.bloom);
                Glow::enhanced(settings.get(BLOOM_STRENGTH), around, place)
            }
            _ => None,
        };
        let adapting = settings.get(AUTO_EXPOSURE);
        Self {
            filmic: settings.get(TONE_MAPPING) == FILMIC,
            dithers: settings.get(DITHERING),
            adapting: adapting.then(|| Adapting::of(place.map(|place| &place.eye))),
            glow,
            colours: Colours {
                brightness: settings.get(BRIGHTNESS),
                contrast: settings.get(CONTRAST),
                saturation: settings.get(SATURATION),
                temperature: settings.get(COLOUR_TEMPERATURE),
            },
        }
    }

    /// Bevy's step after the glow works out the exposure and the colours. Without either it is left out.
    fn tonemapping(&self) -> Tonemapping {
        if self.adapting.is_some() || self.colours != Colours::default() {
            Tonemapping::Linear
        } else {
            Tonemapping::None
        }
    }
}

/// The brightest colour of the light from all sides, in the measure of a sky.
fn around(frame: &SceneFrame) -> f32 {
    let place = &frame.place;
    let sky = frame.sky.as_ref().map(|sky| sky.light);
    // The light of a place is only what a white surface gives back, also when it is that of a sky.
    let measure = match &place.dome {
        Some(_) if place.light.is_some() => LightState::OF_A_SKY,
        _ => 1.0,
    };
    // The plain sky has no light of its own here, and it is always day under it.
    let light = place.light.or(sky);
    light.map_or(f32::MAX, |light| light.around.max_element() / measure)
}

/// Puts what the eye does on the camera when it is something else than before, and takes off what it no longer does.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn equip(
    mut commands: Commands<'_, '_>,
    mut curves: ResMut<'_, Assets<AutoExposureCompensationCurve>>,
    cameras: Query<'_, '_, (Entity, Option<&Eye>), With<SceneCamera>>,
    settings: Res<'_, Settings>,
    scene: Res<'_, Scene>,
) {
    let eye = Eye::of(&settings, scene.frame());
    for (camera, before) in &cameras {
        let before = before.copied().unwrap_or_default();
        if eye == before {
            continue;
        }
        let mut camera = commands.entity(camera);
        if eye.tonemapping() != before.tonemapping() {
            camera.insert(eye.tonemapping());
        }
        if eye.colours != before.colours {
            camera.insert(eye.colours.grading());
        }
        match eye.glow {
            Some(glow) => camera.insert(glow.bloom()),
            None => camera.remove::<Bloom>(),
        };
        match eye.adapting {
            Some(adapting) if before.adapting != eye.adapting => {
                camera.insert(AutoExposure {
                    compensation_curve: curves.add(adapting.curve()),
                    ..adapting.meter()
                });
            }
            // Bevy leaves something of it in the render world, and goes on to measure and to change the exposure. So the
            // camera gets a new place there, and `forget` does the rest.
            None if before.adapting.is_some() => {
                camera
                    .remove::<(AutoExposure, SyncToRenderWorld, RenderEntity)>()
                    .insert(SyncToRenderWorld::default());
            }
            _ => {}
        }
        if eye == Eye::default() {
            camera.remove::<Eye>();
        } else {
            camera.insert(eye);
        }
    }
}

/// Bevy keeps for a camera what is to be drawn, and takes out of it what went out of sight since the last frame. That it knows from
/// the place of the camera in the render world, and a new place knows of nothing before: what goes out of sight in that very
/// frame would be drawn for ever, and into a picture of another format. So for a new place all of it goes, and what is in sight is
/// put in again in the same frame.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn forget(
    cameras: Extract<'_, '_, Query<'_, '_, (Entity, RenderEntity), With<SceneCamera>>>,
    mut places: Local<'_, EntityHashMap<Entity>>,
    mut lists: Lists<'_>,
) {
    for (camera, place) in &cameras {
        if places.insert(camera, place).is_none_or(|old| old == place) {
            continue;
        }
        let stays = |view: &RetainedViewEntity| view.main_entity.id() != camera;
        lists.whole.retain(|view, _| stays(view));
        lists.cut.retain(|view, _| stays(view));
        lists.clear.retain(|view, _| stays(view));
        lists.whole_depths.retain(|view, _| stays(view));
        lists.cut_depths.retain(|view, _| stays(view));
        // Bevy keeps the system that makes this list to itself, so that may have run before. The list stays, and only its things go.
        let bent = lists.bent.iter_mut().filter(|(view, _)| !stays(view));
        bent.for_each(|(_, list)| *list = SortedRenderPhase::default());
    }
}

/// What is to be drawn for each camera: what hides everything behind it, what has holes, what one sees through, what bends the
/// picture behind it as water does, and of the first two the depths alone.
#[derive(SystemParam)]
struct Lists<'w> {
    whole: ResMut<'w, ViewBinnedRenderPhases<Opaque3d>>,
    cut: ResMut<'w, ViewBinnedRenderPhases<AlphaMask3d>>,
    clear: ResMut<'w, ViewSortedRenderPhases<Transparent3d>>,
    bent: ResMut<'w, ViewSortedRenderPhases<Transmissive3d>>,
    whole_depths: ResMut<'w, ViewBinnedRenderPhases<Opaque3dPrepass>>,
    cut_depths: ResMut<'w, ViewBinnedRenderPhases<AlphaMask3dPrepass>>,
}

/// Adds what the render world needs when [`equip`] gives the camera a new place there.
pub fn add_to_the_renderer(app: &mut App) {
    if let Some(app) = app.get_sub_app_mut(RenderApp) {
        // Those two make the lists of a camera that has none.
        let forget = forget
            .before(extract_core_3d_camera_phases)
            .before(extract_camera_prepass_phase);
        app.add_systems(ExtractSchedule, forget);
    }
}

/// On the camera of the scene: the eye adapts within a few frames and not over some seconds. It is for a picture that shows how it
/// is once the eye has adapted, such as the preview of an option.
#[derive(Component, Debug, Clone, Copy, Default)]
// state: presentation
pub struct AdaptsAtOnce;

/// How many stops the eye goes in a second.
pub fn set_speed(
    mut cameras: Query<'_, '_, (&Eye, &mut AutoExposure, Has<AdaptsAtOnce>), With<SceneCamera>>,
    time: Option<Res<'_, Time>>,
) {
    let passed = time.map_or(0.0, |time| time.delta_secs());
    for (eye, mut meter, at_once) in &mut cameras {
        let Some(adapting) = eye.adapting else {
            continue;
        };
        let speed = if at_once {
            [Adapting::at_once(passed); 2]
        } else {
            adapting.speed()
        };
        if [meter.speed_brighten, meter.speed_darken].map(f32::to_bits) != speed.map(f32::to_bits) {
            [meter.speed_brighten, meter.speed_darken] = speed;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use bevy::ecs::system::RunSystemOnce;
    use bevy::math::Vec3;
    use bevy::render::view::ColorGrading;
    use nvengine_render::SkyState;
    use nvengine_render::place::DomeState;
    use nvengine_settings::SettingValue;
    use nvengine_testkit::made_up_sky;

    use super::*;

    /// The settings of the eye, and a camera as the backend makes it. There is no graphics driver.
    fn app() -> (App, Entity) {
        let mut app = App::new();
        super::super::settings(&mut app);
        app.init_resource::<Assets<AutoExposureCompensationCurve>>()
            .init_resource::<Scene>();
        let camera = (SceneCamera, Tonemapping::None, ColorGrading::default());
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
    fn an_eye_that_adapts_at_once_goes_most_of_the_way_in_a_frame_and_is_slow_again_later() {
        let (mut app, camera) = app();
        set(&mut app, AUTO_EXPOSURE.name(), SettingValue::Bool(true));
        let speed = |app: &mut App, passed: u8| {
            let mut time = Time::<()>::default();
            time.advance_by(Duration::from_millis(passed.into()));
            app.insert_resource(time);
            app.world_mut().run_system_once(set_speed).unwrap();
            let meter = app.world().entity(camera).get::<AutoExposure>().unwrap();
            // What Bevy makes of it: this share of the way that is left.
            let share = |speed: f32| {
                speed * 0.001 * f32::from(passed) / meter.exponential_transition_distance
            };
            [meter.speed_brighten, meter.speed_darken].map(share)
        };
        let slow = speed(&mut app, 16);
        assert!(slow.iter().all(|share| *share < 0.02), "{slow:?}");
        app.world_mut().entity_mut(camera).insert(AdaptsAtOnce);
        // More than all of the way would swing from one side to the other.
        for passed in [1, 16, 250] {
            let fast = speed(&mut app, passed);
            assert!(
                fast.iter().all(|share| (0.8..1.0).contains(share)),
                "{fast:?}"
            );
        }
        assert!(speed(&mut app, 0).iter().all(|share| share.is_finite()));
        app.world_mut().entity_mut(camera).remove::<AdaptsAtOnce>();
        assert_eq!(speed(&mut app, 16), slow);
    }

    #[test]
    fn the_same_sky_is_as_bright_when_it_is_that_of_the_files() {
        let light = |around: f32| LightState {
            from: Vec3::Y,
            direct: Vec3::ONE,
            around: Vec3::new(0.0, around, 0.0),
        };
        let mut frame = SceneFrame::default();
        assert_eq!(around(&frame).to_bits(), f32::MAX.to_bits());
        frame.sky = Some(Arc::new(SkyState {
            light: light(200.0),
            ..made_up_sky()
        }));
        assert!((around(&frame) - 200.0).abs() < 1e-3);
        frame.sky = None;
        frame.place.light = Some(light(200.0 * LightState::OF_A_SKY));
        assert!((around(&frame) - 90.48).abs() < 1e-3, "a room");
        frame.place.dome = Some(DomeState {
            model: "".into(),
            above: Vec3::ZERO,
            low: Vec3::ZERO,
            horizon: Vec3::ZERO,
            discs: Vec::new(),
            night: None,
            clear: 1.0,
            spread: 0.0,
            by_moon: false,
        });
        assert!((around(&frame) - 200.0).abs() < 1e-3);
    }

    #[test]
    fn a_camera_has_only_what_is_on() {
        let (mut app, camera) = app();
        let has = |app: &App| {
            let camera = app.world().entity(camera);
            (
                camera.contains::<Eye>(),
                camera.contains::<Bloom>(),
                camera.contains::<AutoExposure>(),
                *camera.get::<Tonemapping>().unwrap(),
            )
        };
        app.world_mut().run_system_once(equip).unwrap();
        let nothing = (false, false, false, Tonemapping::None);
        assert_eq!(has(&app), nothing);

        let word = |word: &str| SettingValue::Text(word.to_owned());
        let on = SettingValue::Bool(true);
        for (name, value, want) in [
            (
                BLOOM.name(),
                word(ENHANCED),
                (true, true, false, Tonemapping::None),
            ),
            (
                AUTO_EXPOSURE.name(),
                on.clone(),
                (true, false, true, Tonemapping::Linear),
            ),
            (
                TONE_MAPPING.name(),
                word(FILMIC),
                (true, false, false, Tonemapping::None),
            ),
            (
                DITHERING.name(),
                on,
                (true, false, false, Tonemapping::None),
            ),
            (
                CONTRAST.name(),
                SettingValue::Integer(-10),
                (true, false, false, Tonemapping::Linear),
            ),
        ] {
            set(&mut app, name, value);
            assert_eq!(has(&app), want, "{name}");
            set(&mut app, name, None);
            assert_eq!(has(&app), nothing, "{name} is off again");
        }
        let camera = app.world().entity(camera);
        let colours = camera.get::<ColorGrading>().unwrap();
        assert_eq!(*colours, ColorGrading::default());
        // Without the numbers of a place there is nothing to do as it says.
        set(&mut app, BLOOM.name(), word(ORIGINAL));
        assert_eq!(has(&app), nothing);
    }
}
