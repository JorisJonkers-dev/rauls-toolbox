// SPDX-License-Identifier: GPL-3.0-only

//! The sound device of the machine.

use bevy::app::{App, Plugin, Startup};
use bevy::ecs::system::ResMut;
use kira::backend::cpal::{CpalBackend, CpalBackendSettings};

use crate::backend::Speaker;
use crate::output::KiraOutput;

/// Switches the sound device on when the engine starts. A machine without one plays nothing, and the
/// run log says so.
#[derive(Debug, Clone, Copy, Default)]
pub struct DevicePlugin;

impl Plugin for DevicePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, open);
    }
}

fn open(mut speaker: ResMut<'_, Speaker>) {
    match KiraOutput::<CpalBackend>::open(CpalBackendSettings::default()) {
        Ok(output) => {
            speaker.switch_to(output);
            tracing::info!("the sound device is on");
        }
        Err(reason) => tracing::warn!(%reason, "there is no sound, because no device can be used"),
    }
}
