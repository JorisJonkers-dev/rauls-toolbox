// SPDX-License-Identifier: GPL-3.0-only

//! Light that is seen in the air: god rays around the sun, and beams in dust and fog.
//!
//! - **God rays** are a pass of ours over the finished picture (`rays.rs`). They need the depths and nothing else, so they cost
//!   little, and they are only there while the sun or the moon is in the picture or close beside it.
//! - **Volumetric lighting** asks the shadows of the sun in a grid of cells in front of the camera, wherever there is a [`FogBox`]
//!   (`fog.rs`). So a beam ends where the shadow of a wall begins, also when the sun is behind the camera.
//!
//! Both are a hint and no more, and [`plainness`] says how much of one at each hour. A strong beam is stared at, and it hides the
//! wall behind it.
//!
//! Both need the real sky. The plain one has no sun that could be seen, and its light throws no shadows.
//!
//! - **Beams of the files**, those of windows and lamps, are things of the game with a picture. The backend draws them, and the
//!   strength of the god rays is theirs too: [`beams`] says how much is seen of them. In the original look they are as in the files.

mod fog;
mod rays;

use bevy::app::{App, Update};
use bevy::ecs::change_detection::DetectChangesMut;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut};
use nvengine_looks::{Line, Look, Looks, add_line};
use nvengine_render::SkyState;
use nvengine_settings::{SettingDef, SettingKey, SettingValue, Settings, declare};
use nvengine_wgpu_seam::sun::SunSeen;
use nvengine_wgpu_seam::{Beams, CameraNeeds, PartSystems};

pub use fog::{Fineness, FogBox, brighter};

use crate::Effect;

/// How strong the god rays are, from 0 to 100.
pub const GOD_RAYS: SettingKey<i64> = SettingKey::new("graphics.god-rays");

/// Whether light is seen in dust and fog, and how finely: one of the words of [`FINENESS`].
pub const VOLUMETRIC_LIGHTING: SettingKey<String> = SettingKey::new("graphics.volumetric-lighting");

/// The words of the setting, each with its grid. The times and the errors of these are those that the example `light_in_fog` says.
const FINENESS: [(&str, Option<Fineness>); 3] = [
    ("off", None),
    ("high", Some(Fineness::Grid([320, 180, 64]))),
    ("ultra", Some(Fineness::Grid([384, 216, 96]))),
];

/// The strength of the god rays in the enhanced look.
const USUAL: u8 = 60;
/// How much of the number of a beam of the files is seen with that strength: of the light through a window, the cone of a lamp and the
/// glow around one. One is to see the room first, and then the light in it.
const OF_A_BEAM: f32 = 0.4;

/// The switch of the real sky. It is that of `nvengine-sky`, of which this crate knows nothing but the scene.
const REAL_SKY: &str = "sky.real";

/// Up to the first of these heights the light of the sun is seen best in the air, and from the second on least, each as the sine
/// of it. They are about 6 and 37 degrees.
const LOW_AND_HIGH: [f32; 2] = [0.1, 0.6];
/// How plainly the light of a high sun is seen in the air, beside that of a low one. Then everything around is bright too.
const AT_NOON: f32 = 0.5;
/// The same for the moon. The sky gives a full moon more than half as much light as a high sun, because eyes get used to the night.
/// So with the number of the sun its beams would be far too strong.
const OF_THE_MOON: f32 = 0.2;

