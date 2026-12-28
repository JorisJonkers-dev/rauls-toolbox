// SPDX-License-Identifier: GPL-3.0-only

//! Makes room for the commands of a frame in the first frames of the program.
//!
//! Each step that draws writes into an encoder of its own. wgpu keeps the encoders that the card is done with, and gives the
//! next step the one that came back last. An encoder has two command buffers for each of its passes and keeps them too. Those
//! that it does not have yet are made when the step is finished, and each of them takes about 0.1 ms.
//!
//! Most steps have 7 passes at most, but the glow of Bevy has 16. As long as every frame is like the one before, it gets the
//! same few encoders. A frame that gives the card something new mixes them, and then the glow gets one that never had so many
//! passes. In the first dozen frames with something new that took 2 to 4 ms of each of them.
//!
//! So here encoders get as many passes as the glow has, and nobody gives them to the card. That is done once, before there is a
//! place in the picture. An encoder keeps its room for as long as the program runs.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::VecDeque;
use std::iter::repeat_with;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use bevy::app::App;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Local, Res};
use bevy::render::render_resource::{CommandEncoderDescriptor, ComputePassDescriptor};
use bevy::render::renderer::RenderDevice;
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::tasks::ComputeTaskPool;
use wgpu::CommandBuffer;

/// How many passes an encoder gets: as many as the largest glow has that Bevy knows, and one for what a step does beside them.
const PASSES: usize = 19;
/// How many encoders get them in one frame. All at once would take a tenth of a second.
const ENCODERS: usize = 8;
/// For how many frames they are held, so that each frame gets others. A frame of a large place with water has about 30
/// encoders, and the card can be three frames behind, so all that a place needs are held at once.
const HELD: usize = 12;
/// In how many frames that is done. When the first ones come free, the card still has some without room. They get theirs in the
/// frames after that.
const FRAMES: usize = HELD + 8;

/// Whether there is room for the commands of a frame. The part of Bevy that draws writes it.
#[derive(Resource, Clone, Default)]
// state: presentation
pub struct RoomForCommands(Arc<AtomicUsize>);

impl RoomForCommands {
    /// How many frames made room.
    #[must_use]
    pub fn frames(&self) -> usize {
        self.0.load(Ordering::Relaxed)
    }

    /// Whether all of it is there. Without it the first frames with something new take longer.
    #[must_use]
    pub fn is_there(&self) -> bool {
        self.frames() >= FRAMES
    }
}

/// Adds the system that makes it, after everything that draws.
pub fn add(app: &mut App) {
    let room = RoomForCommands::default();
    if let Some(drawing) = app.get_sub_app_mut(RenderApp) {
        let is_missing = |room: Res<'_, RoomForCommands>| !room.is_there();
        drawing.insert_resource(room.clone()).add_systems(
            Render,
            make.in_set(RenderSystems::Cleanup).run_if(is_missing),
        );
    }
    app.insert_resource(room);
}

/// An encoder makes its command buffers when it is finished, so the threads share that.
fn make(
    room: Res<'_, RoomForCommands>,
    mut held: Local<'_, VecDeque<Vec<CommandBuffer>>>,
    device: Res<'_, RenderDevice>,
) {
    let encoder = || device.create_command_encoder(&CommandEncoderDescriptor::default());
    let encoders: Vec<_> = repeat_with(encoder).take(ENCODERS).collect();
    let finished = ComputeTaskPool::get().scope(|scope| {
        for mut encoder in encoders {
            scope.spawn(async move {
                for _ in 0..PASSES {
                    drop(encoder.begin_compute_pass(&ComputePassDescriptor::default()));
                }
                encoder.finish()
            });
        }
    });
    held.push_back(finished);
    if held.len() > HELD {
        held.pop_front();
    }
    room.0.fetch_add(1, Ordering::Relaxed);
    if room.is_there() {
        *held = VecDeque::new();
    }
}

#[cfg(test)]
mod tests {
    use bevy::post_process::bloom::Bloom;

    use super::*;

    #[test]
    fn there_is_room_for_the_largest_glow_that_bevy_knows() {
        // It goes down to a height of 4 pixels, each time by a half, and up again.
        let passes = |glow: Bloom| 2 * (glow.max_mip_dimension.ilog2() as usize - 1);
        let known = [
            Bloom::NATURAL,
            Bloom::ANAMORPHIC,
            Bloom::OLD_SCHOOL,
            Bloom::SCREEN_BLUR,
        ];
        assert_eq!(known.map(passes).into_iter().max(), Some(PASSES - 1));
    }
}
