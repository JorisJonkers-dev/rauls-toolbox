// SPDX-License-Identifier: GPL-3.0-only

//! Whether the game and its picture are worked out one after the other or beside each other.
//!
//! One after the other, a frame takes as long as the game, the drawing and the graphics card together, and a picture is of the
//! frame that was just played. That is what a check needs, so an app that draws into memory begins with it. Beside each other, a
//! thread draws the last frame while the next one is played, and the card draws the one before. Then a frame takes as long as the
//! slowest of the three. A window always draws so.

use std::collections::VecDeque;

use bevy::app::{App, Plugin};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::schedule::{IntoScheduleConfigs, MainThreadExecutor};
use bevy::ecs::system::{Res, ResMut};
use bevy::render::pipelined_rendering::{
    PipelinedRenderingPlugin, RenderAppChannels, RenderExtractApp,
};
use bevy::render::render_resource::PollType;
use bevy::render::renderer::{RenderDevice, RenderQueue};
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::tasks::ComputeTaskPool;
use wgpu::SubmissionIndex;

/// How many frames the card may have before it when somebody wants to give it the next one. A window of Bevy has the same number.
const AHEAD: usize = 2;

/// The frames that the card has and may not have drawn yet, the oldest first. A window lends its next picture only when the card
/// is done with an earlier one. Memory lends as many as one wants, so the frames would pile up before the card.
#[derive(Resource, Default)]
struct Given(VecDeque<SubmissionIndex>);

/// Adds what [`draw_beside_the_game`] needs, which does nothing until then.
pub fn add(app: &mut App) {
    if let Some(drawing) = app.get_sub_app_mut(RenderApp) {
        let waits = wait_for_the_card.in_set(RenderSystems::PrepareViews);
        let gives = give.in_set(RenderSystems::Cleanup);
        let both = (waits, gives).run_if(resource_exists::<Given>);
        drawing.add_systems(Render, both);
    }
}

/// From now on another thread draws while the game goes on, as in a window. It changes nothing when that is so already, and when the
/// app draws nothing.
///
/// Until [`draw_after_the_game`] nobody can look at what is drawn, because the other thread has it.
pub fn draw_beside_the_game(app: &mut App) {
    let Some(drawing) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    drawing.insert_resource(Given::default());
    PipelinedRenderingPlugin.build(app);
    PipelinedRenderingPlugin.cleanup(app);
}

/// From now on the picture is drawn when the game has made its frame, and an update ends when both are done. It changes nothing when
/// that is so already.
///
/// # Panics
/// When the thread that draws has stopped.
pub fn draw_after_the_game(app: &mut App) {
    let Some(mut thread) = app.world_mut().remove_resource::<RenderAppChannels>() else {
        return;
    };
    // The thread may be in a frame that needs something from this one.
    let executor = app.world().resource::<MainThreadExecutor>().clone();
    let mut drawing = ComputeTaskPool::get()
        .scope_with_executor(true, Some(&executor.0), |scope| {
            scope.spawn(async { thread.recv().await });
        })
        .pop()
        .flatten()
        .expect("the thread that draws has not stopped");
    drawing.world_mut().remove_resource::<Given>();
    app.remove_sub_app(RenderExtractApp);
    app.insert_sub_app(RenderApp, drawing);
}

/// Waits until the card is done with an earlier frame.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn wait_for_the_card(mut given: ResMut<'_, Given>, device: Res<'_, RenderDevice>) {
    while given.0.len() >= AHEAD {
        let submission_index = given.0.pop_front();
        let done = device.poll(PollType::Wait {
            submission_index,
            timeout: None,
        });
        done.expect("the graphics card finishes its work");
    }
}

/// Notes the frame that the card was given now.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn give(mut given: ResMut<'_, Given>, queue: Res<'_, RenderQueue>) {
    given.0.push_back(queue.submit([]));
}