/// The settings, their lines for the looks, and the two effects.
pub fn register(app: &mut App) -> Vec<Effect> {
    declare(
        app,
        [
            SettingDef::number(
                GOD_RAYS,
                "God rays",
                "How strong the rays are that stand around a low sun or moon where a hill, a roof or a tree is in front of it, and the beams of light at windows and lamps. The rays around the sun need the real sky. 0 switches both off. In the original style the beams at windows and lamps stay as the game has them.",
                0..=100,
                0,
            ),
            SettingDef::choice(
                VOLUMETRIC_LIGHTING,
                "Volumetric lighting",
                "Beams of light in dust and fog, such as those through a door. They need the real sky, because without its shadows nothing says where a beam ends. Ultra is finer than high.",
                &FINENESS.map(|(word, _)| word),
                FINENESS[0].0,
            ),
        ]
        .map(SettingDef::graphics_addition),
    );
    add_line(app, Line::of(GOD_RAYS).beautiful([i64::from(USUAL); 4]));
    let [off, high, ultra] = FINENESS.map(|(word, _)| word);
    let line = Line::of(VOLUMETRIC_LIGHTING).beautiful([off, off, high, ultra]);
    add_line(app, line);
    rays::add(app);
    fog::add(app);
    app.init_resource::<Beams>()
        .init_resource::<SunSeen>()
        .add_systems(Update, (weaken, glare).in_set(PartSystems));
    vec![
        Effect {
            switch: GOD_RAYS.name(),
            passes: |settings| needs_depths(settings).then_some(&[rays::PASS]),
            needs: CameraNeeds {
                depths: true,
                ..CameraNeeds::default()
            },
        },
        Effect {
            switch: VOLUMETRIC_LIGHTING.name(),
            passes: |settings| fineness(settings).is_some().then_some(&[fog::PASS]),
            needs: CameraNeeds::default(),
        },
    ]
}

/// How strong the god rays are, from 0 to 1. Under the plain sky they are off.
fn strength(settings: &Settings) -> f32 {
    if has_real_sky(settings) {
        chosen(settings) / 100.0
    } else {
        0.0
    }
}

/// Whether an effect of this folder that is on needs the depths of the camera. An app without this folder has none of
/// its settings declared, and then nothing here is on.
#[must_use]
fn needs_depths(settings: &Settings) -> bool {
    let asked = matches!(
        settings.value(GOD_RAYS.name()),
        Some(SettingValue::Integer(number)) if *number > 0
    );
    asked && has_real_sky(settings)
}

/// The number of the player for them, from 0 to 100.
fn chosen(settings: &Settings) -> f32 {
    f32::from(u8::try_from(settings.get(GOD_RAYS)).unwrap_or(0))
}

/// How much is seen of the beams of the files. They have no need of the real sky.
fn beams(look: Look, settings: &Settings) -> Beams {
    match look {
        Look::Original => Beams::OfTheFiles,
        Look::Beautiful => Beams::Weaker(OF_A_BEAM * chosen(settings) / f32::from(USUAL)),
    }
}

/// Tells the backend.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn weaken(settings: Res<'_, Settings>, looks: Res<'_, Looks>, mut now: ResMut<'_, Beams>) {
    let (look, _) = looks.shown();
    now.set_if_neq(beams(look, &settings));
}

/// Tells how much of the glare is left of a sun of which hardly anything is seen. In the enhanced look it goes down to nothing, so it
/// comes and goes without a step.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn glare(looks: Res<'_, Looks>, mut sun: ResMut<'_, SunSeen>) {
    let least = match looks.shown().0 {
        Look::Original => SunSeen::default().least,
        Look::Beautiful => 0.0,
    };
    let now = SunSeen { least, ..*sun };
    sun.set_if_neq(now);
}

/// How finely light is seen in fog, or nothing when it is not. Under the plain sky it is not.
fn fineness(settings: &Settings) -> Option<Fineness> {
    let word = settings.get(VOLUMETRIC_LIGHTING);
    let (_, fineness) = FINENESS.into_iter().find(|(name, _)| *name == word)?;
    fineness.filter(|_| has_real_sky(settings))
}

/// Whether the player has the real sky on. A program without that setting has no other one to choose.
fn has_real_sky(settings: &Settings) -> bool {
    settings.value(REAL_SKY) != Some(&SettingValue::Bool(false))
}

/// How plainly the light of this hour is seen in the air, from 0 to 1. It is most for a low sun and least for the moon, and thick
/// clouds let no beam through.
fn plainness(sky: &SkyState) -> f32 {
    let from = sky.light.from;
    let of_the_hour = if from == sky.moon.direction {
        OF_THE_MOON
    } else {
        plainness_of_a_sun(from.y)
    };
    of_the_hour * sky.clear
}

/// The same for a sun of which this is the sine of the height.
fn plainness_of_a_sun(height: f32) -> f32 {
    let [low, high] = LOW_AND_HIGH;
    1.0 - (1.0 - AT_NOON) * smooth(low, high, height)
}

/// From 0 below `from` to 1 above `to`, without an edge.
fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let part = ((at - from) / (to - from)).clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

#[cfg(test)]
mod tests;
