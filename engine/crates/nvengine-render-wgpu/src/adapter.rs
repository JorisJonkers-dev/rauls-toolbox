// SPDX-License-Identifier: GPL-3.0-only

//! Whether there is something to draw with.

use bevy::render::settings::WgpuSettings;
use bevy::tasks::block_on;
use wgpu::{Instance, InstanceDescriptor, RequestAdapterOptions};

/// The name of a graphics card or of a driver that draws without one, and of the interface that it
/// is used through. There is none when no driver is installed that this engine can use.
///
/// It exists because Bevy stops the program when there is none. A program asks here first and says
/// so in its own words. The variables of the environment by which Bevy picks another one are not
/// looked at.
#[must_use]
pub fn adapter() -> Option<String> {
    let settings = WgpuSettings::default();
    let instance = Instance::new(InstanceDescriptor {
        backends: settings.backends?,
        ..InstanceDescriptor::new_without_display_handle()
    });
    let options = RequestAdapterOptions {
        power_preference: settings.power_preference,
        ..RequestAdapterOptions::default()
    };
    let adapter = block_on(instance.request_adapter(&options)).ok()?;
    let info = adapter.get_info();
    Some(format!("{} ({})", info.name, info.backend))
}
