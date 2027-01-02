// SPDX-License-Identifier: GPL-3.0-only

//! Smooth edges.
//!
//! With MSAA the graphics card looks at several places of each pixel while it draws the things. FXAA and SMAA look for edges in the
//! finished picture. All three are Bevy's.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::anti_alias::fxaa::{Fxaa, FxaaPlugin};
use bevy::anti_alias::smaa::{Smaa, SmaaPlugin};
use bevy::app::{App, Update};
use bevy::core_pipeline::core_3d::CORE_3D_DEPTH_FORMAT;
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::{Has, With};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, EntityCommands, Query, Res};
use bevy::render::render_resource::TextureFormat;
use bevy::render::renderer::{RenderAdapter, RenderDevice};
use bevy::render::settings::WgpuFeatures;
use bevy::render::view::Msaa;
use nvengine_looks::{Line, add_line};
use nvengine_settings::{SettingDef, SettingKey, Settings, declare};
use nvengine_wgpu_seam::{CameraNeeds, PartSystems, SceneCamera};

use crate::Effect;

/// The switch of the smoothing of edges, shared with the folders that read it.
pub const ANTI_ALIASING: SettingKey<String> = SettingKey::new("graphics.anti-aliasing");

const OFF: &str = "off";
const FXAA: &str = "fxaa";
const SMAA: &str = "smaa";
const VALUES: [&str; 6] = [OFF, FXAA, SMAA, "msaa-2x", "msaa-4x", "msaa-8x"];

/// How many samples of each pixel the settings ask for.
#[must_use]
pub fn asked(settings: &Settings) -> u32 {
    let chosen = settings.get(ANTI_ALIASING);
    let samples = chosen
        .strip_prefix("msaa-")
        .and_then(|times| times.strip_suffix('x'));
    samples
        .and_then(|samples| samples.parse().ok())
        .unwrap_or(1)
}

/// Adds the setting, its line for the two looks, and the systems.
pub fn add(app: &mut App) -> Effect {
    let about = "FXAA and SMAA smooth the edges in the finished picture, and SMAA keeps more of the fine lines. MSAA leaves \
                 textures as sharp as they are, and costs more the more there is to see.";
    let def = SettingDef::choice(ANTI_ALIASING, "Anti-aliasing", about, &VALUES, OFF);
    declare(app, [def.graphics_addition()]);
    add_line(
        app,
        Line::of(ANTI_ALIASING).beautiful([FXAA, SMAA, SMAA, SMAA]),
    );
    if !app.is_plugin_added::<FxaaPlugin>() {
        app.add_plugins(FxaaPlugin);
    }
    if !app.is_plugin_added::<SmaaPlugin>() {
        app.add_plugins(SmaaPlugin);
    }
    app.add_systems(Update, smooth.in_set(PartSystems));
    Effect {
        switch: ANTI_ALIASING.name(),
        passes: |settings| match settings.get(ANTI_ALIASING).as_str() {
            OFF => None,
            FXAA => Some(&["fxaa"]),
            SMAA => Some(&["smaa"]),
            // The samples are a part of drawing everything, so nothing measures them alone.
            _ => Some(&[]),
        },
        needs: CameraNeeds::default(),
    }
}

type Cameras<'w, 's> =
    Query<'w, 's, (Entity, &'static Msaa, Has<Fxaa>, Has<Smaa>), With<SceneCamera>>;

/// Gives the camera the smoothing that the settings ask for, and takes away the others.
fn smooth(
    mut commands: Commands<'_, '_>,
    cameras: Cameras<'_, '_>,
    settings: Res<'_, Settings>,
    card: Option<Res<'_, RenderAdapter>>,
    device: Option<Res<'_, RenderDevice>>,
) {
    let chosen = settings.get(ANTI_ALIASING);
    let samples = samples(asked(&settings), |samples| {
        // Without a card nothing is drawn, so nothing can go wrong either.
        let (Some(card), Some(device)) = (&card, &device) else {
            return true;
        };
        can_take(card, device, samples)
    });
    for (camera, msaa, has_fxaa, has_smaa) in &cameras {
        let mut camera = commands.entity(camera);
        if *msaa != samples {
            camera.insert(samples);
        }
        wear(&mut camera, chosen == FXAA, has_fxaa, Fxaa::default);
        wear(&mut camera, chosen == SMAA, has_smaa, Smaa::default);
    }
}

/// Puts a component on the camera or takes it off, when that is not so already.
fn wear<T: Component>(
    camera: &mut EntityCommands<'_>,
    is_wanted: bool,
    is_there: bool,
    new: fn() -> T,
) {
    match (is_wanted, is_there) {
        (true, false) => drop(camera.insert(new())),
        (false, true) => drop(camera.remove::<T>()),
        _ => {}
    }
}

/// The samples for a card that may not know so many: the next number that it takes, and else the largest. A card that takes none gets none.
fn samples(asked: u32, can: impl Fn(u32) -> bool) -> Msaa {
    let all = [Msaa::Sample2, Msaa::Sample4, Msaa::Sample8];
    let mut can = all.into_iter().filter(|msaa| can(msaa.samples()));
    if asked < 2 {
        return Msaa::Off;
    }
    let most = can.clone().last();
    let next = can.find(|msaa| msaa.samples() >= asked);
    next.or(most).unwrap_or(Msaa::Off)
}

/// Whether the card takes so many samples in every picture that Bevy draws the scene into.
fn can_take(card: &RenderAdapter, device: &RenderDevice, samples: u32) -> bool {
    // Without this the standard of the web counts, in which only four are sure.
    let says = WgpuFeatures::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES;
    if !device.features().contains(says) {
        return samples == 4;
    }
    let pictures = [
        TextureFormat::Rgba8Unorm,
        TextureFormat::Rgba8UnormSrgb,
        TextureFormat::Bgra8UnormSrgb,
        TextureFormat::Rgba16Float,
        CORE_3D_DEPTH_FORMAT,
    ];
    pictures.into_iter().all(|picture| {
        let features = card.get_texture_format_features(picture);
        features.flags.sample_count_supported(samples)
    })
}

#[cfg(test)]
mod tests {
    use nvengine_settings::SettingValue;

    use super::*;

    #[test]
    fn a_card_that_does_not_know_a_number_of_samples_gets_the_next_one() {
        for (asked, known, want) in [
            (1, &[2, 4, 8][..], Msaa::Off),
            (2, &[2, 4, 8], Msaa::Sample2),
            (8, &[2, 4, 8], Msaa::Sample8),
            (2, &[4], Msaa::Sample4),
            (8, &[2, 4], Msaa::Sample4),
            (4, &[], Msaa::Off),
        ] {
            let samples = samples(asked, |samples| known.contains(&samples));
            assert_eq!(samples, want, "{asked} of {known:?}");
        }
    }

    #[test]
    fn every_value_is_known() {
        let mut settings = Settings::default();
        let def = SettingDef::choice(ANTI_ALIASING, "Edges", "Made up.", &VALUES, OFF);
        settings.declare(def).unwrap();
        let samples = VALUES.map(|value| {
            let value = SettingValue::Text(value.to_owned());
            settings.set(ANTI_ALIASING.name(), value).unwrap();
            asked(&settings)
        });
        assert_eq!(samples, [1, 1, 1, 2, 4, 8]);
    }
}
