// SPDX-License-Identifier: GPL-3.0-only

//! What is heard.
//!
//! Whoever wants a sound gives a [`SoundRequest`] to [`Sounds`]: which file, where, how loud and in
//! which [`Group`]. In every frame [`Sounds`] works out how loud each sound is at the [`Ear`], which
//! of them have a voice, and tells the [`SoundBackend`] that is switched on what is other than
//! before. The backend decides nothing, so a test reads what is heard without a sound device.
//!
//! Nothing of this goes back into the simulation.
//!
//! [`AudioPlugins`] is this crate's one plugin group.

#![forbid(unsafe_code)]

mod backend;
mod decode;
#[cfg(feature = "device")]
mod device;
mod falloff;
mod file;
mod form;
#[cfg(any(test, feature = "device"))]
mod output;
#[cfg(test)]
mod recording;
mod request;
mod settings;
mod shelf;
#[cfg(any(test, feature = "device"))]
mod stream;
#[cfg(test)]
mod tests;
mod voices;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, Update};
use bevy::asset::{AssetApp, Assets};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut};
use bevy::time::{Real, Time};
use nvengine_assets::ConverterPlugin;
use nvengine_loop::Stage;
use nvengine_settings::{Settings, declare};

pub use backend::{Ear, SoundBackend, Speaker, VoiceId, VoiceState};
pub use falloff::{Falloff, STRAIGHT};
pub use file::{Answer, EXTENSIONS, LARGEST, SHORT, SoundConverter, SoundFile, SoundFiles};
pub use form::{SoundForm, SoundForms};
pub use request::{Group, GroupRules, MOST_VOICES, Place, SoundRequest};
pub use settings::{GROUP_VOLUMES, VOLUME, Volumes};
pub use voices::{MOST_REPEATING, Sounds, Surroundings};

/// Reads the files of sounds.
#[derive(Debug, Clone, Copy, Default)]
pub struct SoundFilesPlugin;

impl Plugin for SoundFilesPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<SoundFile>()
            .init_resource::<shelf::Shelf>()
            // One line for each of the `EXTENSIONS`.
            .add_plugins(ConverterPlugin::<SoundConverter<0>>::default())
            .add_plugins(ConverterPlugin::<SoundConverter<1>>::default())
            .add_plugins(ConverterPlugin::<SoundConverter<2>>::default());
    }
}

/// Holds the sounds and what plays them, declares the volumes, and lets the sounds of every frame be
/// heard in [`Stage::Present`].
#[derive(Debug, Clone, Copy, Default)]
pub struct SoundsPlugin;

impl Plugin for SoundsPlugin {
    fn build(&self, app: &mut App) {
        declare(app, settings::defs());
        app.init_resource::<Ear>()
            .init_resource::<Sounds>()
            .init_resource::<Speaker>()
            .add_systems(Update, (hear, shelf::fetch).chain().in_set(Stage::Present));
    }
}

/// Lets the sounds of this frame be heard.
#[allow(
    clippy::needless_pass_by_value,
    reason = "a system takes its parameters by value"
)]
fn hear(
    time: Res<'_, Time<Real>>,
    ear: Res<'_, Ear>,
    settings: Res<'_, Settings>,
    assets: Res<'_, Assets<SoundFile>>,
    mut shelf: ResMut<'_, shelf::Shelf>,
    mut sounds: ResMut<'_, Sounds>,
    mut speaker: ResMut<'_, Speaker>,
) {
    let around = Surroundings {
        ear: *ear,
        volumes: Volumes::read(&settings),
        place_of: &|_| None,
        passed: time.delta(),
    };
    let mut files = shelf::Reading {
        shelf: &mut shelf,
        assets: &assets,
    };
    sounds.hear(&around, &mut files, &mut speaker);
}

/// The plugin group of this crate. The files come from `nvengine-assets` and the stages from
/// `nvengine-loop`, so the groups of those two have to be there too.
#[derive(Debug, Clone, Copy, Default)]
pub struct AudioPlugins;

impl PluginGroup for AudioPlugins {
    fn build(self) -> PluginGroupBuilder {
        let group = PluginGroupBuilder::start::<Self>()
            .add(SoundFilesPlugin)
            .add(SoundsPlugin);
        #[cfg(feature = "device")]
        let group = group.add(device::DevicePlugin);
        group
    }
}
