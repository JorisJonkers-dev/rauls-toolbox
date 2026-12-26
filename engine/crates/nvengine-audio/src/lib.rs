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
mod frame;
#[cfg_attr(
    not(any(test, feature = "device")),
    expect(dead_code, reason = "only a device plays")
)]
mod live;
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
use bevy::asset::AssetApp;
use bevy::ecs::schedule::{IntoScheduleConfigs, SystemSet};
use nvengine_assets::ConverterPlugin;
use nvengine_loop::{Stage, follow};
use nvengine_settings::declare;
use nvsim_world::rows::reference::ReferenceRow;

pub use backend::{Ear, SoundBackend, Speaker, VoiceId, VoiceState};
pub use falloff::{Falloff, STRAIGHT};
pub use file::{Answer, EXTENSIONS, LARGEST, SHORT, SoundConverter, SoundFile, SoundFiles};
pub use form::{SoundForm, SoundForms};
pub use live::{Live, LiveSound, SoundSamples};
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

/// What this crate does in [`Stage::Present`]. Who needs to know how far a sound is in this frame comes after it.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SoundSystems;

/// Holds the sounds and what plays them, declares the volumes, and in [`Stage::Present`] lets what
/// happened in the frame be heard.
#[derive(Debug, Clone, Copy, Default)]
pub struct SoundsPlugin;

impl Plugin for SoundsPlugin {
    fn build(&self, app: &mut App) {
        declare(app, settings::defs());
        follow::<ReferenceRow>(app);
        let files = (shelf::make_room, shelf::fetch).chain();
        let present = (frame::ask, frame::listen, frame::hear, files);
        app.init_resource::<Ear>()
            .init_resource::<SoundForms>()
            .init_resource::<Sounds>()
            .init_resource::<Speaker>()
            .add_systems(
                Update,
                present.chain().in_set(SoundSystems).in_set(Stage::Present),
            );
    }
}

/// The plugin group of this crate. The files come from `nvengine-assets`, what happens from
/// `nvengine-loop`, and the places from `nvengine-mirror` and `nvengine-world`, so their groups have
/// to be there too.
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
