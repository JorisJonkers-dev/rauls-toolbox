// SPDX-License-Identifier: GPL-3.0-only

//! Whether the game and its picture are worked out one after the other or beside each other.
//!
//! One after the other, a frame takes as long as the game, the drawing and the graphics card together, and a picture is of the
//! frame that was just played. That is what a check needs, so an app that draws into memory begins with it. Beside each other, a
//! thread draws the last frame while the next one is played, and the card draws the one before. Then a frame takes as long as the
//! slowest of the three. A window always draws so.

use std::collections::VecDeque;

use bevy::app::{App, Last, Plugin, Update};
use bevy::camera::Camera;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::schedule::{
    IntoScheduleConfigs, MainThreadExecutor, ScheduleLabel, Schedules, SingleThreadedExecutor,
};
use bevy::ecs::system::{Query, Res, ResMut};
use bevy::render::pipelined_rendering::{
    PipelinedRenderingPlugin, RenderAppChannels, RenderExtractApp,
};
use bevy::render::render_resource::PollType;
use bevy::render::renderer::{RenderDevice, RenderQueue};
use bevy::render::{ExtractSchedule, Render, RenderApp, RenderSystems};
use bevy::tasks::ComputeTaskPool;
use bevy::window::{PresentMode, Window};
use nvengine_render::RunningPictures;
use nvengine_settings::{SettingDef, SettingKey, Settings, declare};
use nvengine_wgpu_seam::SceneCamera;
use wgpu::SubmissionIndex;

/// Whether a window waits for the screen.
const V_SYNC: SettingKey<bool> = SettingKey::new("window.v-sync");
/// How many frames the card may have before it when somebody wants to give it the next one. A window of Bevy has the same number.
const AHEAD: usize = 2;

/// The frames that the card has and may not have drawn yet, the oldest first. A window lends its next picture only when the card
/// is done with an earlier one. Memory lends as many as one wants, so the frames would pile up before the card.
#[derive(Resource, Default)]
// state: presentation
struct Given(VecDeque<SubmissionIndex>);

/// Adds the wait for the screen, and what [`draw_beside_the_game`] needs, which does nothing until then.
pub fn add(app: &mut App) {
    declare(app, [def()]);
    app.init_resource::<RunningPictures>()
        .add_systems(Update, wait_for_the_screen)
        .add_systems(Last, say_how_large);
    if let Some(drawing) = app.get_sub_app_mut(RenderApp) {
        let waits = wait_for_the_card.in_set(RenderSystems::PrepareViews);
        let gives = give.in_set(RenderSystems::Cleanup);
        let both = (waits, gives).run_if(resource_exists::<Given>);
        drawing.add_systems(Render, both);
    }
}

/// From now on the thread that draws does all of it, one step after the other. There are some hundred steps in a frame and most of
/// them take a few microseconds, so handing them to other threads takes longer than they do.
///
/// Only what is copied from the game stays with many threads. The game waits for that, and with one it takes longer.
///
/// Not on the systems of Apple: there a window has to be opened by the main thread, and Bevy can hand a step to that thread only
/// when it has many.
pub fn draw_on_one_thread(app: &mut App) {
    if cfg!(target_vendor = "apple") {
        return;
    }
    let Some(drawing) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    let copies = ExtractSchedule.intern();
    let mut schedules = drawing.world_mut().resource_mut::<Schedules>();
    for (name, schedule) in schedules.iter_mut() {
        if *name != *copies {
            schedule.set_executor(SingleThreadedExecutor::new());
        }
    }
}

fn def() -> SettingDef {
    let about = "Every picture waits for the screen, so none is cut in two, and there are no more of them than the screen can \
                 show. Without it there are as many as this machine can make.";
    SettingDef::switch(V_SYNC, "V-Sync", about, true)
}

/// Lets each window wait for the screen or not, as the player chose.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn wait_for_the_screen(settings: Res<'_, Settings>, mut windows: Query<'_, '_, &mut Window>) {
    let mode = if settings.get(V_SYNC) {
        PresentMode::Fifo
    } else {
        // The screen shows the newest picture whenever it is ready for one, and what it could not show is thrown away. Where
        // a card cannot do that, Bevy takes the way in which a picture can be cut in two.
        PresentMode::Mailbox
    };
    for mut window in &mut windows {
        if window.present_mode != mode {
            window.present_mode = mode;
        }
    }
}

/// Says how large the pictures of the scene are, for as long as they are drawn beside the game.
fn say_how_large(
    beside: Option<Res<'_, RenderAppChannels>>,
    eyes: Query<'_, '_, &Camera, With<SceneCamera>>,
    mut running: ResMut<'_, RunningPictures>,
) {
    let size = beside.and_then(|_| eyes.iter().find_map(Camera::physical_target_size));
    let size = size.map(|size| size.to_array());
    if running.0 != size {
        running.0 = size;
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
    app.insert_resource(RunningPictures(None));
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

#[cfg(test)]
mod tests {
    use nvengine_settings::SettingValue;

    use super::*;

    #[test]
    fn a_window_waits_for_the_screen_until_the_player_says_no() {
        let mut app = App::new();
        add(&mut app);
        let window = app.world_mut().spawn(Window::default()).id();
        let mut shown = |waits: Option<bool>| {
            if let Some(waits) = waits {
                let mut settings = app.world_mut().resource_mut::<Settings>();
                settings
                    .set(V_SYNC.name(), SettingValue::Bool(waits))
                    .unwrap();
            }
            app.update();
            app.world().get::<Window>(window).unwrap().present_mode
        };
        assert_eq!(shown(None), PresentMode::Fifo);
        assert_eq!(shown(Some(false)), PresentMode::Mailbox);
        assert_eq!(shown(Some(true)), PresentMode::Fifo);
    }
}
