// SPDX-License-Identifier: GPL-3.0-only

//! The lens: what moves fast is smeared, and the picture can have grain, coloured fringes, dark corners and flares.
//!
//! - **Blur of motion** ([`MOTION_BLUR`]) smears what moves fast along its way. Bevy has it
//!   ([`MotionBlur`](bevy::post_process::motion_blur::MotionBlur)) and needs the movement of the picture, which the seam
//!   lends. With `original` it takes the strength from [`ScreenState`]; with `enhanced` it uses a number of ours. It is
//!   left out in the frame in which the camera is carried to another place, so that the whole picture is not smeared.
//! - **Flares** ([`LENS_FLARES`]) come from the bright spots of the picture and are drawn before the tone curve, in
//!   light. **Grain, fringes and dark corners** ([`FILM_GRAIN`], [`CHROMATIC_ABERRATION`], [`VIGNETTE`]) are drawn
//!   after it, on the colours that are seen.
//!
//! Every setting starts off and is an addition, so no look puts any of them on. The player asks for each one by itself.
//! With every strength at 0 no pass is drawn and nothing is lent to the camera, and the picture is the same to the last
//! bit.
//!
//! While the world is drawn smaller than the window (`graphics.render-scale` below 100), the movement stays small as
//! well, and the blur of motion is left out; the tip of the setting says so.

mod camera;
mod pass;

use bevy::app::{App, Update};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::post_process::motion_blur::MotionBlurPlugin;
use nvengine_settings::{SettingDef, SettingKey, Settings, declare};
use nvengine_wgpu_seam::{CameraNeeds, PartSystems};

use crate::Effect;

/// What moves fast is smeared along its way: not at all, as the place says, or always.
pub const MOTION_BLUR: SettingKey<String> = SettingKey::new("graphics.motion-blur");
/// A fine grain over the picture, from 0 to 100.
pub const FILM_GRAIN: SettingKey<i64> = SettingKey::new("graphics.film-grain");
/// Coloured fringes at the edges of the picture, from 0 to 100.
pub const CHROMATIC_ABERRATION: SettingKey<i64> = SettingKey::new("graphics.chromatic-aberration");
/// Dark corners of the picture, from 0 to 100.
pub const VIGNETTE: SettingKey<i64> = SettingKey::new("graphics.vignette");
/// Flares from the bright spots of the picture, from 0 to 100.
pub const LENS_FLARES: SettingKey<i64> = SettingKey::new("graphics.lens-flares");

const OFF: &str = "off";
const ORIGINAL: &str = "original";
const ENHANCED: &str = "enhanced";

/// The words of the setting that has three values.
const WORDS: [&str; 3] = [OFF, ORIGINAL, ENHANCED];

/// See [`Effect::passes`].
type Passes = fn(&Settings) -> Option<&'static [&'static str]>;

/// The three strengths that one pass draws after the tone curve. The first that is not at 0 has the time of the pass
/// beside it, and beside no other, as with the colours of the eye.
const STRENGTHS: [SettingKey<i64>; 3] = [FILM_GRAIN, CHROMATIC_ABERRATION, VIGNETTE];

/// The name under which the pass of the three strengths is timed.
pub const PASS: &str = "lens";

/// The name under which the pass of the flares is timed.
pub const FLARES_PASS: &str = "lens_flares";

/// The first strength that is not at 0, or none.
fn first_strength(settings: &Settings) -> Option<&'static str> {
    let mut changed = STRENGTHS.iter().filter(|key| settings.get(**key) != 0);
    changed.next().map(SettingKey::name)
}

/// What the camera must have while an effect of this folder is on.
const NEEDS_MOVEMENT: CameraNeeds = CameraNeeds {
    depths: false,
    brighter_than_white: true,
    normals: false,
    movement: true,
};

const NEEDS_PICTURE: CameraNeeds = CameraNeeds {
    depths: false,
    brighter_than_white: true,
    normals: false,
    movement: false,
};

/// Declares the settings. No look has a line for any of them: all start off and stay off until the player asks for one.
pub(crate) fn settings(app: &mut App) {
    declare(
        app,
        [
            SettingDef::choice(
                MOTION_BLUR,
                "Motion blur",
                "What moves fast is smeared along its way. Original takes the strength from the place, as the game \
                 says; Enhanced smears with a number of the engine, everywhere. Menus stay sharp. While the world is \
                 drawn smaller than the window (render scale below 100), it is left out, for the movement stays small \
                 as well.",
                &WORDS,
                OFF,
            )
            .graphics_addition(),
            SettingDef::number(
                FILM_GRAIN,
                "Film grain",
                "A fine grain over the picture, as on a film. 0 is none.",
                0..=100,
                0,
            )
            .graphics_addition(),
            SettingDef::number(
                CHROMATIC_ABERRATION,
                "Chromatic aberration",
                "Coloured fringes at the edges of the picture, as a cheap lens has them. 0 is none.",
                0..=100,
                0,
            )
            .graphics_addition(),
            SettingDef::number(
                VIGNETTE,
                "Vignette",
                "The corners of the picture are darker, as with a lens that lets less light through at the edges. 0 is \
                 none.",
                0..=100,
                0,
            )
            .graphics_addition(),
            SettingDef::number(
                LENS_FLARES,
                "Lens flares",
                "Bright spots such as a lamp or the sun throw flares into the picture. 0 is none.",
                0..=100,
                0,
            )
            .graphics_addition(),
        ],
    );
}

/// Adds the settings, what draws them, and the effects.
pub fn register(app: &mut App) -> Vec<Effect> {
    // The blur of motion is drawn by Bevy's own system, and that exists only with its plugin: without it the
    // component on the camera draws nothing at all.
    if !app.is_plugin_added::<MotionBlurPlugin>() {
        app.add_plugins(MotionBlurPlugin);
    }
    settings(app);
    camera::add(app);
    pass::add(app);
    app.add_systems(Update, camera::equip.in_set(PartSystems));
    effects()
}

/// What each setting switches.
fn effects() -> Vec<Effect> {
    let mut effects = vec![
        Effect {
            switch: MOTION_BLUR.name(),
            passes: |settings| {
                (settings.get(MOTION_BLUR) != OFF && camera::at_full_size(settings))
                    .then_some(&["motion_blur"][..])
            },
            needs: NEEDS_MOVEMENT,
        },
        Effect {
            switch: LENS_FLARES.name(),
            passes: |settings| (settings.get(LENS_FLARES) != 0).then_some(&[FLARES_PASS][..]),
            needs: NEEDS_PICTURE,
        },
    ];
    // The three strengths draw in one pass after the tone curve. The first that is not at 0 has its time beside it.
    effects.extend(strengths());
    effects
}

/// The three strengths, each with the one pass when it is the first that is not at 0.
fn strengths() -> [Effect; 3] {
    const fn effect(switch: &'static str, passes: Passes) -> Effect {
        Effect {
            switch,
            passes,
            needs: NEEDS_PICTURE,
        }
    }
    macro_rules! of {
        ($key:ident) => {
            effect($key.name(), |settings| {
                (settings.get($key) != 0 && first_strength(settings) == Some($key.name()))
                    .then_some(&[PASS])
            })
        };
    }
    [of!(FILM_GRAIN), of!(CHROMATIC_ABERRATION), of!(VIGNETTE)]
}

#[cfg(test)]
mod tests;
