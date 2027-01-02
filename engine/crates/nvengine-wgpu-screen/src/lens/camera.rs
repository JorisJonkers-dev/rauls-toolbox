// SPDX-License-Identifier: GPL-3.0-only

//! What the settings and the place make of the camera of the scene.
//!
//! The blur of motion is Bevy's own; this file puts its component on the camera and takes it off. The four strengths
//! of the lens go into one component of ours, which `pass.rs` draws.
//!
//! While the world is drawn smaller than the window (`graphics.render-scale` below 100), the movement stays small as
//! well, and a pass that reads it at the size of the window would read the wrong pixels. The blur of motion is left
//! out then.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::app::App;
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::system::{Commands, EntityCommands, Local, Query, Res};
use bevy::post_process::motion_blur::MotionBlur;
use bevy::render::extract_component::ExtractComponent;
use bevy::render::render_resource::ShaderType;
use nvengine_render::place::ScreenState;
use nvengine_render::{CameraState, Scene};
use nvengine_settings::{SettingKey, SettingValue, Settings};
use nvengine_wgpu_seam::SceneCamera;

use super::{CHROMATIC_ABERRATION, FILM_GRAIN, LENS_FLARES, MOTION_BLUR, OFF, ORIGINAL, VIGNETTE};

/// The setting of `sharp::render_scale`, read here to leave the blur of motion out while the world is drawn smaller.
pub(crate) const RENDER_SCALE: SettingKey<i64> = SettingKey::new("graphics.render-scale");

/// How much of the way of a frame the shutter is open with `enhanced`, from 0 to 1. A half is the way of a film camera.
const SHUTTER: f32 = 0.5;
/// How many samples the blur of motion takes in each direction with `enhanced`.
const SAMPLES: u32 = 2;
/// How far the camera may move in one frame, in metres, until the frame is taken for a carrying to another place and the
/// blur of motion is left out. Walking is slower than this by far.
const CARRIED: f32 = 4.0;
/// How far the camera may turn in one frame, in radians, until the frame is taken for a carrying. A turn on the spot
/// smears the whole picture as much as a step does.
const TURNED: f32 = 1.0;

/// What the lens does to the picture besides the blur of motion. It is on the camera only while one of the four
/// strengths is not at 0, and `pass.rs` draws it.
#[derive(Component, ExtractComponent, ShaderType, Debug, Clone, Copy, PartialEq)]
#[extract_app(bevy::render::RenderApp)]
// state: presentation
pub struct Lens {
    /// The grain, from 0 to 1.
    pub grain: f32,
    /// The coloured fringes, from 0 to 1.
    pub fringes: f32,
    /// The dark corners, from 0 to 1.
    pub corners: f32,
    /// The flares, from 0 to 1.
    pub flares: f32,
    /// The number of the frame, for the grain, which is another one in every frame.
    pub frame: u32,
}

/// The strength of the blur of motion of the place, when it gives one and the setting asks for it, from 0 to 1.
pub(crate) fn blur_of_the_place(settings: &Settings, screen: Option<&ScreenState>) -> Option<f32> {
    if settings.get(MOTION_BLUR) != ORIGINAL {
        return None;
    }
    let blur = screen?.blur;
    (blur.is_finite() && blur > 0.0).then_some(blur.min(1.0))
}

/// Whether the world is drawn at the size of the window. Below it the movement stays small, and the blur of motion is
/// left out. A crate that does not declare the setting of the render scale draws at full size.
pub(crate) fn at_full_size(settings: &Settings) -> bool {
    let Some(value) = settings.value(RENDER_SCALE.name()) else {
        return true;
    };
    let SettingValue::Integer(percent) = value else {
        return true;
    };
    *percent >= 100
}

/// What Bevy gets for the blur of motion, from the number of the place or of ours. Nothing in the frame in which the
/// camera is carried to another place, and nothing while the world is drawn smaller.
pub(crate) fn motion_blur(
    settings: &Settings,
    screen: Option<&ScreenState>,
    carried: bool,
) -> Option<MotionBlur> {
    if !at_full_size(settings) {
        return None;
    }
    let word = settings.get(MOTION_BLUR);
    if word == OFF || carried {
        return None;
    }
    let shutter = if word == ORIGINAL {
        blur_of_the_place(settings, screen)? * SHUTTER
    } else {
        SHUTTER
    };
    Some(MotionBlur {
        shutter_angle: shutter,
        samples: SAMPLES,
    })
}

/// The four strengths as one component, or none when all are at 0.
pub(crate) fn lens(settings: &Settings, frame: u32) -> Option<Lens> {
    let part = |key| {
        let hundredths = settings.get(key);
        #[allow(clippy::cast_precision_loss, reason = "it is at most 100")]
        (hundredths > 0).then_some(hundredths as f32 / 100.0)
    };
    let grain = part(FILM_GRAIN).unwrap_or(0.0);
    let fringes = part(CHROMATIC_ABERRATION).unwrap_or(0.0);
    let corners = part(VIGNETTE).unwrap_or(0.0);
    let flares = part(LENS_FLARES).unwrap_or(0.0);
    (grain > 0.0 || fringes > 0.0 || corners > 0.0 || flares > 0.0).then_some(Lens {
        grain,
        fringes,
        corners,
        flares,
        frame,
    })
}

/// Adds what the render world needs.
pub fn add(app: &mut App) {
    app.add_plugins(bevy::render::extract_component::ExtractComponentPlugin::<
        Lens,
    >::default());
}

/// The camera with what the lens has put on it.
type Cameras<'w, 's> =
    Query<'w, 's, (Entity, Option<&'static MotionBlur>, Option<&'static Lens>), With<SceneCamera>>;

/// Puts what the lens does on the camera when it is something else than before, and takes off what it no longer does.
pub fn equip(
    mut commands: Commands<'_, '_>,
    cameras: Cameras<'_, '_>,
    settings: Res<'_, Settings>,
    scene: Option<Res<'_, Scene>>,
    camera_state: Option<Res<'_, CameraState>>,
    mut previous: Local<'_, Option<CameraState>>,
    mut frame: Local<'_, u32>,
) {
    let screen = scene
        .as_ref()
        .and_then(|scene| scene.frame().place.screen.as_ref());
    // A carrying to another place: the camera moved further than walking goes in one frame, or turned further than a
    // look around goes. There is no sign of it in the state of the camera; the way from the last frame is the sign.
    let now = camera_state.as_deref().copied();
    let carried = match (now, *previous) {
        (Some(now), Some(before)) => {
            now.place.distance(before.place) > CARRIED
                || now.rotation.angle_between(before.rotation) > TURNED
        }
        _ => false,
    };
    *previous = now;
    // The number of the frame for the grain: it changes with every picture.
    *frame = frame.wrapping_add(1);
    let blur = motion_blur(&settings, screen, carried);
    let lens = lens(&settings, *frame);
    for (camera, before_blur, before_lens) in &cameras {
        let mut entity = commands.entity(camera);
        wear(&mut entity, blur.clone(), before_blur.is_some());
        wear(&mut entity, lens, before_lens.is_some());
    }
}

/// Puts a component on the camera or takes it off, when that is not so already.
fn wear<T: Component>(camera: &mut EntityCommands<'_>, new: Option<T>, is_there: bool) {
    match (new, is_there) {
        (Some(new), _) => drop(camera.insert(new)),
        (None, true) => drop(camera.remove::<T>()),
        (None, false) => {}
    }
}
