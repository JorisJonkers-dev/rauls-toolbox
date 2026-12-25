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
mod falloff;
mod file;
#[cfg(test)]
mod recording;
mod request;
mod settings;
#[cfg(test)]
mod tests;
mod voices;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder};
use nvengine_settings::declare;

pub use backend::{Ear, SoundBackend, Speaker, VoiceId, VoiceState};
pub use falloff::{Falloff, STRAIGHT};
pub use file::{Answer, SoundFile, SoundFiles};
pub use request::{Group, GroupRules, MOST_VOICES, Place, SoundRequest};
pub use settings::{GROUP_VOLUMES, VOLUME, Volumes};
pub use voices::{MOST_REPEATING, Sounds, Surroundings};

/// Holds the sounds and what plays them, and declares the volumes.
#[derive(Debug, Clone, Copy, Default)]
pub struct SoundsPlugin;

impl Plugin for SoundsPlugin {
    fn build(&self, app: &mut App) {
        declare(app, settings::defs());
        app.init_resource::<Ear>()
            .init_resource::<Sounds>()
            .init_resource::<Speaker>();
    }
}

/// The plugin group of this crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct AudioPlugins;

impl PluginGroup for AudioPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>().add(SoundsPlugin)
    }
}
